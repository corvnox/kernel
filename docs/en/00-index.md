# corvnox-kernel — index

English | [Español](../es/00-index.md) · [Docs root](../README.md)

## Purpose

`corvnox-kernel` is the minimal trusted terminal kernel: a pure terminal core,
not an OS kernel. It parses byte streams through `corvnox-vt`, maintains the
screen model, and emits policy events and replies. It is `no_std + alloc`,
forbids `unsafe` (`#![forbid(unsafe_code)]`), and has no OS, I/O, GPU, window,
clock, async-runtime, or plugin dependency.

All terminal output is untrusted. Side effects such as clipboard access, opening
links, or showing notifications are never executed here; the kernel only emits
events for a host/session to decide and audit.

## Current milestone

This repository is the first milestone, not the full target layout described in
the architecture docs.

- Single root crate `corvnox-kernel` (v0.1.0, edition 2024, MSRV 1.100.0), with
  `src/` at the repository root.
- Dependencies resolve from `https://github.com/corvnox/libs` (`corvnox-types`,
  `corvnox-text`, `corvnox-vt`).
- Twenty-seven integration test files with 114 tests; no unit tests in `src/`.
- Implements a P0 subset: core screen model, horizontal margins, SGR, modes,
  resets, queries (incl. XTGETTCAP/DECRQSS and policy-gated DECRQCRA checksums),
  OSC policy events (incl. OSC 1 title), bounded replies/events, security
  defaults, soft-wrap flags and primary scrollback/grid reflow on resize.
- Not yet: workspace split into `crates/corvnox-kernel` + `crates/corvnox-input`,
  XTCHECKSUM (`CSI Ps#y`), graphics/media decode, renderer, selection/marks
  storage, full P1/P2.

## Documentation map

1. [Specification](01-specification.md) — architecture/RFMT map, API, screen
   invariants, implemented protocol surface, non-goals, reset matrix.
2. [Build](02-build.md) — toolchain, dependency sources, commands, CI, tests,
   RFMT workflow for adding modules/tests.
3. [Usage](03-usage.md) — Rust examples and behavioral notes.
4. [Requirements](04-requirements.md) — functional/non-functional requirements,
   limits, security defaults, testing, next milestones.
5. [Security and testing](05-security-testing.md) — threat model, defenses and
   tests, gaps, review checklist, verification commands.

## Dependencies and direction

Direct dependencies (all from `corvnox/libs`, pure, and `unsafe`-free):

| Crate | Source | Used for |
|---|---|---|
| `corvnox-types` | `corvnox/libs` | `Attrs`, `AttrFlags`, `ColorSpec`, `Rgb8`, `UnderlineStyle`, `CellPos`, `CellSize` |
| `corvnox-text` | `corvnox/libs` | `Cluster`, `ClusterTable`, `char_width` |
| `corvnox-vt` | `corvnox/libs` | `Parser`, `ParserLimits`, `Params`, `Perform` |

Direction: `corvnox-kernel` -> `corvnox-vt` -> `corvnox-text` -> `corvnox-types`
(the kernel also depends directly on the lower crates). No crate in this
repository consumes the kernel today. Target consumers (`corvnox-render`,
session/daemon, CLI, web core) are roadmap members.

## Benchmarks

Baseline with `cargo bench` (optimized, local run): `screen` 6.24 MiB/s,
`input` 15.32 MiB/s, `scroll` 122,998 lines/s. Targets live in `benches/`;
the `cargo-fuzz` screen target is under `fuzz/fuzz_screen.rs`.

## License

- Code: `GPL-3.0-or-later` (`../LICENSE`, `../NOTICE`).
- Documentation: `CC-BY-SA-4.0` unless stated otherwise; code snippets inherit
  `GPL-3.0-or-later`.
