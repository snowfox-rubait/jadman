# JADMan — Just Another Download Manager

> The download manager Linux deserves. A full IDM replacement — and then some.

JADMan is a keyboard-driven, terminal-native download manager and stream interceptor, built in Rust.
It handles everything: segmented file downloads, video/audio from thousands of sites,
scheduled triggers, browser integration, and a fast TUI — all orchestrated by a persistent
background daemon.

No Electron. No GUI framework. No mouse required.

> **Status: in development — no release yet.** Phase 1 hardening is merged;
> Phase 2 (CLI parity, plugin boundaries) is held pending a document audit
> (see [`docs/phase2_backlog.md`](docs/phase2_backlog.md)). Build from source
> below; a tag-triggered release workflow
> ([`.github/workflows/build-release.yml`](.github/workflows/build-release.yml))
> already packages Linux/macOS/Windows binaries, .deb packages, and browser
> extensions for the first `v*` tag.

## Screenshots

<!-- TODO(rubait): replace this placeholder with real captures:
     1. TUI main view with an active segmented download (asciinema or GIF)
     2. TUI detail/preview panel
     3. Browser extension download badge on a video page
     Put files in screenshots/ and embed them here. -->
*Screenshots wanted — see the placeholder comment in this section. The
`screenshots/` directory is reserved for real captures; no mockups.*

---

## Why JADMan?

Internet Download Manager (IDM) is the gold standard on Windows — and Linux has never had
a real answer to it. JADMan is that answer, and it goes further:

| Feature | IDM | JADMan |
|---|:---:|:---:|
| Segmented / multi-connection downloads | ✅ | ✅ |
| Browser integration (click & stream capture) | ✅ | ✅ |
| Schedule downloads | ✅ | 🟡 (In progress) |
| Video site downloads (YouTube, Twitch, etc.) | ❌ | ✅ |
| Media-aware triggers (start based on conditions) | ❌ | 🟡 (In progress) |
| Terminal-native TUI | ❌ | ✅ |
| Inline code/text syntax-highlighted preview | ❌ | ✅ |
| Seekable HTTP media streaming (VLC/mpv) | ❌ | ✅ |
| Arr automation suite (mock qBittorrent API) | ❌ | ✅ |
| Extensible Lua plugin system | ❌ | ✅ |
| Clipboard monitor | ✅ | ✅ |
| Batch grabber with smart link extraction | ✅ | ✅ |
| Fetch & WebGL interception (catches streams & blobs) | ❌ | ✅ |
| Native SOCKS5 proxy & TLS MITM engine | ❌ | ✅ |
| CookieJar password-protected cookie store | ❌ | ✅ |
| Fully open source, forever | ❌ | ✅ |

---

## Features

### Core Engine & Routing
- **Segmented downloads** via `aria2c` — multi-connection downloads with aria2's default connection settings
- **Video & audio downloads** via `yt-dlp` — supports YouTube, Twitch, Twitter/X, and thousands of supported extractors
- **Smart URL routing & auto-categorization** — automatically classifies URLs (Documents, Archives, Videos, Audio, Programs, Images) and assigns engines
- **In-progress media streaming** — `GET /stream/:id` serves active downloads with byte-range headers, letting you watch videos in VLC/mpv while downloading
- **Mock qBittorrent WebAPI** — listens on port 6246 emulating qBittorrent v2 (`/api/v2/*`) for out-of-the-box integration with Sonarr, Radarr, and Prowlarr
- **CookieJar Integration** — queries `~/.config/CookieJar/jar.db` and decrypts Netscape cookies for `yt-dlp` (see `docs/capabilities.md` for verification status)

### Browser Extension & Interception
A multi-layered capture system connecting via **Native Messaging** (`com.jadm.jadm`):
- Intercepts browser download dialogs and reroutes them to JADMan
- Injects floating download badges onto HTML5 `<video>` and `<audio>` players across shadow DOM boundaries
- Siphons raw memory chunks from monkey-patched `fetch`/`XMLHttpRequest` and WebGL canvas contexts
- Sniffs network responses by MIME type and file size
- Batch grabber UI and right-click context menu toolbox for mass link selection
- OS-level URL interception via `jadman-handler.desktop`

### Lua Plugin Ecosystem (`plugins/`)
- **Real-Debrid resolver** (`realdebrid.lua`): Automatically unrestrict torrents and magnets into high-speed direct HTTP streams
- **AllDebrid resolver** (`alldebrid.lua`): Unlocks magnets (and hoster links you list) into direct HTTP downloads; API key from `ALLDEBRID_API_KEY`
- **Wayback Machine 404 recovery** (`wayback.lua`): Automatically queries the Internet Archive when downloads return HTTP 404
- **Telegram bot** (`telegram.lua`): Remote status polling and completion alerts
- **Desktop notifications** (`notify.lua`): Native desktop notifications via `notify-rust`

Plugins in each folder of the config directory's `plugins/` (`debrid`, `hooks`, `recovery`) load in sorted file-name order. Debrid resolvers are tried in that order and the first one whose `can_handle` returns true handles the link, so with both Real-Debrid and AllDebrid keyed, `alldebrid.lua` is tried before `realdebrid.lua`. To choose which one wins, rename the files (for example `10-realdebrid.lua` and `20-alldebrid.lua`) or remove the one you don't want.

### TUI (Terminal UI)
Built with `ratatui` and `crossterm`. Three-panel layout: categories, download list, detail/preview.

```
┌─────────────────┬──────────────────────────────┬───────────────────────────┐
│   Categories    │         Download List         │     Detail / Preview      │
│                 │                               │                           │
│ ▶ Unfinished    │  archlinux.iso   2.7G  4.2M/s │  [########c      ]  45%  │
│   Videos        │  ubuntu.iso      1.1G    —    │                           │
│   Audio         │  paper.pdf       1.1M    —    │  Size       2.70 GB      │
│   Documents     │  song.mp3        8.2M  1.1M/s │  Rate       4.2 MB/s     │
│   Programs      │                               │  ETA        6m 32s       │
│                 │                               │  Engine     aria2c        │
│ ▶ Finished      │                               │                           │
│   ...           │                               │  [preview area]           │
└─────────────────┴──────────────────────────────┴───────────────────────────┘
```

- **Pacman-style progress bar** — `[########c    ]` with a moving mouth character
- **Inline syntax preview** — syntax-highlighted code/text inspection via `syntect`
- **Vim-style navigation** — fast keyboard navigation, single-key download controls
- **Stream URL copy** — press `v` on any download to copy its seekable streaming URL to the clipboard

### Security & Advanced Tools
- **Authenticated SOCKS5 Proxy** — local proxy on port 6247 secured with token authentication
- **TLS MITM Proxy** — dynamic root CA generation and packet redirection for encrypted stream sniffing
- **Widevine CDM Key Extractor** — Frida script (`scripts/cdm_extractor.py`) hooking `libwidevinecdm.so` to dump AES keys
- **Camoufox Stealth Browser** — anti-bot automation script (`scripts/download_camoufox.py`) for Cloudflare-protected sites

---

## Architecture

JADMan runs as a persistent background daemon (`jadm-daemon`) that client interfaces connect to.

```
Browser Extension  ──Native Messaging (stdio)──▶ jadm-daemon (jadm.sock)
TUI (jadm-tui)     ──Unix Domain Socket───────▶ jadm-daemon (jadm.sock)
Sonarr / Radarr    ──Mock qBittorrent API :6246─▶ jadm-daemon
VLC / mpv Players  ──HTTP Stream /stream/:id────▶ jadm-daemon
                                                    │
                                           aria2c / yt-dlp / SQLite WAL
                                           CookieJar / Lua Plugins
                                           SOCKS5 & TLS MITM Proxy
```

---

## Installation & Setup

JADMan is fully cross-platform and runs natively on **Linux**, **Windows**, and **macOS**. 

### 1. Install Core Dependencies
JADMan orchestrates high-speed downloads and stream stitching using `aria2`, `yt-dlp`, and `ffmpeg`. Install them for your platform:

*   **Windows**: Open PowerShell and run:
    ```powershell
    winget install aria2.aria2 yt-dlp.yt-dlp Gyan.FFmpeg
    ```
*   **macOS**: Open Terminal and run:
    ```bash
    brew install aria2 yt-dlp ffmpeg
    ```
*   **Linux**: Install via your package manager:
    ```bash
    sudo pacman -S aria2 yt-dlp ffmpeg   # Arch Linux
    sudo apt install aria2 yt-dlp ffmpeg # Debian/Ubuntu
    ```

### 2. Get JADMan
You can build JADMan from source (requires the Rust toolchain):
```bash
# Clone from GitHub (or Codeberg mirror: https://codeberg.org/snowfox-rubait-96/jadman.git)
git clone https://github.com/snowfox-rubait/jadman.git
cd jadman
cargo build --release
```
*   The compiled daemon will be at `target/release/jadm-daemon` (or `jadm-daemon.exe`).
*   The TUI client will be at `target/release/jadm-tui` (or `jadm-tui.exe`).

### 3. Register Browser Native Messaging Host
To allow browser extensions to send downloads to JADMan, register the manifest:
*   **Windows**: Open CMD/PowerShell in the folder containing `jadm-daemon.exe` and run:
    ```cmd
    jadm-daemon.exe install-native-manifest
    ```
*   **Linux / macOS**: Open terminal in the build output folder and run:
    ```bash
    ./jadm-daemon install-native-manifest
    ```

### 4. Install Browser Extension
1.  Open your browser (Chrome/Brave/Edge) and go to `chrome://extensions`.
2.  Enable **Developer mode** (toggle switch in the top-right corner).
3.  Click **Load unpacked** (top-left) and select the `extension/chrome/` folder inside the repository.
*(For Firefox, go to `about:debugging#/runtime/this-firefox`, click **Load Temporary Add-on**, and select any file inside `extension/firefox/`)*

---

## Usage

1.  **Start the background daemon**:
    *   **Linux / macOS**: `jadm-daemon &` (or run in background/systemd).
    *   **Windows**: Launch `jadm-daemon.exe` (runs in background shell).
2.  **Open TUI Console**:
    *   Run `jadm-tui` (or `jadm-tui.exe` on Windows) to view the queue and control downloads via keyboard shortcuts.

---

## Keybindings (TUI)

### Active Keybindings

| Key | Action |
|---|---|
| `h / l` or `Tab` | Move focus between panels (Categories / Downloads / Detail) |
| `j / k` | Move selection up / down in download list |
| `g / G` | Jump to top / bottom of list |
| `a` | Add download URL (opens input prompt) |
| `p` | Pause selected download |
| `r` | Resume selected download |
| `s` | Stop selected download |
| `d` | Remove download from queue list |
| `D` | Remove download and permanently delete file from disk |
| `o` | Open the selected completed download with the default application |
| `O` | Open the folder that contains the selected completed download |
| `v / V` | Copy seekable stream URL (`http://127.0.0.1:6246/stream/:id`) to clipboard for VLC/mpv |
| `c / C` | Open Cookie Master password modal to decrypt stored cookies |
| `?` | Toggle help overlay |
| `q` | Quit TUI |

### Planned Keybindings (In Active Development)
- `A` — Batch add multiple URLs
- `t` — Interactive schedule / condition trigger editor
- `/` — Live fuzzy search / filter
- `m*` — Column sorting submenu (`mn` by name, `ms` by size, `md` by date, etc.)

---

## Configuration

Config lives at `~/.config/jadm/config.toml` (or `%APPDATA%\jadm\jadm\config\config.toml` on Windows). A default template is provided at [`config/default.toml`](config/default.toml).

```toml
# Maximum concurrent active downloads
max_concurrent_downloads = 5

# Monitor the clipboard for copied http(s) URLs and queue them automatically.
# Set false on headless/server installs that should not poll the clipboard.
clipboard_enabled = true

[hooks]
# Command executed when the floating HUD is toggled
on_float_toggle = "hyprctl dispatch togglespecialworkspace jadm_float"

[proxy]
enabled = false         # Enable transparent TLS MITM proxy
port = 6248             # Local MITM listener port
mark = 25160            # Socket routing mark (0x6248)
setup_network = false   # Automatically manage iptables/nftables packet redirection
install_ca = false      # Automatically register local CA in system & NSS stores
```

---

## License

JADMan is licensed under the **MIT License**.

See [`LICENSE`](LICENSE) for the full license text.

---

## Roadmap

- [x] Daemon architecture + aria2c integration
- [x] yt-dlp subprocess runner + URL detection
- [x] Download queue + SQLite WAL persistence
- [x] Unix socket & Windows TCP RPC
- [x] Browser extensions (Chrome MV3 & Firefox MV3) via Native Messaging
- [x] Full TUI with syntax-highlighted code/text preview
- [x] Mock qBittorrent WebAPI on port 6246 (Sonarr, Radarr, Prowlarr)
- [x] Seekable HTTP media streaming (`/stream/:id`)
- [x] CookieJar AES decryption integration
- [x] Lua plugin engine (Real-Debrid, AllDebrid, Wayback Machine, Telegram alerts, desktop notifications)
- [x] Local SOCKS5 proxy (port 6247) & dynamic TLS MITM proxy
- [x] Frida Widevine L3 decryption key extractor
- [ ] Scheduler engine evaluation loop
- [ ] Terminal image/video inline preview (Kitty/Chafa)
- [ ] Packaged releases (AUR, .deb, Flatpak)
- [ ] mpv IPC media position trigger
- [ ] Remote daemon access (SSH tunnel)

---

*JADMan is not affiliated with IDM or Tonec Inc.*
