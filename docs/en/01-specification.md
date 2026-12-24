# corvnox-kernel — specification

English | [Español](../es/01-specification.md)

## Architecture and RFMT module map

`src/lib.rs` wires modules and re-exports public API only. `src/terminal.rs` is the `Terminal` facade; `src/engine.rs` is the `Perform` sink state (screen, events, replies, policy). `src/config.rs` holds `TerminalConfig`/`Policy` and grid caps; `src/events.rs` holds `CoreEvent`/`ShellMarkKind` and the bounded event queue; `src/replies.rs` holds the bounded reply queue.

`src/screen/`: `state.rs` (`Screen`), `cell.rs`, `cursor.rs`, `charset.rs`, `damage.rs`, `print.rs`, `motion.rs`, `erase.rs`, `shift.rs`, `lifecycle.rs`, `scrollback.rs`, `grid/{model,resize,scroll,tabs}.rs`, `modes/{model,getters,set,query}.rs`. `src/style/{mod,palette}.rs` holds the 256-colour palette and dynamic colours.

`src/protocol/`: `dispatcher.rs` implements `Perform`; `control.rs` (C0), `esc.rs` (ESC), `csi/{dispatch,cursor,edit,modes,queries,param}.rs`, `sgr.rs` (SGR), `osc/{mod,dispatch,handlers,color}.rs` (OSC and palette). DCS/APC callbacks are not implemented: the parser drains and caps them, and the kernel performs no action.

## Public API contract

- `TerminalConfig { cols, rows, scrollback_lines, parser_limits, policy }`; `TerminalConfig::new(cols, rows)`; `Default` = 80x24; `scrollback_lines` defaults to `DEFAULT_SCROLLBACK_LINES` (10_000). `Policy { decrqcra, max_replies_per_feed }`; defaults `false`, `32`.
- `Terminal::new(config)` clamps `cols` to `1..=4096` and `rows` to `1..=2048`; `resize(cols, rows)` uses the same clamps. `feed(&mut self, bytes: &[u8])` resets the per-feed reply budget; `feed_str(&mut self, text: &str)`; `screen() -> &Screen`; `modes() -> &Modes`; `take_events() -> Vec<CoreEvent>`; `take_replies() -> Vec<Vec<u8>>`.
- `Screen`: `size() -> CellSize` (rows, cols), `cursor() -> CellPos` (zero-based), `row_text(row) -> String` (blanks to spaces, continuations skipped), `text_at(CellPos) -> Option<&str>` (leading/narrow cell cluster only), `cell(CellPos) -> Option<&Cell>`, `alt_active()`, `scrollback_len()`, `damage() -> &Damage`.
- `Cell`: `width()`, `attrs()`, `is_blank()`. `CellWidth`: `Narrow`, `Wide`, `Continuation`. `Damage`: `mark_full()`, `clear()`, `is_full()`, `is_row_dirty(row)`.
- `Modes` getters: `application_cursor_keys`, `application_keypad`, `origin_mode`, `auto_wrap`, `insert_mode`, `newline_mode`, `cursor_visible`, `cursor_blink`, `cursor_style`, `focus_events`, `bracketed_paste`, `sync_output`, `grapheme_clustering`, `mouse_mode`, `mouse_sgr`, `mouse_utf8`, `mouse_urxvt`, `mouse_pixel`, `left_right_margin`. `MouseMode`: `Off`, `X10`, `Normal`, `ButtonEvent`, `AnyEvent`. Defaults: autowrap and cursor visible on; other modes off.
- Palette/dynamic colours live in `src/style/palette.rs` (internal) and are readable via `Screen::palette_color`, `default_fg`, `default_bg`, `cursor_color`; cells keep unresolved `ColorSpec` values.
- `CoreEvent`: `Bell`, `TitleChanged(String)`, `CwdChanged(String)`, `ClipboardRead { selection }`, `ClipboardWrite { selection, payload }`, `Notification(String)`, `Progress { state, percent }`, `ShellMark { kind, exit_code }`, `Hyperlink { uri }`. `ShellMarkKind`: `PromptStart`, `PromptEnd`, `CommandStart`, `CommandEnd`.

## Screen model invariants

- Cells hold an interned cluster id, width class and `Attrs`; colors remain unresolved `ColorSpec` values. Blank cells have no cluster and are `Narrow`.
- Cluster joining is conservative (`corvnox-text`): zero-width scalars extend the previous cluster (VS16 raises width 1 to 2); a scalar after ZWJ extends it; two regional indicators form a width-2 cluster; otherwise a new cluster starts. A cluster is capped at 64 UTF-8 bytes; a screen holds at most 65,536 clusters, then uses a `U+FFFD` fallback of width 1. `?2027` is tracked as a flag, but display-level grapheme joining is always applied.
- Width is clamped to 1 or 2 (standalone zero-width scalars take one cell). Wide cells are a `Wide` leader plus a `Continuation`; erase, insert/delete, resize, and overlap repair leave no orphan wide/continuation cells.
- Printing at the last column sets `pending_wrap` (cursor stays there); the next printable wraps; cursor motion clears the flag. With autowrap off, a wide cell that does not fit is dropped. Insert mode shifts right before printing.
- Scroll margins define top/bottom; invalid margins reset to full screen. Origin mode (`?6`) offsets `CUP` and `DSR 6` by the top margin; vertical motions stay in the region. `?69` left/right margin is tracked as a flag only.
- Alt screen (`47`/`1047`, no cursor save; `1049`, save/restore cursor) swaps in a fresh grid and preserves the primary. Scrollback records only primary full-region upward scrolls, is bounded FIFO, and is never written or erased while alt is active. `ED 3` clears scrollback only on primary.
- Damage is row-level plus a `full` flag; construction, resets, alt switches, resize, and scrolls mark full or rows dirty.
- Cursor save (`DECSC`/`CSI s`) stores position, attributes, origin, and autowrap; restore applies them when present. Charsets support G0/G1 ASCII and DEC Special Graphics with SO/SI; default ASCII.

## Implemented P0 behavior

- Input: UTF-8 and chunk-independent streaming through `corvnox-vt` with parser limits. C0: BEL (event), BS, HT, LF/VT/FF, CR, SO/SI; others ignored.
- ESC: `7`/`8` save/restore, `D` index, `E` CR+index, `H` tab set, `M` reverse index, `c` RIS, `=`/`>` keypad flag, `Z` DA1, `(`/`)` charset designators, `#8` alignment fill.
- CSI: cursor `A B C D E F G \` d H f`; erase `J K X`; insert/delete chars `@ P`; lines `L M S T`; margins `r`; save/restore `s u`; tabs `g I Z`; ANSI modes `4`/`20`; private modes `1 6 7 12 25 69 9 1000 1002 1003 1004 1005 1006 1015 1016 2004 2026 2027`; alt modes `47 1047 1048 1049`; XTSAVE/XTRESTORE `CSI ? mode s/r`; DECRQM `CSI ? mode $p` (up to 8 modes per sequence; 1 set, 2 reset, 0 unknown); DECSCUSR `CSI Ps SP q` (0..=6, else 0); DECSTR `CSI ! p`.
- SGR: 0 reset; 1/2/3/5/6/7/8/9 flags; 21 double underline; 22 clears BOLD and DIM; 23/24/25/27/28/29 resets; 30-37/39, 40-47/49, 90-97, 100-107; 38/48/58 with colon or semicolon indexed/256 and 24-bit RGB forms; `4:x` underline styles 0..=5; 53/55 overline; 59 underline color reset. Erase/insert blanks use BCE (current background, other attributes default).
- Queries/replies: DA1 `ESC[?1;2c` (`CSI c` with no/zero param and `ESC Z`); DA2 `CSI > c` -> `ESC[>0;100;0c`; XTVERSION `CSI > 0 q` -> `DCS>|corvnox-kernel(0.1.0)ST`; `DSR 5` -> `ESC[0n`; `DSR 6` -> CPR adjusted for origin mode. DECRQCRA (`CSI ... $y`) is gated by `Policy::decrqcra` (default off) and emits nothing in this milestone even if enabled.
- OSC events/palette: 0/2 title; 7 cwd; 8 hyperlink URI; 9 notification and `9;4;state[;percent]` progress (state 0..=4, percent 0..=100 if valid); 52 clipboard read (`?`) or write; 133 A/B/C/D marks with optional `D;code`; 777 `notify;title;body`. Palette/dynamic colours: 4 indexed set/query, 10/11/12 default fg/bg/cursor set/query, 104 reset indexed (all or listed; max 16 entries per OSC), 105 reserved/no-op, 110/111/112 reset fg/bg/cursor; queries reply `OSC <n>[;idx];rgb:RRRR/GGGG/BBBB ST`. Other numbers are ignored. Strings are sanitized (control, DEL, listed bidi/zero-width/line-separator ranges removed) and capped: title/notification 512 chars, cwd 4096, URI 1024; clipboard payload 8192 bytes with selection `c p q s 0..7`; OSC 8 allows only `http`, `https`, `mailto`.

## Non-goals and not yet implemented

No image/media decode (Sixel, Kitty graphics, iTerm2 `OSC 1337`, `OSC 5522`), no Kitty keyboard or input encoder, no selection/marks/command-block storage, no renderer/pixels, no reflow, no sync hold/timeout (`?2026` is a flag only), no `?2027` behavior beyond the flag, no left/right margin behavior, no DCS/APC handoff, no full P1/P2, no config parsing or policy execution. The target layout lives in the meta repository; this crate is a first milestone.

## Policy event semantics and reset matrix

The kernel never reads/writes the clipboard, opens links, shows notifications, writes files, or decodes media. Events are queued (capacity 256, oldest dropped) until `take_events()`; replies are queued (capacity 64, oldest dropped) until `take_replies()`, with at most `max_replies_per_feed` (default 32) accepted per `feed` call. Hosts confirm/deny and audit.

| State | RIS (`ESC c`) | DECSTR (`CSI ! p`) |
|---|---|---|
| Cells/cursor grid | new blank grid | preserved |
| Alt screen / saved main | exited/cleared | preserved |
| Attributes, saved cursor | reset/none | reset/none |
| Charsets, margins, tabs | reset | reset |
| Modes incl. mouse/paste/sync/2027/saved | default | `Modes::soft_reset` |
| Cluster table / fallback | rebuilt (`U+FFFD`) | preserved |
| Scrollback | cleared (cap kept) | preserved |
| Damage | full | full |
