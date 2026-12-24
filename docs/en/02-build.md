# corvnox-kernel — build

English | [Español](../es/02-build.md)

## Toolchain and crate settings

- `rust-toolchain.toml` pins `channel = "1.100.0"`.
- `Cargo.toml`: package `corvnox-kernel`, version `0.1.0`, edition `2024`,
  `rust-version = "1.100"`, license `GPL-3.0-or-later`.
- `#![no_std]`, `#![forbid(unsafe_code)]`, `extern crate alloc`.
- Lints: `unsafe_code = "forbid"`, `clippy::all` at warn (CI adds `-D warnings`).
- `Cargo.lock` is committed and pins the git dependencies; no third-party dependencies.
- `deny.toml` allows `GPL-3.0-or-later`, denies multiple versions and yanked
  crates; it is policy configuration, not invoked by CI.

## Dependencies (git)

| Dependency | Source | Role |
|---|---|---|
| `corvnox-vt` | `corvnox/libs` | streaming parser, `ParserLimits`, `Params`, `Perform` |
| `corvnox-text` | `corvnox/libs` | `Cluster`/`ClusterTable`, `char_width` |
| `corvnox-types` | `corvnox/libs` | `Attrs`, colors, `CellPos`, `CellSize` |

Direction: `corvnox-kernel` -> `corvnox-vt` -> `corvnox-text` -> `corvnox-types`,
with direct kernel edges to `corvnox-text` and `corvnox-types`. They resolve from
the separate `corvnox/libs` repository; this repository is a single root package,
not a Cargo workspace with members.

## Commands

From `kernel/`:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

`--all`/`--workspace` match the Corvnox standard command lines and operate on the
single package. For a quick local check omit `-- --check` from `cargo fmt`, or run
`cargo test --workspace <test_name>`.

## CI

`.github/workflows/ci.yml` runs on pushes to `main` and pull requests:
`ubuntu-latest`, `actions/checkout` and `dtolnay/rust-toolchain` pinned by SHA,
toolchain `1.100.0` with `rustfmt` and `clippy`, then the three commands above.
Read-only `contents` permission. No fuzz, deny, semver, or bench job yet.

## Test layout

All current tests are integration tests in `tests/` (16 files, 90 tests; 0 unit tests in `src/`):

- `tests/text_and_editing.rs` — printing, controls, wrap, clusters/charsets,
  erase/insert/delete/BCE, margins/scrollback, wide invariants/resize.
- `tests/modes_and_alt.rs` — private/ANSI modes, DECRQM, origin, alt screen,
  DECSC/DECRC, XTSAVE/XTRESTORE, RIS/DECSTR, tabs, DECSCUSR.
- `tests/sgr_and_osc.rs` — SGR forms, OSC events/sanitization (incl. OSC 1),
  replies/policy, non-query DCS/APC/iTerm2 no-op, hyperlink allowlist/clipboard.
- `tests/decrqcra.rs` — policy gate, reply/negation, rectangle bounds,
  empty/inverted zero, attributes/extended spaces/first-row trimming, undrawn/BCE.
- `tests/decrqcra_screen.rs` — DEC 8-bit mapping/charsets/wide cells, alt/
  scrollback isolation, defaults/clamping, origin mode with both margins.
- `tests/decrqcra_limits.rs` — id echo/u16 clamp, zero-padded hex/u16 wrap,
  per-feed budget/reply cap, chunk invariance, malformed/private/old syntax.
- `tests/dcs_getcap.rs` — XTGETTCAP known/unknown names, malformed/empty
  requests, raw name echo, capture cap, per-feed reply budget.
- `tests/dcs_reqss.rs` — DECRQSS canonical SGR, margins, cursor style, unknown
  settings, chunk splits, non-query DCS/APC no-op.
- `tests/horizontal_margins.rs` — DECSLRM/`?69` gating, origin/DSR, cursor
  motions, printing/wrapping, wide placeholders, autowrap off.
- `tests/horizontal_margins_scroll.rs` — ICH/DCH/IL/DL and SU/SD rectangle
  scrolling, seam repair, scrollback gating, reset/resize/alt lifecycle.
- `tests/security_limits.rs` — bounded queues, parser cap, clipboard event-only,
  reply burst caps.
- `tests/chunking.rs` — whole vs every byte split equivalence, invalid UTF-8.
- `tests/fuzz_smoke.rs` — deterministic pseudo-random bytes, panic/split checks.
- `tests/reflow_{wrap,scrollback,lifecycle}.rs` — soft-wrap flags, reflow/scrollback repack, cursor/pending wrap, wide degradation, lifecycle.

## License headers

Every source file starts with `// SPDX-License-Identifier: GPL-3.0-or-later`.
Root `LICENSE` (GPLv3) and `NOTICE` cover code; documentation is `CC-BY-SA-4.0`
unless a file says otherwise, and doc code snippets inherit GPL-3.0-or-later.

## Adding a module or test (RFMT)

See [`docs/en/40-standards/05-code-structure.md`](../../../docs/en/40-standards/05-code-structure.md).

- Put behavior in a responsibility file/folder (`protocol/`, `screen/`);
  `mod.rs`/`lib.rs` only wire modules and explicit re-exports (no `pub use *`).
- Keep files cohesive (review target ~100-200 lines); split into
  `<responsibility>/<subresponsibility>/...`; never add `utils.rs`, `helpers.rs`,
  `common.rs`, or `misc.rs`.
- Protocol handlers go in named modules called from `protocol/dispatcher.rs` or
  `protocol/csi/dispatch.rs`; do not grow parser state. Dependencies point to
  lower/peer concepts only; keep `pub` minimal and document public items.
- Add behavior tests under `tests/` with descriptive names; private unit tests
  may stay in-file behind `#[cfg(test)] mod tests`. Cover chunk splits (whole, one
  byte, random), bounded queues/replies, malformed input, wide invariants; update docs.
