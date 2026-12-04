# JADMan Documentation Audit (2026-12-04)

Scope: all 38 Markdown files in the repo at `main` 94431e8, cross-matched
against the codebase. Claims were resolved from code where code is decisive;
items code cannot settle are listed under "Needs owner verification".

Historical record: current feature status is in `capabilities.md` after
PR #3. Where this audit's test results or clipboard, scheduler, and
speed-limit findings differ from `capabilities.md`, `architecture.md`, or
`roadmap.md`, those current documents supersede this audit.

## Conflicts resolved from code

1. **Cookie stdin piping is false.** README, feature checklist, DAEMON.md, and
   `cookie_integration_plan.md` claim decrypted Netscape cookies are piped to
   yt-dlp via stdin (`--cookies -`) and never touch disk. The runner writes a
   `NamedTempFile` and passes `--cookies <path>`. The plan's Step 1
   (`cookie_profiles` table) also does not exist in migrations. Actual
   integration: domain lookup in `~/.config/CookieJar/jar.db`, decrypt via
   `cookie-jar use` with password from TUI or `COOKIE_JAR_PASSWORD`.
2. **qBittorrent API version.** `jadman_real_capabilities.md` claims
   `webapiVersion` returns `v2.8.19`; code returns `2.0` (WEBUI.md is right).
   WEBUI.md's static `SID=JADMAN_SESSION_MOCK_ID` is stale after Phase 1:
   login now requires the per-run HTTP token and issues a per-run session.
3. **aria2 spawn arguments** in `jadman_real_capabilities.md`
   (`--rpc-listen-all=true --rpc-allow-origin-all=true`) are pre-Phase-1.
   Current spawn is loopback-only with a per-run RPC secret.
4. **Scheduler.** Engine is an empty 60s loop (all docs agree). DAEMON.md is
   right that the `scheduler_rules` table exists in the initial migration.
5. **Bandwidth limiting is not purely planned.** DAEMON.md lists it as
   planned, but `Request::SetSpeedLimit` and the Lua `set_limit` binding
   implement a global aria2 speed cap. Per-download caps do not exist.
6. **Clipboard monitor is not configurable.** DAEMON.md says it queues "if
   configured"; the monitor always queues any copied http(s) URL into a
   hardcoded `~/Downloads`. There is no config toggle.
7. **"Up to 16 connections" is unsupported.** No aria2 `split` or
   `max-connection-per-server` option is set anywhere; aria2 defaults apply.
8. **TUI keybindings.** README's active list omits Tab/BackTab panel
   switching, which exists. `analysis_results.md` claims `rr`, `dd`, `dD`
   sequences; the handler implements single keys only (`r`, `d`, `D`), plus
   `g`/`G`. Planned keys (`A`, `o/O`, `t`, `/`, `m*`) are absent, as README
   states.
9. **Ghost-mode mimicry is partial.** content.js dispatches a synthetic
   mousemove and a 1px scroll wiggle, so the checklist's "mimics human
   pointer patterns" overstates a minimal gesture. `roadmap.md` item 4 still
   lists human-like mimicking as future work. The owner's own note in
   `JADMan/checklist.md` (2026-06-29) says Camoufox works but the rest of
   ghost mode does not. Code cannot settle live effectiveness.
10. **Closed shadow DOM.** JADMan's own overlay uses closed shadow roots with
    cached native prototypes (true). "Pierces closed shadow roots" of pages
    is false; traversal can only walk open roots and regular DOM.
11. **Siphon 256KB chunks.** EXTENSION.md's chunk-size claim does not appear
    in `siphon_hook.js`; chunking exists but the stated size is unverified.
12. **Playlist partial completion is true.** The queue manager marks a
    playlist download Done when media files completed before cancellation.
13. **Roadmap "mode propagation" is false as stated.** There is no `mode`
    field flowing through HTTP `/add` and `/formats` endpoints (those routes
    do not exist). What exists: a `ghost_mode` boolean and yt-dlp
    `--impersonate` / `--extractor-args generic:impersonate` in ghost mode.
    Partitioned (CHIPS) cookie capture does exist in the extension.
14. **Windows TCP RPC is real.** The RPC server binds `127.0.0.1:6245` on
    Windows and the Unix socket elsewhere, as overview/DAEMON claim.
15. **`advanced/README.md` is stale.** A `cdm` Cargo feature exists but is
    empty; `scripts/cdm_extractor.py` already lives in `scripts/`, so the
    copy instructions describe an older layout.
16. **Debrid providers.** OPTIONAL_DEPENDENCIES claims Real-Debrid, AllDebrid,
    and Premiumize; only `realdebrid.lua` exists.
17. **Notifications.** `notify.lua` calls the daemon's `jadm.notify`
    (notify-rust), not `notify-send`; the libnotify dependency note misleads.
18. **Camoufox install step is wrong.** OPTIONAL_DEPENDENCIES says to run
    `python scripts/download_camoufox.py` to download browser binaries; that
    script is the downloader itself.
19. **Database path is correct.** DB is `ProjectDirs` data dir + `jadm.db`
    (`~/.local/share/jadm/jadm.db` on Linux), WAL mode on.
20. **Absolute `file:///home/test/...` links** appear across overview,
    real-capabilities, roadmap, audit reports. They break for every other
    reader and must become relative links.
21. **`analysis_results.md` contradicts itself**: Torrent/Arr sits under
    "Partially Done" with status "Fully implemented", and its EdgeCourseBD
    scraper note is obsolete (separate project now). Its Wayback claim is
    true: the manager invokes `recovery_resolve` on failure.
22. **`sanity_check_plan.md` is superseded** by `phase1_hardening.md`; its
    unchecked steps were effectively executed during Phase 1.
23. **Website plan is realized.** `website/` exists with the described files;
    `website_launch_plan.md` is history, not a plan.
24. **"Fully Functional" labels** in `jadman_real_capabilities.md` mean
    code-present, not live-verified. No doc may claim live verification for
    extension capture, MITM, Arr against real Sonarr, or Camoufox until the
    held Phase 2 verification matrix runs.

## Duplicate and stale inventory

- `JADMan/documents jadman/` holds older copies of README, manual,
  architecture, features, and optional-dependencies. All differ from the
  `docs/` versions; CONTRIBUTING is byte-identical. `haw.md` in that folder
  is unique: an older status/refactor plan whose keybinding spec (sort
  submenu, file actions) and hardcoded-strings list exist nowhere else.
  Preserve those two lists into the final architecture/roadmap docs.
- Root `ARCHITECTURE.md` and `docs/ARCHITECTURE.md` are different documents
  with the same name. Root one mixes current and future components (VFS in
  the daemon diagram, bot webhooks) without status markers.
- `JADMan/checklist.md`, `dependencies.md`, `tasks.md` are owner scratch
  notes. The checklist's test list and the 2026-06-29 ghost-mode note are
  unique verification input; migrate them into the capabilities doc.

## Proposed final document set

Keep and rewrite: `README.md` (claims corrected), `docs/manual.md`,
`docs/architecture.md` (merge docs/ARCHITECTURE + overview + interception +
haw.md unique lists), `docs/capabilities.md` (verified matrix replacing
real-capabilities + feature checklist + features/*), `docs/roadmap.md`
(merge roadmap + advanced bypass + planned items), `docs/security.md`
(Phase 1 record + superseded sanity plan), `docs/optional_dependencies.md`
(corrected), `CONTRIBUTING.md`.

Delete after merge: root `ARCHITECTURE.md`, `docs/jadman_overview.md`,
`docs/jadman_real_capabilities.md`, `docs/jadman_feature_checklist.md`,
`docs/features/*`, `docs/interception_architecture.md`,
`docs/analysis_results.md`, `docs/codebase_audit_report.md`,
`docs/project_review.md`, `docs/cookie_integration_plan.md`,
`docs/sanity_check_plan.md`, `docs/website_launch_plan.md`,
`docs/advanced_bypass_roadmap.md`, `advanced/README.md`, and the whole
`JADMan/` tree.

## Dispositions (owner delegated resolution 2026-12-04)

- Fix docs to match code: cookie temp-file flow, webapiVersion/SID, aria2
  spawn args, global speed limit, clipboard always-on behavior, TUI keys,
  shadow-DOM wording, siphon chunk size, mode/ghost_mode wording, debrid
  provider list, notify mechanism, Camoufox install step, relative links.
- Move to roadmap as future work (good ideas, not current features):
  stdin cookie injection, aria2 split/connection config, scheduler loop,
  per-download speed caps, clipboard config toggle, planned TUI keys
  (batch add, open file/folder, search, sort submenu), human-like event
  mimicking, SourceBuffer capture, extension footprint masking, domain
  auto-mapping, browser-native Range resume, AllDebrid/Premiumize plugins,
  FUSE/VFS, smart bandwidth throttling, WebUI dashboard.
- Delete as deprecated after preserving unique content: cookie integration
  plan (superseded by actual jar.db integration), sanity check plan
  (superseded by Phase 1 record), website launch plan (realized), analysis
  results and audit reports (history folded into security/architecture),
  advanced bypass roadmap (future items moved to roadmap), nested
  `JADMan/` tree (haw.md keybinding spec and hardcoded-strings list, plus
  the owner test checklist, preserved into architecture/capabilities).

## Needs owner verification (code cannot settle)

1. Ghost mode live status: does anything beyond Camoufox work today?
2. Has the Arr API ever been tested against a real Sonarr/Radarr?
3. Has the MITM proxy ever run live with CA installed?
4. Windows, macOS, and Android/Termux: ever run, or CI-build only?
5. Extension pause (Silent Observer) behavior: tested?
6. `.torrent` file intake via the Arr API: ever observed working?

## Live test results (Docker container on owner's PC, 2026-12-04)

Owner authorized container testing instead of answering from memory.
Verified: daemon/RPC, aria2 download, yt-dlp download and formats (only
with `curl-cffi` installed), HTTP auth/session/version, range streaming,
siphon reassembly, delete, restart recovery, Lua plugin loading, TUI
rendering, native-manifest install. Proven broken: `.torrent` file intake
(aria2 rejects the local path), `SetSpeedLimit` over the socket, daemon
exit when no clipboard session exists. Blocked by environment: Camoufox
browser download hit a GitHub API rate limit; extension capture produced
no native-messaging traffic under headless Chromium. Still unverified:
real Sonarr/Radarr, MITM live, non-Linux runtimes, extension pause.
Full matrix in `capabilities.md`. Consolidation applied: final set is
README, CONTRIBUTING, and docs/{manual,architecture,capabilities,roadmap,
security,OPTIONAL_DEPENDENCIES,documentation_audit,phase2_backlog}.md.
