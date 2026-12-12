
<div align="center">
  
<pre>
███████╗███████╗██████╗  ██████╗ ██████╗ ███████╗ █████╗ ████████╗
╚══███╔╝██╔════╝██╔══██╗██╔═══██╗██╔══██╗██╔════╝██╔══██╗╚══██╔══╝
  ███╔╝ █████╗  ██████╔╝██║   ██║██████╔╝█████╗  ███████║   ██║
 ███╔╝  ██╔══╝  ██╔══██╗██║   ██║██╔══██╗██╔══╝  ██╔══██║   ██║
███████╗███████╗██║  ██║╚██████╔╝██████╔╝███████╗██║  ██║   ██║
╚══════╝╚══════╝╚═╝  ╚═╝ ╚═════╝ ╚═════╝ ╚══════╝╚═╝  ╚═╝   ╚═╝
</pre>

<code>C L I</code>

</div>


# ZeroBeat CLI

**Your music. Your terminal. Zero distractions.**

A native, lightweight music player for the terminal.
Built for people who prefer keyboards over clicks.

<br/>

[![Release](https://img.shields.io/github/v/release/Finsiii/ZeroBeat-CLI?style=flat-square&color=white&label=release)](https://github.com/Finsiii/ZeroBeat-CLI/releases/latest)
[![Rust](https://img.shields.io/badge/Rust-000000?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Linux](https://img.shields.io/badge/Linux-181717?style=flat-square&logo=linux&logoColor=white)](#platform-support)
[![Windows](https://img.shields.io/badge/Windows-x64-181717?style=flat-square)](#platform-support)
[![License](https://img.shields.io/badge/license-MPL--2.0-181717?style=flat-square)](LICENSE)
[![Stars](https://img.shields.io/github/stars/Finsiii/ZeroBeat-CLI?style=flat-square&color=white)](https://github.com/Finsiii/ZeroBeat-CLI/stargazers)

<br/>

[Website](https://music.zerobits.tech) ·
[Download](https://github.com/Finsiii/ZeroBeat-CLI/releases/latest) ·
[Installation](#installation) ·
[Keybindings](#keybindings) ·
[Performance](#performance)

</div>

---

## Music, without the overhead.

ZeroBeat CLI brings the essential music listening
experience into your terminal.

Search, stream, discover, organize, and download music
through a keyboard-driven interface backed by a native
audio engine and a lightweight per-user daemon.

No browser tabs. No Electron shell.
Just you, your terminal, and your music.

| Idle memory | Playback memory | Idle CPU |
| :---: | :---: | :---: |
| **37.2 MiB** | **49.9 MiB** | **1.7%** |

<sub>
Reference measurements from a single Arch Linux system.
See <a href="#performance">Performance</a> for methodology.
</sub>

## Features

<table>
<tr>
<td width="50%" valign="top">

### Native Playback

- Native audio processing
- Buffered network streaming
- Equal-power crossfade
- Playback seeking
- Volume and mute controls
- Shuffle and repeat modes

</td>
<td width="50%" valign="top">

### Music Discovery

- Catalog search
- Continuous radio queues
- Personalized local library
- Liked tracks
- Listening history
- Queue management

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Offline Experience

- Local music downloads
- Cached lyrics
- Persistent library
- Local SQLite storage
- Account-free listening

</td>
<td width="50%" valign="top">

### Terminal First

- Keyboard-driven navigation
- Ratatui interface
- Lightweight background daemon
- Native platform binaries
- Per-user installation

</td>
</tr>
</table>

## Installation

ZeroBeat provides precompiled binaries for supported
Linux distributions and Windows x64.

The official installers verify release checksums and
install into user-owned directories without requiring
administrator privileges.

### Linux

Download the installer, then execute the local file.

**Bash / Zsh**

```bash
installer=$(mktemp)
curl --proto '=https' --tlsv1.2 -fsSL \
  https://raw.githubusercontent.com/Finsiii/ZeroBeat-CLI/main/install.sh \
  -o "$installer" &&
  sh "$installer" &&
  rm -f "$installer"
```

Add ZeroBeat to your current shell path:

```bash
export PATH="$HOME/.local/bin:$PATH"
zerobeat-cli
```

<details>
<summary>Fish shell</summary>

```fish
set installer (mktemp)
curl --proto '=https' --tlsv1.2 -fsSL \
  https://raw.githubusercontent.com/Finsiii/ZeroBeat-CLI/main/install.sh \
  -o "$installer"
and sh "$installer"
and rm -f "$installer"

fish_add_path $HOME/.local/bin
zerobeat-cli
```

</details>

<details>
<summary>Debian, Ubuntu and Chromebook dependencies</summary>

```bash
sudo apt-get update
sudo apt-get install --yes \
  curl ca-certificates binutils ffmpeg \
  libsqlite3-0 libasound2 libpulse0 libpipewire-0.3-0
```

System dependencies may require administrator privileges.
The ZeroBeat installer itself does not invoke sudo.

For Chromebook devices, enable the Linux Development
Environment and install ZeroBeat inside the Linux terminal.

</details>

### Windows

Run the following commands in PowerShell:

```powershell
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$installer = Join-Path $env:TEMP 'zerobeat-install.ps1'

Invoke-WebRequest -UseBasicParsing `
  -Uri 'https://raw.githubusercontent.com/Finsiii/ZeroBeat-CLI/main/install.ps1' `
  -OutFile $installer

try {
  powershell.exe -NoProfile -ExecutionPolicy Bypass -File $installer
} finally {
  Remove-Item -LiteralPath $installer -Force
}
```

Open a new terminal and launch:

```powershell
zerobeat-cli.exe
```

The default installation directory is:

```text
%LOCALAPPDATA%\Programs\ZeroBeat
```

### Platform Support

| Platform | x86_64 | ARM64 |
| :--- | :---: | :---: |
| Debian 12 | Yes | Yes |
| Debian 13 | Yes | Yes |
| Ubuntu 24.04 | Yes | Yes |
| Arch Linux — FFmpeg 8/9 | Yes | — |
| Chromebook — Debian Crostini | Yes | Yes |
| Windows — MSVC | Yes | — |
| macOS | — | — |

Other distributions and architectures are not currently
official prebuilt targets.

ChromeOS is supported through its Linux environment,
not as a native ChromeOS application.

### Manual Installation

Precompiled archives and their SHA-256 checksums are
available on the releases page.

<div align="center">

[![Download ZeroBeat](https://img.shields.io/badge/DOWNLOAD-ZEROBEAT-ffffff?style=for-the-badge&logo=github&logoColor=black)](https://github.com/Finsiii/ZeroBeat-CLI/releases/latest)

</div>

<details>
<summary>Linux release archives</summary>

| Target | Archive |
| :--- | :--- |
| Ubuntu 24.04 x64 | `zerobeat-linux-x86_64.tar.gz` |
| Ubuntu 24.04 ARM64 | `zerobeat-linux-ubuntu24-aarch64.tar.gz` |
| Debian 12 x64 | `zerobeat-linux-debian12-x86_64.tar.gz` |
| Debian 12 ARM64 | `zerobeat-linux-debian12-aarch64.tar.gz` |
| Debian 13 x64 | `zerobeat-linux-debian13-x86_64.tar.gz` |
| Debian 13 ARM64 | `zerobeat-linux-debian13-aarch64.tar.gz` |
| Arch FFmpeg 8 | `zerobeat-linux-arch-ffmpeg8-x86_64.tar.gz` |
| Arch FFmpeg 9 | `zerobeat-linux-arch-ffmpeg9-x86_64.tar.gz` |

Download the appropriate archive and its matching
`.sha256` file into the same directory.

For example, on Ubuntu 24.04 x86_64:

```bash
archive=zerobeat-linux-x86_64.tar.gz

sha256sum -c "$archive.sha256" &&
tar -xzf "$archive" &&
install -Dm755 zerobeat-cli "$HOME/.local/bin/zerobeat-cli" &&
install -Dm755 zerobeatd "$HOME/.local/bin/zerobeatd"
```

Optionally verify GitHub build provenance:

```bash
gh attestation verify "$archive" \
  --repo Finsiii/ZeroBeat-CLI
```

</details>

<details>
<summary>Windows release archive</summary>

Download `zerobeat-windows-x86_64.zip` and its matching
SHA-256 checksum from the same release.

```powershell
$archive = 'zerobeat-windows-x86_64.zip'
$expected = (Get-Content "$archive.sha256").Trim().Split()[0].ToLowerInvariant()
$actual = (Get-FileHash -Algorithm SHA256 $archive).Hash.ToLowerInvariant()

if ($expected -ne $actual) {
    throw 'Archive SHA-256 verification failed'
}

Expand-Archive -LiteralPath $archive -DestinationPath .\zerobeat
```

</details>

## Keybindings

Everything you need is a keystroke away.

### Navigation

| Key | Action |
| :---: | :--- |
| <kbd>1</kbd> | Library |
| <kbd>2</kbd> | Recently played |
| <kbd>3</kbd> | Downloads |
| <kbd>4</kbd> | Home |
| <kbd>5</kbd> | Search |
| <kbd>6</kbd> | Queue |
| <kbd>7</kbd> | Lyrics |
| <kbd>8</kbd> | Settings |
| <kbd>/</kbd> | Focus search |
| <kbd>q</kbd> | Quit |

### Playback

| Key | Action |
| :---: | :--- |
| <kbd>Space</kbd> | Play / Pause |
| <kbd>p</kbd> | Previous track |
| <kbd>n</kbd> | Next track |
| <kbd>←</kbd> / <kbd>→</kbd> | Seek backward / forward |
| <kbd>-</kbd> / <kbd>+</kbd> | Adjust volume |
| <kbd>m</kbd> | Toggle mute |
| <kbd>s</kbd> | Toggle shuffle |
| <kbd>r</kbd> | Cycle repeat mode |

### Library & Queue

| Key | Action |
| :---: | :--- |
| <kbd>↑</kbd> / <kbd>k</kbd> | Select previous |
| <kbd>↓</kbd> / <kbd>j</kbd> | Select next |
| <kbd>Enter</kbd> | Play selected track |
| <kbd>a</kbd> | Add to queue |
| <kbd>l</kbd> | Like track |
| <kbd>d</kbd> | Download track |
| <kbd>y</kbd> | Open lyrics |
| <kbd>u</kbd> | Open queue |
| <kbd>x</kbd> | Clear queue |

### Audio Settings

| Key | Action |
| :---: | :--- |
| <kbd>[</kbd> | Decrease crossfade |
| <kbd>]</kbd> | Increase crossfade |

Crossfade adjustment is available in Settings.

## Under the Hood

ZeroBeat separates the terminal interface from its
playback responsibilities through a dedicated daemon.

The interface remains focused on interaction while
the daemon manages audio-related operations and state.

```mermaid
flowchart TD
    USER["Keyboard Input"] --> TUI["ZeroBeat TUI"]
    TUI <-->|"Local IPC"| DAEMON["zerobeatd"]

    DAEMON --> ENGINE["Native Audio Engine"]
    DAEMON <--> API["ZeroBeat API"]
    DAEMON <--> DB[("SQLite")]
    DAEMON <--> CACHE["Local Media & Lyrics"]

    ENGINE --> FFMPEG["FFmpeg"]
    FFMPEG --> OUTPUT["Platform Audio Output"]

    classDef primary fill:#18181b,stroke:#71717a,color:#fafafa
    classDef secondary fill:#27272a,stroke:#52525b,color:#e4e4e7

    class TUI,DAEMON,ENGINE primary
    class USER,API,DB,CACHE,FFMPEG,OUTPUT secondary
```

### Technology Stack

| Component | Technology |
| :--- | :--- |
| Core | Rust |
| Native audio | C++20 |
| Terminal interface | Ratatui |
| Media processing | FFmpeg |
| Local persistence | SQLite |
| Networking | curl |
| Linux audio | ALSA / PulseAudio / PipeWire |
| Build system | Cargo workspace |
| Distribution | Platform-specific release archives |

### Executables

| Binary | Responsibility |
| :--- | :--- |
| `zerobeat-cli` | Interactive terminal interface |
| `zerobeatd` | Background playback and service daemon |

Both executables are installed together.
The interface launches the daemon automatically.

## Performance

ZeroBeat is designed to keep resource consumption
low without sacrificing the native playback experience.

### Reference Benchmark

| Scenario | Mean RSS | Peak RSS | Mean CPU | Peak CPU |
| :--- | ---: | ---: | ---: | ---: |
| Idle | 37.2 MiB | 37.2 MiB | 1.7% | 2.9% |
| Muted playback | 49.9 MiB | 59.2 MiB | 3.2% | 6.8% |

**Combined mean memory usage**

```text
Idle             37.2 MiB
███████████████░░░░░░░░░░

Muted playback   49.9 MiB
████████████████████░░░░░
```

<details>
<summary>Benchmark environment and methodology</summary>

| Property | Value |
| :--- | :--- |
| Measurement date | 2026-08-25 |
| Distribution | Arch Linux |
| Kernel | 7.0.11-zen1-1-zen |
| Processor | Intel Core i5-12450H |
| Logical CPUs | 12 |
| Terminal | 80 × 24 |
| Build | Cargo release, locked workspace |
| Idle duration | 31.030 seconds |
| Playback duration | 61.830 seconds |

Memory values combine the TUI and daemon processes.

CPU utilization is expressed relative to a single
logical core, where 100% represents one core.

The playback test used a network-streamed track,
with playback muted before sampling began.

These measurements describe one reference environment,
not guaranteed performance on every system.

</details>

### Run Your Own Benchmark

Start ZeroBeat before running the benchmark script.

Idle measurement:

```bash
scripts/benchmark.sh --duration 30 --interval 1
```

Playback measurement:

```bash
scripts/benchmark.sh --duration 60 --interval 1
```

For explicit process selection:

```bash
scripts/benchmark.sh --duration 60 --interval 1 \
  --pid "$tui_pid" \
  --pid "$daemon_pid"
```

Set `tui_pid` and `daemon_pid` to the process IDs of
your running ZeroBeat interface and daemon.

The Linux benchmark script observes existing processes
through `/proc`. It does not start, terminate, or
modify playback processes.

## Build from Source

### Requirements

- Rust toolchain 1.96.0
- C++20-compatible compiler
- pkg-config
- SQLite development libraries
- curl development libraries
- FFmpeg development libraries
- Supported native audio libraries

<details>
<summary>Debian / Ubuntu</summary>

```bash
sudo apt-get update

sudo apt-get install --yes \
  build-essential pkg-config curl \
  libsqlite3-dev libcurl4-openssl-dev \
  libavformat-dev libavcodec-dev \
  libavutil-dev libswresample-dev \
  libasound2-dev libpulse-dev libpipewire-0.3-dev
```

</details>

<details>
<summary>Arch Linux</summary>

```bash
sudo pacman -S --needed \
  base-devel pkgconf curl sqlite ffmpeg \
  alsa-lib libpulse pipewire
```

</details>

Clone the repository:

```bash
git clone https://github.com/Finsiii/ZeroBeat-CLI.git
cd ZeroBeat-CLI
```

Install the pinned Rust toolchain:

```bash
rustup toolchain install 1.96.0 --profile minimal
rustup component add --toolchain 1.96.0 rustfmt clippy
```

Build the workspace:

```bash
cargo +1.96.0 build --workspace --release --locked
```

Install both binaries on Linux:

```bash
install -Dm755 target/release/zerobeat-cli \
  "$HOME/.local/bin/zerobeat-cli"

install -Dm755 target/release/zerobeatd \
  "$HOME/.local/bin/zerobeatd"
```

Launch ZeroBeat:

```bash
export PATH="$HOME/.local/bin:$PATH"
zerobeat-cli
```

## Configuration

ZeroBeat works in Guest mode without requiring
account registration or authentication.

| Environment variable | Purpose |
| :--- | :--- |
| `ZEROBEAT_API_URL` | Override the music API endpoint |
| `XDG_DATA_HOME` | Customize persistent data location on Linux |
| `XDG_RUNTIME_DIR` | Customize runtime directory on Linux |
| `PREFIX` | Customize Linux installation destination |
| `VERSION` | Select a specific installer release |

Default API endpoint:

```text
https://api.zerobits.tech/music
```

Custom endpoint:

```bash
export ZEROBEAT_API_URL="https://api.zerobits.tech/music"
zerobeat-cli
```

### Local Storage

On Linux, persistent application data is stored under:

```text
$XDG_DATA_HOME/zerobeat
```

Default fallback:

```text
~/.local/share/zerobeat/
```

Local state includes:

- Music library database
- Downloaded tracks
- Cached lyrics
- Device signing identity

Runtime communication uses a private directory under
`$XDG_RUNTIME_DIR/zerobeat`, with a per-user temporary
directory as its fallback.

Uncached catalog searches and network streaming
require an active internet connection.

## Security & Privacy

ZeroBeat uses a per-device signing identity for API
communication rather than embedding a shared API
secret in distributed binaries.

The official installers incorporate:

- SHA-256 archive verification.
- Platform and dependency validation.
- Archive content restrictions.
- User-owned installation directories.
- Installation manifests.
- Protection against unsafe paths and symlinks.

Linux updates verify existing installation files
before replacement and support rollback if the paired
binary update fails.

ZeroBeat is currently designed around local Guest
sessions. Account synchronization is not included.

## Updates & Uninstallation

### Update

Run the official installer again to update an
existing installer-managed installation.

To select a specific Linux release:

```bash
VERSION=vX.Y.Z sh ./install.sh
```

Replace `vX.Y.Z` with an available release tag.

### Uninstall

Linux:

```bash
PREFIX="$HOME/.local" sh ./install.sh --uninstall
```

Windows:

```powershell
.\install.ps1 -Uninstall `
  -Prefix "$env:LOCALAPPDATA\Programs\ZeroBeat"
```

Download the corresponding installer locally before
running these commands.

Uninstallation preserves your library, downloads,
device identity, and other persistent user data.

## Troubleshooting

<details>
<summary>ZeroBeat command not found</summary>

Ensure the installation directory is included in PATH.

```bash
export PATH="$HOME/.local/bin:$PATH"
```

On Windows, open a new terminal after installation.

</details>

<details>
<summary>Missing native libraries</summary>

Check the installed Linux binaries:

```bash
ldd "$HOME/.local/bin/zerobeat-cli"
ldd "$HOME/.local/bin/zerobeatd"
```

Install the required runtime libraries if any
dependency is reported as missing.

</details>

<details>
<summary>No audio output</summary>

Check the system audio device, volume, and mute state.

On Linux, ensure that an appropriate ALSA, PulseAudio,
or PipeWire audio session is available.

On Windows, verify that an audio output device is
enabled for the current user.

</details>

<details>
<summary>Search or streaming does not work</summary>

Verify your network connection and configured API URL.

The daemon is launched by the terminal interface and
normally does not require manual startup.

</details>

## Frequently Asked Questions

**Do I need an account?**

No. ZeroBeat CLI supports local Guest mode.

**Can I listen offline?**

Downloaded tracks and cached local content remain
available according to their stored state.

**Does ZeroBeat support Native DJ?**

The Native DJ experience belongs to the ZeroBeat
Android application. The CLI focuses on lightweight
native playback and crossfade.

**Does ZeroBeat run on macOS?**

macOS is not currently an official release target.

**Does installation require root access?**

The application installer does not require root.
Installing missing system libraries may require it.

## Contributing

Contributions, bug reports, and suggestions are welcome.

- [Report an issue](https://github.com/Finsiii/ZeroBeat-CLI/issues)
- [Submit a pull request](https://github.com/Finsiii/ZeroBeat-CLI/pulls)

Before submitting changes, check the Rust workspace:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked
cargo test --workspace --locked
```

## License

ZeroBeat CLI is distributed under the
**Mozilla Public License 2.0**.

See [LICENSE](LICENSE) for the complete license terms.

---

<div align="center">

**Z E R O B E A T**

Less interface. More music.

<br/>

[Website](https://music.zerobits.tech) ·
[Releases](https://github.com/Finsiii/ZeroBeat-CLI/releases) ·
[Issues](https://github.com/Finsiii/ZeroBeat-CLI/issues) ·
[Developer](https://github.com/Finsiii)

<br/>

<sub>Built for the terminal. Designed for the listener.</sub>

<br/><br/>

[![Star ZeroBeat](https://img.shields.io/badge/★_Star_this_project-181717?style=for-the-badge)](https://github.com/Finsiii/ZeroBeat-CLI)

</div>
