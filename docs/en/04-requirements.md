# corvnox-kernel — requirements

English | [Español](../es/04-requirements.md)

## Scope

M0 is the single root crate `corvnox-kernel`. The full target kernel from the
meta docs (full protocol tiers, renderer/session contracts) and the separate
`corvnox-input` repo are not implemented yet.

## Functional requirements

Current (implemented and tested):

- FR-C1 Pure `no_std + alloc`, `unsafe`-free crate; no OS/I/O/GPU/window/clock/
  async/plugin deps; only git crates from `corvnox/libs`: `corvnox-types`,
  `corvnox-text`, `corvnox-vt`.
- FR-C2 Feed arbitrary byte chunks; UTF-8 decoding and final screen/events/
  replies are independent of chunk boundaries.
- FR-C3 Screen model: interned clusters, wide/continuation pairs, pending wrap,
  autowrap off, insert mode, margins (vertical/horizontal), origin mode, tabs,
  DEC Special Graphics, alt screen, bounded primary scrollback, cursor save/
  restore, row damage, soft-wrap flags, full-margin resize reflow/repack, wide repair, no orphans.
- FR-C4 Protocol subset from [the specification](01-specification.md): C0/ESC/
  CSI/SGR/OSC, palette/dynamic colours OSC 4/10/11/12/104/110/111/112, DECRQM,
  DECLRMM/DECSLRM, DA1/DA2, DSR/CPR, XTVERSION, XTGETTCAP/DECRQSS, DECSCUSR,
  XTSAVE/XTRESTORE, RIS/DECSTR, and policy-gated DECRQCRA checksums.
- FR-C5 Emit policy events for BEL, title (OSC 0/1/2), cwd, clipboard read/write,
  notification, progress, shell marks, and hyperlinks; never perform side effects.
- FR-C6 Bounded event/reply queues and per-feed reply budget; configurable
  `TerminalConfig` with dimension clamps on construction and resize.

Target (not yet implemented):

- FR-T1 Future workspace split for additional kernel crates if needed; input
  encoding already lives in the separate `corvnox-input` repo.
- FR-T2 Full P0 (remaining mode/reply/reset scopes, XTCHECKSUM `CSI Ps#y`), P1 (Kitty keyboard,
  modifyOtherKeys, IME, OSC 5522/1337 policy, Sixel/Kitty graphics descriptors,
  marks/command blocks), and P2 (OSC 66, DnD, tmux gateway, agents).
- FR-T3 Policy-side storage/views: selection, marks, command blocks, renderer
  `FrameInput`/snapshot, damage equivalence, image descriptors/quotas.
- FR-T4 Kernel never decodes media or executes policy; payloads go to owners
  with explicit quotas.

## Non-functional requirements

- Determinism: no clocks, randomness, environment, fs, network, or global state;
  tests are reproducible from bytes and config.
- Safety: no panics on untrusted input; checked arithmetic, `get`, `try_from`;
  bounded collections; `unsafe` forbidden; no third-party dependencies.
- Environment: toolchain `1.100.0`, edition 2024, MSRV `1.100`, `no_std + alloc`;
  CI runs fmt, clippy `-D warnings`, `cargo test`.
- Documentation: bilingual EN/ES docs under `docs/`; public API documented; RFMT kept.

## Resource bounds

| Bound | Value | Source |
|---|---|---|
| Grid dimensions | cols 1..=4096, rows 1..=2048 (min 1) | `config.rs`, `terminal.rs` |
| Parser limits | params 32, subparams 8, value 65535, intermediates 4 | `corvnox-vt` `ParserLimits` |
| Parser payloads | OSC 65,536 B; DCS 4 MiB; APC 65,536 B | `ParserLimits` |
| DCS query capture | 4096 B per query; exact headers only; replies share queue/budget | `protocol/dcs/state.rs`, `engine.rs` |
| Cluster | 64 UTF-8 bytes; max 65,536 interned/screen; `U+FFFD` fallback | `corvnox-text`, `screen/state.rs` |
| Scrollback | default 10,000 lines, configurable; FIFO drop oldest | `config.rs`, `screen/scrollback.rs` |
| Events / replies / per feed | 256 / 64 / 32 (`Policy.max_replies_per_feed`) | `engine.rs`, `events.rs`, `replies.rs`, `config.rs` |
| XTSAVE / DECRQM | 64 saved modes / up to 8 modes per query | `screen/modes/set.rs`, `protocol/csi/modes.rs` |
| OSC caps | title 512, cwd 4096, URI 1024, notification 512 chars, clipboard 8192 B | `protocol/osc.rs` |

## Security requirements and defaults

OSC 52 is event-only (selection `c p q s 0..7`, read `?` or write payload up to
8192 B, no clipboard access). OSC 8 emits only sanitized `http`/`https`/`mailto`
URIs up to 1024 chars, with no auto-open and labels ignored. Event strings are
sanitized and capped. DECRQCRA defaults off (off skips all work); when enabled
it clamps to the active grid, never samples scrollback/inactive grids, wraps
sums u16, and shares the bounded reply queue/per-feed budget (no scan when
exhausted). XTCHECKSUM (`CSI Ps#y`) is not implemented; XTGETTCAP/DECRQSS use a
4096 B capture cap and bounded replies, while non-query DCS/APC are parsed with
caps and no kernel action; unsupported OSC numbers are ignored. Alt screen keeps
scrollback isolated, `ED 3` and alt scrolls never touch primary history, and
queues/budgets are bounded. See [security and testing](05-security-testing.md).

## Testing strategy and coverage

- `cargo test --workspace`: 90 integration tests in 16 files (0 unit tests)
  covering text/editing/wide, horizontal margins/rectangle scrolling, modes/alt/
  resets/tabs, SGR/OSC/DCS queries/DECRQCRA checksums/security, limits, soft-wrap
  reflow/scrollback/cursor/lifecycle, chunk splits, fuzz smoke.
- Coverage is hand-written integration tests; no `proptest`, `cargo-fuzz`, golden snapshots, differential/conformance suites, PTY/app matrix, or benchmarks yet.

## Next milestones

1. Complete P0 semantics/reset/query matrix; add golden chunk-split tests,
   reset-table/property tests (damage, wide, reset), and fuzz targets.
2. Split the target workspace and add `corvnox-input` (keyboard/mouse/paste/
   focus/IME) with key-matrix and bounded-stack tests.
3. Add marks/selection storage, read-only view/renderer contract, and
   damage-equivalence tests; keep graphics decode outside the kernel.
4. Add P1/P2 policy listeners and hostile-fixture/fuzz suites; wire deny/audit,
   semver, and docs checks into CI as the repository matures.
