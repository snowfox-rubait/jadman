# JADMan Architecture

JADMan is a Rust download manager: a persistent daemon (`jadm-daemon`)
owns the queue and engines; the TUI, browser extensions, and HTTP clients
are frontends. Capability status lives in `capabilities.md`; this document
describes structure, not verification.

## Components

| Component | Path | Role |
| :--- | :--- | :--- |
| Common | `crates/jadm-common` | Shared types and the RPC protocol (`Request`/`Response`) |
| Daemon | `crates/jadm-daemon` | Queue manager, SQLite (WAL), engines, RPC servers, proxies, Lua host, clipboard monitor, desktop handler |
| TUI | `crates/jadm-tui` | Ratatui client over the RPC socket; three panels (categories, queue, detail/preview) |
| Extensions | `extension/chrome`, `extension/firefox` | MV3 capture: media sniffing, floating badges, siphon hooks, batch grabber, native messaging |
| Plugins | `plugins/` | Lua (`mlua`): hooks, debrid resolvers, recovery resolvers, background loops |
| Scripts | `scripts/` | Camoufox downloader, Frida CDM extractor |
| Website | `website/` | Static landing page |

## Ingress paths

- **RPC socket**: Unix domain socket on Linux/macOS
  (`$XDG_RUNTIME_DIR/jadm/jadm.sock`, falling back to `/tmp/jadm.sock`),
  TCP `127.0.0.1:6245` on Windows. Newline-delimited JSON. The socket file
  is `0600`. Requests: add, formats, pause, resume, stop, delete, queue,
  single, speed limit, move, siphon chunk/stop, cookie password, CDM
  start/keys, float hook. `AddDownload` accepts `schedule_at` (RFC 3339)
  for one-shot scheduled starts.
- **Native messaging**: stdio bridge (`com.jadm.jadm`) forwarding extension
  messages to the RPC socket. Manifests install for Chrome, Chromium,
  Brave, and Firefox.
- **HTTP :6246**: mock qBittorrent WebAPI (`/api/v2/*`, version `2.0`) for
  Sonarr/Radarr/Prowlarr, plus `GET /stream/:id` range streaming. Login
  requires the per-run token in `jadm_http_token` (runtime dir, `0600`);
  sessions are per-run cookies. Host/Origin are restricted to local
  origins.
- **SOCKS5 :6247**: username/password auth (`jadm` + per-run token file,
  `0600`); private/local destinations are blocked.
- **Desktop handler** (Linux): `jadman-handler.desktop` receives clicked
  URLs, probes `Content-Type` with HEAD, forwards media/binaries to the
  daemon and pages to the real browser.
- **Clipboard monitor**: polls every second when `clipboard_enabled` is
  true; any copied http(s) URL is queued to `~/Downloads`. If no clipboard
  session exists, the monitor logs and retries without stopping the daemon.

## Engines and routing

`ytdlp/detect.rs` routes by MIME type first (manifests to yt-dlp, binaries
and direct media to aria2), then by file extension, then by known media
domains. Downloads land in category subfolders (Documents, Archives,
Videos, Audio, Programs, Images) under mode folders (General, Siphon,
Ghost/*).

- **aria2c**: JSON-RPC client; the daemon spawns aria2c loopback-only with
  a per-run secret when none is running (`JADM_ARIA2_SECRET` for external
  instances). Local `.torrent` files use `addTorrent`; magnets and HTTP(S)
  URIs use `addUri`. A seeding torrent with all bytes complete is marked
  done and removed from aria2. HTML-trap responses fall back to yt-dlp. No
  `split` options are set, so connection counts are aria2 defaults.
- **yt-dlp**: subprocess with argument arrays; progress parsed from stdout;
  formats via `-J`. Impersonation is probed once with
  `--list-impersonate-targets`; `--impersonate` and ghost
  `generic:impersonate` are only passed when a `curl_cffi` target is
  actually available. Cookies come from the request, the extension, or
  CookieJar lookup, passed via a temporary cookie file.
- **Camoufox**: Python subprocess fallback for anti-bot sites.
- **Siphon**: extension streams chunks over RPC against an existing
  download UUID; the daemon reassembles with path containment.
- **Browser-native engines** (fetch, segment fetch, debugger capture,
  WebGL capture) run inside the extension and deliver through siphon.

## Persistence

SQLite in WAL mode at the platform data dir (`jadm.db`, `0600`). Queue
state survives restarts; downloads left mid-flight reset to queued.
Scheduled downloads store one-shot `schedule` rows in `scheduler_rules`;
the scheduler engine checks every 5 seconds and moves due downloads back
to queued. Cookie material is never persisted (Phase 1); legacy cookie
columns are scrubbed at startup.

## Plugins

Lua plugins register hooks (`on_download_complete`, etc.), debrid
resolvers, recovery resolvers (Wayback 404), and background loops
(Telegram snatcher). Bindings: `jadm.http.get/post`, `jadm.notify`,
`jadm.add_download`, `jadm.set_limit`, `jadm.get_queue`, `jadm.sleep`.
Plugins are trusted local code; there is no sandbox boundary, and plugins
cannot yet register engines, HTTP routes, or cookie providers.

## Configuration

`config.toml` (template `config/default.toml`) has four areas:
`max_concurrent_downloads`, `clipboard_enabled`, `[hooks] on_float_toggle`
(shell command run by the Float RPC), and `[proxy]` (MITM
enable/port/mark/network/CA, all off by default). Ports (6245–6248),
paths, and engine options are currently hardcoded; moving them to config
is tracked in the roadmap.

## TUI keybindings (implemented)

`h/l` or Tab/Shift-Tab switch panels, `j/k` move, `g/G` top/bottom,
`a` add, `p` pause, `r` resume, `s` stop, `d` remove, `D` remove and
delete file, `v/V` copy stream URL, `c/C` cookie password, `?` help,
`q` quit. Batch add, open file/folder, search, and sort submenu are
planned, not implemented.
