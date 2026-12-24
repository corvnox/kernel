# corvnox-kernel

Minimal trusted terminal kernel for Corvnox Terminal: a pure `no_std + alloc`,
`unsafe`-free core that parses byte streams through `corvnox-vt`, keeps the
screen model, and emits policy events and replies without OS, I/O, GPU, window,
async-runtime, clock, or plugin dependencies.

## Layout (RFMT)

- `src/terminal.rs` — public `Terminal` facade (feed/accessors).
- `src/engine.rs` — sink state: screen, events, replies, policy.
- `src/screen/` — grid, cells, cursor, modes, editing, printing, margins,
  scrollback, damage, charsets.
- `src/protocol/` — C0/ESC/CSI/SGR/OSC/DCS queries, DECRQCRA checksums, policy
  events.
- `src/{config,events,replies}.rs` — configuration and bounded queues.
- `tests/` — integration tests for text, editing, modes/alt, SGR/OSC/replies,
  DCS queries (XTGETTCAP/DECRQSS), DECRQCRA checksums, margins, reflow/wrap,
  golden snapshots, properties, chunking/fuzz.

Dependencies resolve from `https://github.com/corvnox/libs` (`corvnox-types`,
`corvnox-text`, `corvnox-vt`) and are pinned in `Cargo.lock`; there are no
third-party dependencies.

## Build and test

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Documentation

Bilingual docs: [`docs/README.md`](docs/README.md),
[English index](docs/en/00-index.md), [Índice en español](docs/es/00-index.md).

## License

Code: GPL-3.0-or-later (`LICENSE`, `NOTICE`). Docs: CC-BY-SA-4.0 unless stated
otherwise; code snippets inherit GPL-3.0-or-later.
