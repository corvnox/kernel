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
| Event sanitization | strips controls/DEL/bidi/zero-width/line separators; title/notification 512, cwd 4096, URI 1024 chars | `osc_events_and_sanitization`, `sanitizer_strips_zero_width_and_line_separators` |
| DECRQCRA gated off | `Policy::decrqcra` default false; no checksum reply in this milestone | `replies_and_decrqcra_policy` |
| DCS/APC/OSC 1337 no-op | parser drains/caps; sink callbacks default no-op; unknown OSC ignored | `osc_52_and_escape_sequences_no_side_effects` |
| Alt-screen isolation | alt grid separate; `ED 3` and alt scrolls do not touch primary scrollback | `alt_screen_erase_scrollback_does_not_touch_primary_history` |
| Wide-cell invariants | overlap clear, row repair on insert/delete/resize; no orphans | `insert_delete_and_resize_preserve_wide_invariants`, `join_at_last_column_does_not_create_orphan_wide` |
| UTF-8/malformed input | lossy replacement and safe ignore; no panic | `invalid_utf8_and_pending_sequence_before_escape` |

## Current testing surface

- Chunking: every stream in `tests/chunking.rs` is fed whole and at every chunk
  size `1..=len`; final rows, events, and replies must match. `tests/fuzz_smoke.rs`
  feeds 60 deterministic pseudo-random 96-byte blobs, comparing whole input with
  3-byte splits and asserting replies `<= 64` without panics.
- Behavioral integration tests cover text/editing/wide invariants, modes/alt/
  resets, SGR/OSC/palette/queries, and security limits (30 tests, 0 unit tests).
- Hand-written invariants: wide leader/continuation pairing checks in
  `text_and_editing.rs`; reset and queue-size assertions elsewhere.
- Not yet present: `proptest` properties (reflow/damage/reset), `cargo-fuzz`
  targets, golden transcripts, differential/conformance suites, PTY/app matrix,
  Miri/coverage/benchmarks. `deny.toml` exists but CI does not run `cargo deny`.

## Known gaps and not-yet defenses

- Future renderer/view: damage equivalence and no screen mutation; pixel/GPU
  output is untrusted-content sensitive.
- Graphics/media: no Sixel/Kitty/iTerm2/OSC 5522 decode, quota objects, temp-dir
  policy, or hostile fixtures yet; must reject before allocation when added.
- Input encoder: no Kitty keyboard stack/limits, modifyOtherKeys, paste CR/LF/ESC
  protection, or mouse/paste/focus reset-safety yet.
- Policy behavior: sync `?2026` hold/timeout, mode `?2027` semantics, DECRQCRA
  checksum, `?69` margins, selection/marks storage, reflow, and scrollback reading
  are not implemented.
- Current code notes: `Policy::decrqcra = true` still emits nothing; DECRQM
  reports 0/1/2 (no 3/4).

## Checklist for future changes

- Add handlers in named `protocol/` modules wired from the dispatcher; never add
  parser state here; ignore unknown/malformed input safely.
- Validate and bound before allocation; use checked arithmetic and no
  `unwrap`/panic on untrusted input; keep `#![forbid(unsafe_code)]` and
  `no_std + alloc`.
- Sanitize and cap every string emitted in an event; strip C0/C1/DEL/bidi/
  zero-width/line separators; keep policy events side-effect free.
- Preserve queue caps, per-feed reply budget, DECRQCRA default off, OSC 8 scheme
  allowlist, OSC 52 event-only mode, alt-screen scrollback isolation, and wide
  invariants.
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
