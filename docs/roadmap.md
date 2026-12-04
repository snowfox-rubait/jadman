# JADMan Roadmap

Status of current features is in `capabilities.md`. Items here are future
work, not claims. Held Phase 2 items are tracked in `phase2_backlog.md`.

## Fixes queued from verification

- `.torrent` file intake via aria2 `addTorrent`.
- Wire `SetSpeedLimit` over the RPC socket; per-download caps after that.
- Clipboard monitor must not kill the daemon when no clipboard exists;
  add a config toggle and configurable target folder.
- yt-dlp impersonation fallback when `curl-cffi` is unavailable.

## Planned features

- Scheduler evaluation loop (rules table exists; engine is a stub),
  including time-based speed-limit schedules.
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
