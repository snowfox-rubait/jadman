# Held Phase 2 Backlog (paused 2026-12-04, pending document audit)

Owner paused these items on 2026-12-04 to audit documentation first.
Do not start until the owner reopens Phase 2.

1. Live capability verification matrix with local fixtures (aria2 file
   download, yt-dlp direct media, HTTP auth/add/delete/stream range, siphon
   chunk end-to-end, Lua plugin load, torrent magnet/file intake, restart
   recovery). Fix failures found, starting with likely-broken `.torrent`
   file intake (queued via aria2 `addUri`, no `addTorrent` anywhere).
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
