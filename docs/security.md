# Phase 1 Hardening

Phase 1 contains the daemon's local control planes before any Telegram bot
integration or feature expansion. Problems found in the 2026-12-04 audit and
their fixes are logged here.

## Problems and fixes

### aria2 RPC exposure

- Problem: a JADMan-spawned aria2c used `--rpc-listen-all=true` and
  `--rpc-allow-origin-all=true` with no RPC secret.
- Fix: spawned aria2c now uses `--rpc-listen-all=false`,
  `--rpc-allow-origin-all=false`, and a fresh per-run `--rpc-secret`.
  A pre-existing aria2c keeps its own configuration; set `JADM_ARIA2_SECRET`
  when that instance requires a secret.

### Unauthenticated mock qBittorrent HTTP API

- Problem: login set a static session cookie and add/delete/info handlers
  performed no session or Origin validation.
- Fix: the daemon writes a per-run HTTP token to `jadm_http_token` in the
  runtime directory with `0600` permissions on Unix. Login requires that
  token as the qBittorrent password (or as a Bearer token) and returns a
  per-run `SID` session cookie. Info, add, delete, and version handlers
  require the session cookie or Bearer token. Host and Origin headers are
  restricted to the local 6246 origins. The stream endpoint keeps the
  unguessable download UUID as its capability for media players, with the
  same Host/Origin guard.

### Cookie persistence and view exposure

- Problem: cookie fields were stored in SQLite and flattened into download
  views returned to clients.
- Fix: cookie material is memory-only. Inserts and updates write NULL for
  cookie columns, startup scrubs legacy cookie values, loads ignore stored
  cookie columns, and `DownloadView` redacts cookie fields before
  serialization.

### File path containment

- Problem: delete, stream, and move paths joined or accepted paths without
  canonical containment checks.
- Fix: file names must be a single normal path component, file paths are
  resolved inside the canonical download folder, moves require an existing
  regular source file, destinations tied to a download must stay in that
  download's folder, and moves never overwrite an existing destination.

### Shell post-processing

- Problem: video compression used yt-dlp `--exec` with an `sh -c` script and
  filename substitution.
- Fix: compression now runs ffmpeg directly with argument arrays after a
  successful download, using the final file paths reported by yt-dlp.

### Reproducibility and CI

- Problem: workflows built releases without a format, clippy, or test gate,
  and two workflows could create tag releases.
- Fix: `ci.yml` runs `cargo fmt --check`, `cargo clippy -D warnings`, and
  `cargo test` on pushes and pull requests with the pinned Rust 1.90.0
  toolchain. Release creation is consolidated in `build-release.yml`,
  including Debian packages and extension archives.

## Verification

- `cargo fmt --all -- --check` passes.
- `cargo clippy --workspace --all-targets -- -D warnings` passes.
- `cargo test --workspace` passes with 16 tests, including new coverage for
  aria2 spawn arguments, HTTP Host/Origin and password checks, cookie
  redaction and non-persistence, path containment, queue stop/delete
  behavior, and shell-free ffmpeg arguments.

## Deferred

- Extension least-privilege reduction (`cookies`, `debugger`, `scripting`,
  `<all_urls>`) needs its own design pass.
- Telegram bot integration remains deferred until the daemon contract stays
  green under the Phase 1 gates.
