# Phase 2 Backlog (bugfix pass completed 2026-12-04)

The owner reopened bugfix work on 2026-12-04. The verification/fix item
below is complete for the proven defects; CLI parity and plugin boundaries
remain held until separately reopened.

1. Live capability verification matrix with local fixtures: completed for
   aria2 file download, yt-dlp direct media, HTTP auth/add/delete/stream
   range, siphon chunk end-to-end, Lua plugin load, torrent file intake,
   restart recovery, scheduler firing, headless clipboard resilience,
   global speed limit, yt-dlp fallback without `curl-cffi`, and thumbnail
   sidecar generation. See `capabilities.md` and `testenv/run_tests3.py`.
2. Native CLI parity: `jadm-cli` binary over the existing RPC protocol
   covering every daemon operation; share the RPC client between TUI and CLI.
   Today there is no CLI control surface (daemon subcommands are setup/host
   only; TUI parses no arguments).
3. Plugin boundaries: aria2 remains primary torrent engine; qBittorrent
   becomes an optional fallback engine plugin; Arr/qBittorrent-API emulation
   becomes an optional plugin; cookie support becomes a provider plugin
   supporting both normal cookie-master and cookie-master-bot. Lua today
   cannot register engines, HTTP routes, or cookie providers, so extension
   points come first.
