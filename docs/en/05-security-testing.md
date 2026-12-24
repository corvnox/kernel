# corvnox-kernel — security and testing

English | [Español](../es/05-security-testing.md)

## Threat model (kernel layer)

All terminal output bytes are attacker-controlled. Trusted inputs are the host's
`TerminalConfig`/`Policy`/`ParserLimits` and the host code consuming events and
replies. Kernel-layer threats:

- Resource exhaustion: giant params, strings, OSC/DCS/APC payloads, cluster
  floods, queue bursts, large event/reply production.
- Escape injection into host UI/logs: controls, DEL, bidi overrides, zero-width
  characters, and line separators in titles, cwd, notifications, URIs, or
  clipboard payloads.
- Policy abuse: silent clipboard read/write, auto-opened links, notifications,
  screen scraping (DECRQCRA), media/file writes, or alt-screen/history leakage.
- Memory corruption/panics: invalid UTF-8, malformed/truncated sequences, orphan
  wide cells, unchecked arithmetic, out-of-range indices.
- The kernel is not the capability broker: it emits requests as events; hosts
  confirm/deny, apply capabilities, and audit. Replies go only to PTY input.

Out of scope for this milestone: renderer pixels/GPU, image/media decoders, input
encoding, IPC/plugins/agents, config parsing, and persistence.

## Implemented defenses and covering tests

| Defense | Implementation | Test(s) |
|---|---|---|
| Bounded events/replies | `EventQueue` 256, `ReplyQueue` 64, drop oldest | `event_and_reply_queues_are_bounded` |
| Per-feed reply budget | `Engine::begin_feed`, `Policy.max_replies_per_feed` (32); DECRQM caps 8 per sequence | `reply_bursts_are_capped_per_feed_and_per_sequence` |
| Parser payload caps | `ParserLimits` (params 32, subparams 8, value 65535, intermediates 4, OSC 64 KiB, DCS 4 MiB, APC 64 KiB); oversized OSC discarded | `oversized_osc_payload_is_discarded` |
| OSC 52 event-only | selection `c p q s 0..7`; read `?`/write event; 8192-byte payload cap; no clipboard access | `osc_clipboard_is_only_an_event`, `clipboard_payloads_are_bounded_and_selection_validated` |
| OSC 8 allowlist | only `http`/`https`/`mailto`, URI sanitized/capped, no auto-open, no label storage | `hyperlink_scheme_allowlist` |
| Event sanitization | strips controls/DEL/bidi/zero-width/line separators; title/notification 512, cwd 4096, URI 1024 chars | `osc_events_and_sanitization`, `osc1_icon_title_is_sanitized`, `sanitizer_strips_zero_width_and_line_separators` |
| DECRQCRA gated/bounded | `Policy::decrqcra` default false skips all work; when on: clamped active-grid rectangle, origin/margin offsets, no scrollback/inactive grid, u16 wrapping, replies share queue/budget and skip scan when exhausted | `replies_and_decrqcra_policy`, `per_feed_budget_and_reply_queue_are_bounded`, `origin_mode_offsets_by_both_margins_and_clamps` |
| DCS queries bounded / non-query no-op | exact `+q`/`$q` headers only with 4096 B capture cap; replies share queue/budget 32 per feed; other DCS/APC drained/capped and no-op | `dcs_query_capture_is_bounded`, `xtgettcap_burst_is_capped_per_feed`, `non_query_dcs_and_apc_remain_noops`, `osc_52_and_escape_sequences_no_side_effects` |
| Alt-screen isolation | alt grid separate; `ED 3` and alt scrolls do not touch primary scrollback | `alt_screen_erase_scrollback_does_not_touch_primary_history` |
| Wide-cell invariants | overlap clear, row repair on insert/delete/resize, margin seam blanking; no orphans | `insert_delete_and_resize_preserve_wide_invariants`, `join_at_last_column_does_not_create_orphan_wide`, `wide_chars_split_by_margin_seams_are_blanked` |
| UTF-8/malformed input | lossy replacement and safe ignore; no panic | `invalid_utf8_and_pending_sequence_before_escape` |

## Current testing surface

- Chunking: every stream in `tests/chunking.rs` is fed whole and at every chunk
  size `1..=len`; final rows, events, and replies must match;
  `tests/decrqcra_limits.rs` also checks whole-vs-chunked DECRQCRA replies.
  `tests/fuzz_smoke.rs` feeds 60 deterministic pseudo-random 96-byte blobs,
  comparing whole input with 3-byte splits and asserting replies `<= 64` without panics.
- Behavioral integration tests cover text/editing/wide invariants, horizontal
  margins/rectangle scrolling, modes/alt/resets, SGR/OSC/palette/DCS queries,
  DECRQCRA checksums/limits, reflow/wrap lifecycle, golden snapshots,
  deterministic properties, and security limits (114 tests, 0 unit tests).
- Hand-written invariants: wide leader/continuation pairing checks in
  `wide_invariants.rs`; reset and queue-size assertions elsewhere.
- Golden transcripts (`tests/golden_*.rs`) and deterministic properties
  (`tests/properties.rs`) check snapshots, chunk equivalence, invariants;
  `fuzz/fuzz_screen.rs` exists and benchmarks baseline is in `00-index`;
  conformance, PTY matrix, Miri/coverage are absent; `cargo deny` is not in CI.

## Known gaps and not-yet defenses

- Future renderer/view: damage equivalence and no screen mutation; pixel/GPU
  output is untrusted-content sensitive.
- Graphics/media: no Sixel/Kitty/iTerm2/OSC 5522 decode, quota objects, temp-dir
  policy, or hostile fixtures yet; must reject before allocation when added.
- Input encoder: no Kitty keyboard stack/limits, modifyOtherKeys, paste CR/LF/ESC
  protection, or mouse/paste/focus reset-safety yet.
- Policy behavior: sync `?2026` hold/timeout, mode `?2027` semantics,
  XTCHECKSUM (`CSI Ps#y`), horizontal scrolling (DECIC/DECDC/DECBI/DECFI),
  selection/marks storage and scrollback reading are not implemented.
- Current code notes: DECRQCRA (default off, bounded replies) implements xterm default
  checksums; translated clusters (e.g. DEC line drawing) count 0x1B; XTCHECKSUM absent; DECRQM 0/1/2.

## Checklist for future changes

- Add handlers in named `protocol/` modules wired from the dispatcher; never add
  parser state here; ignore unknown/malformed input safely.
- Validate and bound before allocation; use checked arithmetic and no
  `unwrap`/panic on untrusted input; keep `#![forbid(unsafe_code)]` and
  `no_std + alloc`.
- Sanitize and cap every string emitted in an event; strip C0/C1/DEL/bidi/
  zero-width/line separators; keep policy events side-effect free.
- Preserve queue caps, per-feed reply budget, DECRQCRA default off and bounded
  checksum replies, DCS query 4096 B capture/non-query no-op, OSC 8 allowlist,
  OSC 52 event-only mode, alt-screen scrollback isolation, and wide/margin invariants.
- Add tests per change: whole/1-byte/random chunk splits, malformed/huge inputs,
  wide/zero-width cells, reset matrix, event/reply caps; add fuzz/property
  coverage as the surface grows. Update both EN and ES docs; keep SPDX headers.

## Verification commands

Run in the `kernel/` repository root:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
# optional when cargo-deny is installed:
cargo deny check
```
