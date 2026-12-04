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
| yt-dlp download | Direct MP4 fixture downloaded to completion |
| yt-dlp impersonation fallback | With `curl-cffi` uninstalled, the same MP4 fixture still downloaded; JADMan probes `--list-impersonate-targets` and skips `--impersonate` when targets are unavailable |
| Format detection | `GetFormats` returned structured formats for the fixture; direct MP4 resolution is `unknown`, not mislabeled `audio only` |
| Torrent file intake | HTTP multipart `.torrent` upload downloaded a 300 KB payload from a local aria2 seeder/tracker; SHA-256 matched |
| Global speed limit | RPC `SetSpeedLimit` returned `Speed limit set` over the Unix socket |
| Scheduler | RPC `AddDownload` with `schedule_at` entered `scheduled`, then fired to `downloading`/`done` |
| Headless daemon | Daemon started with no `DISPLAY`/`WAYLAND_DISPLAY`, stayed up, and answered RPC while clipboard retries logged |
| Thumbnail sidecar | Completed MP4 produced `video.jpg` next to the download via ffmpeg |
| HTTP auth (Phase 1) | No-auth and wrong-password requests rejected 403; token login issued session; Bearer info returned 200; `webapiVersion` returns `2.0` |
| Seekable streaming | `GET /stream/:id` with `Range: bytes=0-99` returned 206 with 100 bytes |
| Siphon reassembly | Two `SiphonChunk` RPCs against a real download UUID reassembled byte-exact |
| Delete + restart recovery | Delete removed the queue entry; after daemon restart the queue persisted from SQLite |
| Lua plugins load | All five bundled plugins loaded at daemon start |
| TUI | Connected to daemon and rendered categories, queue, and detail panels |
| Native-messaging manifest install | `install-native-manifest` wrote Chrome/Chromium/Firefox manifests |

## Verified broken or incomplete

- **TUI image/video previews are placeholders.** Text/code preview via
  Syntect works.
- **Per-download speed caps do not exist.** `SetSpeedLimit` sets the global
  aria2 limit only.
- **Scheduler is daemon-side one-shot scheduling only.** `schedule_at`
  works over RPC; there is no TUI schedule editor and no time-based
  speed-limit schedule yet.
- **Remux helper has no user-facing action.** `remux_to_mp4` is implemented
  with direct ffmpeg arguments, but no RPC/TUI action calls it yet.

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
