# JADMan Capabilities (verified 2026-12-04)

Evidence levels: **live-verified** means exercised end to end in the Docker
test container on the owner's PC (Rust 1.90 release build, aria2 1.36,
yt-dlp 2026.11.23, Chromium 156). **Code-present** means the code exists and
builds but has no live test yet. Nothing here claims live verification
without a test behind it.

## Live-verified

| Capability | Evidence |
| :--- | :--- |
| Daemon startup, Unix socket RPC | Socket at `/tmp/jadm.sock` (no `XDG_RUNTIME_DIR` in container); queue RPC answered |
| aria2 download | 2 MB fixture downloaded to completion via RPC `AddDownload` |
| aria2 spawn hardening | Daemon spawned aria2c with `--rpc-listen-all=false --rpc-allow-origin-all=false` and a per-run secret |
| yt-dlp download | Direct MP4 fixture downloaded to completion (requires `curl-cffi`; see below) |
| Format detection | `GetFormats` returned structured formats for the fixture |
| HTTP auth (Phase 1) | No-auth and wrong-password requests rejected 403; token login issued session; Bearer info returned 200; `webapiVersion` returns `2.0` |
| Seekable streaming | `GET /stream/:id` with `Range: bytes=0-99` returned 206 with 100 bytes |
| Siphon reassembly | Two `SiphonChunk` RPCs against a real download UUID reassembled byte-exact |
| Delete + restart recovery | Delete removed the queue entry; after daemon restart the queue persisted from SQLite |
| Lua plugins load | All five bundled plugins loaded at daemon start |
| TUI | Connected to daemon and rendered categories, queue, and detail panels |
| Native-messaging manifest install | `install-native-manifest` wrote Chrome/Chromium/Firefox manifests |

## Verified broken or incomplete

- **`.torrent` file intake fails.** The Arr API accepts the upload, then
  aria2 rejects the local path (`Unrecognized URI ... .torrent`, `No URI to
  download`). Magnet and HTTP torrent URLs go through `addUri`; local
  torrent files need `addTorrent`, which is not implemented.
- **`SetSpeedLimit` is not wired over the Unix socket.** It returns
  "Command not implemented over Unix socket yet". The Lua `set_limit`
  binding reaches the queue manager directly.
- **Daemon dies without a clipboard.** With no X11/Wayland session the
  clipboard monitor errors and the daemon shuts down. Headless/server use
  needs a virtual display (Xvfb worked) until this is fixed.
- **yt-dlp impersonation is a hard dependency.** Every yt-dlp call passes
  `--impersonate chrome`; without `curl-cffi` installed, downloads and
  format detection fail instead of falling back.
- **Scheduler is a stub.** `scheduler/engine.rs` sleeps 60s in a loop. The
  `scheduler_rules` table exists; nothing evaluates it.
- **Standalone ffmpeg hooks are commented out.** yt-dlp post-processing and
  the post-download compression path are the working ffmpeg routes.
- **TUI image/video previews are placeholders.** Text/code preview via
  Syntect works.

## Code-present, not live-verified

- Browser extension capture (media sniffing, siphon hooks, debugger and
  WebGL capture, batch grabber): manifest install verified; headless
  Chromium did not produce native-messaging traffic in the container.
- Camoufox engine: script launches; browser download was blocked by a
  GitHub API rate limit during testing, so no download was observed.
- TLS MITM proxy (opt-in, off by default), desktop URL handler, CookieJar
  decryption against a real `jar.db`, Arr API against a real Sonarr/Radarr,
  SOCKS5 to non-local destinations (local destinations are blocked by
  design as SSRF protection), clipboard auto-queue, CDM extractor.
- Windows/macOS/Android builds: CI compiles them; no runtime test.

## Owner test checklist (carried over, still open)

YouTube video/shorts/live/subtitles/thumbnails/chapters, private and
age-restricted videos via cookies, region-locked via proxy, playlists,
Cloudflare/DDoS-Guard/Akamai-protected downloads, HLS/DASH merging,
HTML-trap fallback, blob streams, hostile platforms (X, Instagram, TikTok,
Reddit), basic/JWT auth headers, pause/resume resilience, 10+ concurrent
downloads, multi-connection speed comparison, extension pause behavior,
right-click toolbox on right-click-blocking sites, Dailymotion/Bilibili/
NicoNico/SoundCloud/Bandcamp/Mixcloud/Facebook.
