use std::{
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use reqwest::{RequestBuilder, StatusCode};
use tokio::sync::Mutex;
use url::form_urlencoded;
use zerobeat_catalog::{
    AudioQuality, CatalogError, CatalogFuture, Lyrics, LyricsLine, MusicCatalog, MusicQueue,
    QueueFuture, QueueRepeatMode, QueueSession, QueueStart, ResolvedStream, SearchRequest,
};
use zerobeat_core::Track;
use zerobeat_security::{DeviceIdentity, IdentityStore, RequestToSign};

use crate::{
    ApiConfig, ApiError, models,
    models::{
        ChallengeRequest, ChallengeResponse, LyricsResponse, ProvisionRequest, ProvisionResponse,
        ResolveResponse, SearchResponse, SearchTrack,
    },
};

const PLATFORM: &str = "desktop";

#[derive(Clone)]
pub struct ApiClient {
    http: reqwest::Client,
    config: ApiConfig,
    identity: Arc<Mutex<DeviceIdentity>>,
}

impl ApiClient {
    pub async fn connect(config: ApiConfig) -> Result<Self, ApiError> {
        let identity = IdentityStore::load_or_create(&config.identity_path, &config.app_version)?;
        let client = Self {
            http: reqwest::Client::builder()
                .connect_timeout(Duration::from_secs(5))
                .timeout(Duration::from_secs(15))
                .build()?,
            config,
            identity: Arc::new(Mutex::new(identity)),
        };
        if client.identity.lock().await.device_id().is_none() {
            client.provision().await?;
        }
        Ok(client)
    }

    async fn provision(&self) -> Result<(), ApiError> {
        let mut identity = self.identity.lock().await;
        let challenge = self
            .send_json(
                self.http.post(self.endpoint("/v1/device/challenge")),
                &ChallengeRequest {
                    install_id: identity.install_id(),
                    platform: PLATFORM,
                    app_version: identity.app_version(),
                },
            )
            .await?;
        let challenge: ChallengeResponse = parse_json(challenge)?;
        let request = ProvisionRequest {
            install_id: identity.install_id(),
            platform: PLATFORM,
            app_version: identity.app_version(),
            public_key: identity.public_key_spki_base64()?,
            key_version: 1,
            challenge: &challenge.challenge,
            challenge_signature: identity.sign_challenge(&challenge.challenge)?,
        };
        let response = self
            .send_json(
                self.http.post(self.endpoint("/v1/device/provision")),
                &request,
            )
            .await?;
        let response: ProvisionResponse = parse_json(response)?;
        identity.bind_credential(response.device_id, response.key_version);
        IdentityStore::save(&self.config.identity_path, &identity)?;
        Ok(())
    }

    async fn search(&self, request: SearchRequest) -> Result<Vec<Track>, ApiError> {
        let query = form_urlencoded::Serializer::new(String::new())
            .append_pair("q", &request.query)
            .append_pair("limit", &request.limit.to_string())
            .finish();
        let response = self.send_signed_get("/v1/app/search/songs", &query).await?;
        let response: SearchResponse = parse_json(response)?;
        Ok(response.items.into_iter().map(track_from_api).collect())
    }

    async fn resolve(
        &self,
        track_id: &str,
        quality: AudioQuality,
        force_refresh: bool,
    ) -> Result<ResolvedStream, ApiError> {
        let query = {
            let mut serializer = form_urlencoded::Serializer::new(String::new());
            serializer.append_pair("video_id", track_id);
            if quality == AudioQuality::DataSaver {
                serializer.append_pair("quality", "low");
            }
            if force_refresh {
                serializer.append_pair("force_refresh", "true");
            }
            serializer.finish()
        };
        let response = self
            .send_signed_get("/v1/app/stream/resolve", &query)
            .await?;
        let response: ResolveResponse = parse_json(response)?;
        let url = response
            .format
            .audio_url
            .filter(|url| !url.trim().is_empty())
            .ok_or(ApiError::InvalidResponse("missing audio URL"))?;
        let mut stream = ResolvedStream::new(url);
        stream.headers = response.format.http_headers.into_iter().collect();
        stream.expires_at_epoch_seconds = (response.format.expires_at_unix_ms > 0)
            .then(|| u64::try_from(response.format.expires_at_unix_ms / 1_000).unwrap_or_default());
        Ok(stream)
    }

    pub(crate) async fn active_queue(&self) -> Result<Option<QueueSession>, ApiError> {
        let response = match self
            .send_signed_request("GET", "/v1/app/player/queue/session", "", Vec::new())
            .await
        {
            Ok(response) => response,
            Err(ApiError::Rejected { status: 404, .. }) => return Ok(None),
            Err(error) => return Err(error),
        };
        Ok(Some(
            parse_json::<models::QueueSessionResponse>(response)?.into(),
        ))
    }

    pub(crate) async fn start_queue(&self, request: QueueStart) -> Result<QueueSession, ApiError> {
        let body = serde_json::to_vec(&models::QueueStartRequest::from(request))
            .map_err(|error| ApiError::InvalidJson(error.to_string()))?;
        self.queue_mutation("POST", "/v1/app/player/queue/sessions", body)
            .await
    }

    async fn queue_mutation(
        &self,
        method: &str,
        path: &str,
        body: Vec<u8>,
    ) -> Result<QueueSession, ApiError> {
        let response = self.send_signed_request(method, path, "", body).await?;
        Ok(parse_json::<models::QueueSessionResponse>(response)?.into())
    }

    async fn queue_empty_mutation(
        &self,
        method: &str,
        path: &str,
    ) -> Result<QueueSession, ApiError> {
        self.queue_mutation(method, path, Vec::new()).await
    }

    async fn queue_track_mutation(
        &self,
        method: &str,
        path: &str,
        track: &Track,
    ) -> Result<QueueSession, ApiError> {
        let body = serde_json::to_vec(&models::QueueTrackRequest {
            track: models::QueueTrack::from(track),
        })
        .map_err(|error| ApiError::InvalidJson(error.to_string()))?;
        self.queue_mutation(method, path, body).await
    }

    async fn queue_index_mutation(
        &self,
        method: &str,
        path: &str,
        index: usize,
    ) -> Result<QueueSession, ApiError> {
        let body = serde_json::to_vec(&models::QueueIndexRequest { index })
            .map_err(|error| ApiError::InvalidJson(error.to_string()))?;
        self.queue_mutation(method, path, body).await
    }

    async fn queue_session(&self, session_id: &str) -> Result<QueueSession, ApiError> {
        let path = format!("/v1/app/player/queue/sessions/{session_id}");
        let response = self
            .send_signed_request("GET", &path, "", Vec::new())
            .await?;
        Ok(parse_json::<models::QueueSessionResponse>(response)?.into())
    }

    pub(crate) async fn delete_queue(&self, session_id: &str) -> Result<(), ApiError> {
        let path = format!("/v1/app/player/queue/sessions/{session_id}");
        self.send_signed_request("DELETE", &path, "", Vec::new())
            .await?;
        Ok(())
    }

    async fn set_shuffle_queue(
        &self,
        session_id: &str,
        enabled: bool,
    ) -> Result<QueueSession, ApiError> {
        let body = serde_json::to_vec(&models::QueueShuffleRequest { enabled })
            .map_err(|error| ApiError::InvalidJson(error.to_string()))?;
        let path = format!("/v1/app/player/queue/sessions/{session_id}/shuffle");
        self.queue_mutation("PUT", &path, body).await
    }

    async fn set_repeat_queue(
        &self,
        session_id: &str,
        mode: QueueRepeatMode,
    ) -> Result<QueueSession, ApiError> {
        let body = serde_json::to_vec(&models::QueueRepeatRequest {
            mode: match mode {
                QueueRepeatMode::None => "none",
                QueueRepeatMode::All => "all",
                QueueRepeatMode::One => "one",
            }
            .to_owned(),
        })
        .map_err(|error| ApiError::InvalidJson(error.to_string()))?;
        let path = format!("/v1/app/player/queue/sessions/{session_id}/repeat");
        self.queue_mutation("PUT", &path, body).await
    }

    async fn lyrics_for(&self, track: &Track) -> Result<Option<Lyrics>, ApiError> {
        let query = form_urlencoded::Serializer::new(String::new())
            .append_pair("title", &track.title)
            .append_pair("artist", &track.artist)
            .append_pair("durationSeconds", &(track.duration_ms / 1_000).to_string())
            .finish();
        let response = match self
            .send_signed_get("/v1/lyrics/sources/lookup", &query)
            .await
        {
            Ok(response) => response,
            Err(ApiError::Rejected { status: 404, .. }) => return Ok(None),
            Err(error) => return Err(error),
        };
        let response: LyricsResponse = parse_json(response)?;
        let Some(source) = response.source.filter(|_| response.found) else {
            return Ok(None);
        };
        let lines = source
            .lines
            .into_iter()
            .filter(|line| !line.words.trim().is_empty())
            .map(|line| LyricsLine {
                start_ms: line.start_time_ms.parse().ok(),
                words: line.words,
            })
            .collect::<Vec<_>>();
        if lines.is_empty() {
            return Ok(None);
        }
        let synced = !source.sync_type.eq_ignore_ascii_case("unsynced")
            && lines.iter().any(|line| line.start_ms.is_some());
        Ok(Some(Lyrics { synced, lines }))
    }

    async fn send_signed_get(&self, path: &str, raw_query: &str) -> Result<Vec<u8>, ApiError> {
        self.send_signed_request("GET", path, raw_query, Vec::new())
            .await
    }

    async fn send_signed_request(
        &self,
        method: &str,
        path: &str,
        raw_query: &str,
        body: Vec<u8>,
    ) -> Result<Vec<u8>, ApiError> {
        let host = self
            .config
            .base_url
            .host_str()
            .ok_or(ApiError::InvalidBaseUrl)?;
        let canonical_path = format!("{}{}", self.config.canonical_prefix, path);
        let signed = {
            let mut identity = self.identity.lock().await;
            let signed = identity.sign_request(
                RequestToSign::with_body(method, host, canonical_path, raw_query, body.clone()),
                unix_time_millis()?,
            )?;
            IdentityStore::save(&self.config.identity_path, &identity)?;
            signed
        };
        let method = reqwest::Method::from_bytes(method.as_bytes())
            .map_err(|_| ApiError::InvalidResponse("invalid HTTP method"))?;
        let mut request = self
            .http
            .request(method, self.endpoint_with_query(path, raw_query));
        for (name, value) in signed.headers {
            request = request.header(name, value);
        }
        if !body.is_empty() {
            request = request
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .body(body);
        }
        self.send(request).await
    }

    async fn send_json<T: serde::Serialize>(
        &self,
        request: RequestBuilder,
        body: &T,
    ) -> Result<Vec<u8>, ApiError> {
        self.send(request.json(body)).await
    }

    async fn send(&self, request: RequestBuilder) -> Result<Vec<u8>, ApiError> {
        let response = request.send().await?;
        let status = response.status();
        let body = response.bytes().await?;
        if !status.is_success() {
            return Err(ApiError::Rejected {
                status: status.as_u16(),
                message: rejection_message(&body, status),
            });
        }
        Ok(body.to_vec())
    }

    fn endpoint(&self, path: &str) -> String {
        format!(
            "{}{}",
            self.config.base_url.as_str().trim_end_matches('/'),
            path
        )
    }

    fn endpoint_with_query(&self, path: &str, raw_query: &str) -> String {
        if raw_query.is_empty() {
            self.endpoint(path)
        } else {
            format!("{}?{}", self.endpoint(path), raw_query)
        }
    }
}

impl MusicCatalog for ApiClient {
    fn search_songs(&self, request: SearchRequest) -> CatalogFuture<'_, Vec<Track>> {
        Box::pin(async move { self.search(request).await.map_err(catalog_error) })
    }

    fn resolve_stream(
        &self,
        track_id: &str,
        quality: AudioQuality,
    ) -> CatalogFuture<'_, ResolvedStream> {
        let track_id = track_id.to_owned();
        Box::pin(async move {
            self.resolve(&track_id, quality, false)
                .await
                .map_err(catalog_error)
        })
    }

    fn refresh_stream(
        &self,
        track_id: &str,
        quality: AudioQuality,
    ) -> CatalogFuture<'_, ResolvedStream> {
        let track_id = track_id.to_owned();
        Box::pin(async move {
            self.resolve(&track_id, quality, true)
                .await
                .map_err(catalog_error)
        })
    }

    fn lyrics(&self, track: &Track) -> CatalogFuture<'_, Option<Lyrics>> {
        let track = track.clone();
        Box::pin(async move { self.lyrics_for(&track).await.map_err(catalog_error) })
    }
}

impl MusicQueue for ApiClient {
    fn active_queue(&self) -> QueueFuture<'_, Option<QueueSession>> {
        Box::pin(async move { self.active_queue().await.map_err(catalog_error) })
    }

    fn start_queue(&self, request: QueueStart) -> QueueFuture<'_, QueueSession> {
        Box::pin(async move { self.start_queue(request).await.map_err(catalog_error) })
    }

    fn get_queue(&self, session_id: &str) -> QueueFuture<'_, QueueSession> {
        let session_id = session_id.to_owned();
        Box::pin(async move { self.queue_session(&session_id).await.map_err(catalog_error) })
    }

    fn delete_queue(&self, session_id: &str) -> QueueFuture<'_, ()> {
        let session_id = session_id.to_owned();
        Box::pin(async move { self.delete_queue(&session_id).await.map_err(catalog_error) })
    }

    fn next_queue(&self, session_id: &str) -> QueueFuture<'_, QueueSession> {
        self.queue_action(session_id, "next")
    }

    fn previous_queue(&self, session_id: &str) -> QueueFuture<'_, QueueSession> {
        self.queue_action(session_id, "previous")
    }

    fn load_more_queue(&self, session_id: &str) -> QueueFuture<'_, QueueSession> {
        self.queue_action(session_id, "load-more")
    }

    fn play_next_queue(&self, session_id: &str, track: Track) -> QueueFuture<'_, QueueSession> {
        let session_id = session_id.to_owned();
        Box::pin(async move {
            let path = format!("/v1/app/player/queue/sessions/{session_id}/play-next");
            self.queue_track_mutation("POST", &path, &track)
                .await
                .map_err(catalog_error)
        })
    }

    fn add_queue(&self, session_id: &str, track: Track) -> QueueFuture<'_, QueueSession> {
        let session_id = session_id.to_owned();
        Box::pin(async move {
            let path = format!("/v1/app/player/queue/sessions/{session_id}/add");
            self.queue_track_mutation("POST", &path, &track)
                .await
                .map_err(catalog_error)
        })
    }

    fn play_index_queue(&self, session_id: &str, index: usize) -> QueueFuture<'_, QueueSession> {
        let session_id = session_id.to_owned();
        Box::pin(async move {
            let path = format!("/v1/app/player/queue/sessions/{session_id}/play-index");
            self.queue_index_mutation("POST", &path, index)
                .await
                .map_err(catalog_error)
        })
    }

    fn remove_queue(&self, session_id: &str, index: usize) -> QueueFuture<'_, QueueSession> {
        let session_id = session_id.to_owned();
        Box::pin(async move {
            let path = format!("/v1/app/player/queue/sessions/{session_id}/tracks/{index}");
            self.queue_empty_mutation("DELETE", &path)
                .await
                .map_err(catalog_error)
        })
    }

    fn clear_upcoming_queue(&self, session_id: &str) -> QueueFuture<'_, QueueSession> {
        self.queue_action(session_id, "clear-upcoming")
    }

    fn set_shuffle_queue(&self, session_id: &str, enabled: bool) -> QueueFuture<'_, QueueSession> {
        let session_id = session_id.to_owned();
        Box::pin(async move {
            self.set_shuffle_queue(&session_id, enabled)
                .await
                .map_err(catalog_error)
        })
    }

    fn set_repeat_queue(
        &self,
        session_id: &str,
        mode: QueueRepeatMode,
    ) -> QueueFuture<'_, QueueSession> {
        let session_id = session_id.to_owned();
        Box::pin(async move {
            self.set_repeat_queue(&session_id, mode)
                .await
                .map_err(catalog_error)
        })
    }
}

impl ApiClient {
    fn queue_action(&self, session_id: &str, action: &str) -> QueueFuture<'_, QueueSession> {
        let session_id = session_id.to_owned();
        let action = action.to_owned();
        Box::pin(async move {
            let path = format!("/v1/app/player/queue/sessions/{session_id}/{action}");
            self.queue_empty_mutation("POST", &path)
                .await
                .map_err(catalog_error)
        })
    }
}

fn parse_json<T: serde::de::DeserializeOwned>(body: Vec<u8>) -> Result<T, ApiError> {
    serde_json::from_slice(&body).map_err(|error| ApiError::InvalidJson(error.to_string()))
}

fn track_from_api(track: SearchTrack) -> Track {
    let title = track
        .title
        .filter(|title| !title.trim().is_empty())
        .unwrap_or_else(|| "Untitled".to_owned());
    let artist = track
        .artists
        .into_iter()
        .map(|artist| artist.name)
        .filter(|name| !name.trim().is_empty())
        .collect::<Vec<_>>()
        .join(", ");
    let artist = if artist.is_empty() {
        "Unknown artist".to_owned()
    } else {
        artist
    };
    let thumbnail = track
        .thumbnails
        .into_iter()
        .max_by_key(|thumbnail| u64::from(thumbnail.width) * u64::from(thumbnail.height))
        .map(|thumbnail| thumbnail.url);
    let mut result = Track::new(
        track.video_id,
        title,
        artist,
        track
            .duration_seconds
            .unwrap_or_default()
            .saturating_mul(1_000),
    );
    if let Some(thumbnail) = thumbnail {
        result = result.with_thumbnail(thumbnail);
    }
    result
}

fn rejection_message(body: &[u8], status: StatusCode) -> String {
    serde_json::from_slice::<serde_json::Value>(body)
        .ok()
        .and_then(|value| {
            value
                .get("error")
                .or_else(|| value.get("message"))
                .and_then(|value| value.as_str())
                .map(str::to_owned)
        })
        .or_else(|| String::from_utf8(body.to_vec()).ok())
        .filter(|message| !message.trim().is_empty())
        .unwrap_or_else(|| {
            status
                .canonical_reason()
                .unwrap_or("request rejected")
                .to_owned()
        })
}

pub(crate) fn catalog_error(error: ApiError) -> CatalogError {
    match error {
        ApiError::Rejected {
            status: 401 | 403, ..
        } => CatalogError::Unauthorized,
        ApiError::InvalidResponse(message) => CatalogError::InvalidResponse(message.to_owned()),
        error => CatalogError::Unavailable(error.to_string()),
    }
}

fn unix_time_millis() -> Result<i64, ApiError> {
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| ApiError::InvalidClock)?;
    i64::try_from(elapsed.as_millis()).map_err(|_| ApiError::InvalidClock)
}
