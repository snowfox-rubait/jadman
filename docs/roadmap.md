# JADMan Roadmap

Status of current features is in `capabilities.md`. Items here are future
work, not claims. Held Phase 2 items are tracked in `phase2_backlog.md`.

## Fixes queued from verification

- Per-download speed caps after the global `SetSpeedLimit` wiring.
- Configurable clipboard target folder (the on/off toggle exists).
- User-facing remux action for the implemented ffmpeg remux helper.

## Planned features

- Scheduler UI and time-based speed-limit schedules (one-shot `schedule_at`
  evaluation is implemented).
- TUI: batch add (`A`), open file/folder (`o/O`), live search (`/`),
  sort submenu (`m*`), multi-select, config editor, Kitty/Chafa
  image/video previews.
- Browser-native download resume with Range requests.
- Cookie stdin injection (`--cookies -`) to avoid temp cookie files.
- aria2 connection/split configuration.
- Move hardcoded ports, paths, and engine options into config.
- Embedded WebUI dashboard on :6246 (the static `website/` landing page
  already exists).
- Packaged releases (AUR, .deb, Flatpak), installer, file-path picker.

## Research (deferred until core is stable)

- Domain auto-mapping: local ML in the extension predicting the best
  mode per domain. Separate rabbit hole; do not start early.
- SourceBuffer `appendBuffer` capture for decrypted MSE segments.
- Extension footprint masking (randomized DOM identifiers).
- Human-like event mimicking beyond the current synthetic mousemove and
  scroll wiggle.
- TCP fingerprint tuning in the SOCKS5 proxy (socket options planned;
  proxy itself works).
- FUSE/VFS mount of active downloads; smart bandwidth throttling with
  router sync; mpv IPC playback triggers; remote daemon access.
- Widevine L1 (hardware DRM) is out of scope.

### Advanced research notes

These notes preserve design intent from the retired advanced-bypass
roadmap. They are research/status notes, not verified capabilities.
Advanced bypass work is legally sensitive in some jurisdictions; keep it
to personal/interoperability testing and check local law before use.

- **WebGL canvas capture:** prototype extension code exists for media
  rendered through canvas/WebGL paths where ordinary media-element and
  MSE hooks may see nothing. Status remains code-present, not
  live-verified; validate separately from normal media sniffing.
- **Debugger network capture:** prototype extension code exists for
  session-bound responses where a second connection may not reproduce
  the browser tab's authorization context. Status remains code-present,
  not live-verified.
- **Stealth overlay:** JADMan's own overlay uses closed shadow DOM,
  cached native prototypes, and event-boundary handling to reduce page
  visibility of injected UI. This does not pierce closed shadow roots
  belonging to pages.
- **ES6 proxy/native-code emulation:** research idea for reducing DOM
  introspection signals from wrapped browser APIs. Not a verified
  capability; treat it as footprint-masking research, not a bypass
  claim.
- **TCP fingerprint tuning:** the SOCKS5 proxy exists; kernel
  socket-option tuning remains planned research.
- **EME/CDM:** the Frida CDM extractor is code-present and not
  live-verified. Widevine L1 remains out of scope.
