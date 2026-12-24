# corvnox-kernel — compilación

[English](../en/02-build.md) | Español

## Toolchain y configuración del crate

- `rust-toolchain.toml` fija `channel = "1.100.0"`.
- `Cargo.toml`: paquete `corvnox-kernel`, versión `0.1.0`, edición `2024`,
  `rust-version = "1.100"`, licencia `GPL-3.0-or-later`.
- `#![no_std]`, `#![forbid(unsafe_code)]`, `extern crate alloc`.
- Lints: `unsafe_code = "forbid"`, `clippy::all` en warn (CI agrega `-D warnings`).
- `Cargo.lock` está versionado y fija las dependencias git; sin dependencias de terceros.
- `deny.toml` permite `GPL-3.0-or-later`, deniega versiones múltiples y crates
  yanked; es configuración de política, no la ejecuta el CI.

## Dependencias (git)

| Dependencia | Fuente | Rol |
|---|---|---|
| `corvnox-vt` | `corvnox/libs` | parser streaming, `ParserLimits`, `Params`, `Perform` |
| `corvnox-text` | `corvnox/libs` | `Cluster`/`ClusterTable`, `char_width` |
| `corvnox-types` | `corvnox/libs` | `Attrs`, colores, `CellPos`, `CellSize` |

Dirección: `corvnox-kernel` -> `corvnox-vt` -> `corvnox-text` -> `corvnox-types`,
con aristas directas del kernel a `corvnox-text` y `corvnox-types`. Se resuelven
desde el repositorio separado `corvnox/libs`; este repositorio es un único paquete
raíz, no un workspace de Cargo con miembros.

## Comandos

Desde `kernel/`:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

`--all`/`--workspace` coinciden con los comandos estándar de Corvnox y operan
sobre el único paquete. Para una comprobación local rápida quitá `-- --check` de
`cargo fmt`, o corré `cargo test --workspace <nombre_prueba>`.

## CI

`.github/workflows/ci.yml` se ejecuta en pushes a `main` y pull requests:
`ubuntu-latest`, `actions/checkout` y `dtolnay/rust-toolchain` fijados por SHA,
toolchain `1.100.0` con `rustfmt` y `clippy`, y luego los tres comandos de arriba.
Permiso `contents` de solo lectura. Aún no hay jobs de fuzz, deny, semver ni
benchmarks.

## Layout de pruebas

Todas las pruebas actuales son de integración en `tests/` (0 unitarias en `src/`):

- `tests/text_and_editing.rs` — impresión, controles, wrap, clústeres/charsets,
  borrado/inserción/eliminación/BCE, márgenes/scrollback, anchos/resize.
- `tests/modes_and_alt.rs` — modos privados/ANSI, DECRQM, origen, pantalla alt,
  DECSC/DECRC, XTSAVE/XTRESTORE, RIS/DECSTR, tabs, DECSCUSR.
- `tests/sgr_and_osc.rs` — formas SGR, eventos OSC/saneo, respuestas, política
  DECRQCRA, no-op DCS/APC/iTerm2, allowlist de hipervínculos, límites clipboard.
- `tests/security_limits.rs` — colas acotadas, tope del parser, clipboard solo
  evento, topes de ráfagas de respuestas.
- `tests/chunking.rs` — equivalencia completo vs cada byte, UTF-8 inválido.
- `tests/fuzz_smoke.rs` — bytes pseudoaleatorios deterministas, chequeo de pánico
  y división en chunks.

## Cabeceras de licencia

Cada archivo fuente comienza con `// SPDX-License-Identifier: GPL-3.0-or-later`.
`LICENSE` (GPLv3) y `NOTICE` en la raíz cubren el código; la documentación es
`CC-BY-SA-4.0` salvo indicación, y sus fragmentos de código heredan
GPL-3.0-or-later.

## Agregar un módulo o prueba (RFMT)

Ver [`docs/es/40-standards/05-code-structure.md`](../../../docs/es/40-standards/05-code-structure.md).

- Ubicar el comportamiento en un archivo o carpeta de responsabilidad
  (`protocol/`, `screen/`); `mod.rs`/`lib.rs` solo cablean módulos y reexportan
  explícitamente (sin `pub use *`).
- Mantener archivos cohesivos (objetivo de revisión ~100-200 líneas); dividir en
  `<responsabilidad>/<subresponsabilidad>/...`; nunca agregar `utils.rs`,
  `helpers.rs`, `common.rs` ni `misc.rs`.
- Los handlers de protocolo van en módulos con nombre llamados desde
  `protocol/dispatcher.rs` o `protocol/csi/dispatch.rs`; no agrandar el estado del
  parser. Las dependencias apuntan solo a conceptos inferiores/pares; mantener
  `pub` mínimo y documentar los ítems públicos.
- Agregar pruebas de comportamiento en `tests/` con nombres descriptivos; pruebas
  unitarias privadas pueden quedar tras `#[cfg(test)] mod tests`. Cubrir splits de
  chunks (completo, un byte, aleatorio), colas/respuestas acotadas, entrada
  malformada e invariantes de celdas anchas. Actualizar `docs/en` y `docs/es`.
