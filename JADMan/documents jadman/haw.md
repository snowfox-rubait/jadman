# JADM — Project Status & Refactor Plan

---

## UI Reference

### Middle Panel Columns

| Name | Size | Rate | Time Left | Status |
|------|------|------|-----------|--------|
| arch.iso | 2.7 GB | 4.2 MB/s | 6m 32s | 45% |
| ubuntu.iso | 1.1 GB | — | — | Queued |
| paper.pdf | 1.1 MB | — | — | Done |
| song.mp3 | 8.2 MB | 1.1 MB/s | 0m 44s | 71% |

---

## Keybinding Reference

### Navigation

| Key | Action |
|-----|--------|
| `h/l` | Move between panels |
| `j/k` | Move up/down in list |
| `J/K` | Scroll preview panel |
| `gg/G` | Jump to top/bottom |
| `Tab` | Cycle panel focus |

### Search & Help

| Key | Action |
|-----|--------|
| `/` | Fuzzy search |
| `?` | Help overlay |
| `q` | Quit |

### Selection

| Key | Action |
|-----|--------|
| `space` | Toggle select (checkbox style) |
| `v` | Visual select (range style) |

### Download Control

| Key | Action |
|-----|--------|
| `s` | Stop selected |
| `S` | Stop all |
| `p` | Pause selected |
| `rr` | Resume selected |
| `ra` | Resume all |
| `R` | Redownload selected |

> Note: `r` opens a submenu (`rr` / `ra`). `R` is a direct action with no submenu.

### Delete

| Key | Action |
|-----|--------|
| `dd` | Delete from list |
| `dD` | Delete from list + file |
| `da` | Delete all completed |
| `Esc` | Cancel submenu |

### Add

| Key | Action |
|-----|--------|
| `a` | Add URL |
| `A` | Batch add URLs |
| `i` | Import URL list from file |

### Sort (`m` submenu)

| Key | Action |
|-----|--------|
| `mn` | Sort by name |
| `ms` | Sort by size |
| `md` | Sort by date added |
| `mt` | Sort by time left |
| `mr` | Sort by transfer rate |
| `mS` | Sort by status |
| `m/` | Reverse sort |

### File Actions

| Key | Action |
|-----|--------|
| `o` | Open file |
| `O` | Open containing folder |
| `c` | Copy URL |
| `e` | Edit download |

### Overlays & Misc

| Key | Action |
|-----|--------|
| `I` | Full info overlay |
| `L` | Logs overlay |
| `t` | Schedule download |
| `:` | Command palette |
| `C` | Clipboard monitor toggle |

---

## What's Done

- `jadm-common` — types and protocol
- `aria2/client.rs` — RPC calls (add, status, pause, unpause, remove)
- `db/` — schema and queries
- `rpc/http.rs` — extension endpoint `/add`
- `rpc/unix.rs` — GetQueue and AddDownload
- `notify/`, `scheduler/`, `ffmpeg/hooks.rs`, `clipboard/monitor.rs`
- `main.rs` — all tasks spawned with `tokio::select`

---

## What's Incomplete

### Daemon

1. **yt-dlp integration is a stub** — `queue/manager.rs` ~line 80: the `Ytdlp` branch in `start_download` marks it downloading but does nothing. `run_ytdlp` in `runner.rs` is written but never called.
2. **RPC only handles 2 commands** — `unix.rs` returns `"Not implemented yet"` for PauseDownload, ResumeDownload, StopDownload, DeleteDownload.
3. **`detect.rs` uses sync `Command`** — must be replaced with `tokio::process::Command`.

### TUI

4. **Middle panel missing columns** — only Name, %, Status shown. Size, Rate, Time Left missing.
5. **No pacman progress bar** — detail panel shows raw text instead of `[######  ] 45%`.
6. **Categories hardcoded** — only 4 static items, not connected to actual downloads.
7. **Input handler is bare-bones** — only `q`, `j`, `k`, `h`, `l`, `Tab`, `p`, `r` wired. Missing: `s`, `S`, `dd`, `dD`, `da`, `rr`, `ra`, `R`, `a`, `A`, `i`, `m` submenu, `o`, `O`, `gg`, `G`, `J`, `K`, `/`, `?`.
8. **App state missing fields** — no sort state, no multi-select, no category selection, no double-key tracking.

### Extension

9. **Chrome doesn't pass cookies** — `background.js` sends url + referrer only. Cookies are needed to pass authenticated sessions to aria2.
10. **Firefox intercepts everything blindly** — no URL filtering at all.

### Hardcoded Strings (need to move to config)

| Value | Location |
|-------|----------|
| `/home/rubait/Downloads` | `unix.rs`, `http.rs` |
| `http://localhost:6800/jsonrpc` | aria2 URL |
| `/tmp/jadm.sock` | socket path |

---

## Priority Order

1. Fix yt-dlp `start_download` — spawn the tokio task via `run_ytdlp`
2. Finish RPC handlers — pause/resume/stop/delete in `unix.rs`
3. Fix TUI columns — add Size, Rate, ETA to middle panel
4. Pacman progress bar — in detail panel
5. More keybinds — at minimum `s`, `dd`, `rr`, `ra`, `a`
6. Config file — remove all hardcoded paths

---

## File-by-File Changes

### `crates/jadm-daemon/src/ytdlp/detect.rs`
- Replace sync `Command` with `tokio::process::Command`
- Remove unused `Aria2Client` import

### `crates/jadm-daemon/src/queue/manager.rs`
- Fix `start_download` yt-dlp branch to actually spawn the task
- Add `pause_download`, `resume_download`, `stop_download`, `delete_download`
- Fix hardcoded `/home/rubait/Downloads`
- Fix `sync_with_engines` to track yt-dlp tasks
- Track yt-dlp task handles

### `crates/jadm-daemon/src/rpc/unix.rs`
- Add handlers for PauseDownload, ResumeDownload, StopDownload, DeleteDownload
- Fix hardcoded path

### `crates/jadm-daemon/src/rpc/http.rs`
- Fix hardcoded path

### `crates/jadm-daemon/src/clipboard/monitor.rs`
- Fix hardcoded path

### `crates/jadm-tui/src/app.rs`
- Add `CategoryFilter` enum
- Add sort state
- Add `selected_ids: HashSet` for multi-select
- Add `pending_key` for double-key sequence tracking
- Add `scroll_offset` for preview panel

### `crates/jadm-tui/src/ui/layout.rs`
- Add Name, Size, Rate, ETA, % columns to middle panel
- Remove "Status" column (show only %)
- Add pacman progress bar in detail panel
- Make categories dynamic
- Improve detail panel formatting

### `crates/jadm-tui/src/input/handler.rs`
- Wire all missing keybinds
- Handle double-key sequences: `gg`, `dd`, `dD`, `da`, `rr`, `ra`, `mn`, `ms`, `md`, `mt`, `mr`, `mS`, `m/`

### `crates/jadm-common/src/protocol.rs`
- Add commands: BatchAdd, Schedule, StopAll, DeleteAllCompleted

### `extension/chrome/background.js`
- Pass cookies via `chrome.cookies.getAll`
- Improve URL detection

### `extension/firefox/background.js`
- Add URL filtering (match Chrome behavior)

### `extension/chrome/manifest.json` & `extension/firefox/manifest.json`
- Add `cookies` permission
