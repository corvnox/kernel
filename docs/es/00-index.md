# corvnox-kernel — índice

[English](../en/00-index.md) | Español · [Raíz de docs](../README.md)

## Propósito

`corvnox-kernel` es el núcleo de terminal mínimo y confiable: un núcleo puro de
terminal, no un kernel de sistema operativo. Parsea flujos de bytes mediante
`corvnox-vt`, mantiene el modelo de pantalla y emite eventos de política y
respuestas. Es `no_std + alloc`, prohíbe `unsafe` (`#![forbid(unsafe_code)]`) y
no depende de SO, E/S, GPU, ventanas, reloj, runtime async ni plugins.

Toda salida de terminal es entrada no confiable. Los efectos secundarios como
acceder al portapapeles, abrir enlaces o mostrar notificaciones nunca se ejecutan
aquí; el kernel solo emite eventos para que un host o sesión decida y audite.

## Hito actual

Este repositorio es el primer hito, no el layout objetivo completo descrito en
los documentos de arquitectura.

- Un único crate raíz `corvnox-kernel` (v0.1.0, edición 2024, MSRV 1.100.0), con
  `src/` en la raíz del repositorio.
- Las dependencias se resuelven desde `https://github.com/corvnox/libs`
  (`corvnox-types`, `corvnox-text`, `corvnox-vt`).
- Veintisiete archivos de pruebas de integración con 114 pruebas; sin pruebas
  unitarias en `src/`.
- Implementa un subconjunto P0: modelo de pantalla, márgenes horizontales, SGR,
  modos, resets, consultas (incl. XTGETTCAP/DECRQSS y checksums DECRQCRA con
  política), eventos OSC (incl. título OSC 1), respuestas/eventos acotados,
  defaults de seguridad, flags de soft-wrap y reflow de scrollback/grilla al redimensionar.
- Aún no: división en `crates/corvnox-kernel` + `crates/corvnox-input`,
  XTCHECKSUM (`CSI Ps#y`), decodificación de gráficos/media, renderer,
  selección/marcas, P1/P2.

## Mapa de documentación

1. [Especificación](01-specification.md) — arquitectura/mapa RFMT, API,
   invariantes de pantalla, protocolo implementado, no objetivos, matriz de reset.
2. [Compilación](02-build.md) — toolchain, fuentes de dependencias, comandos, CI,
   pruebas y flujo RFMT para agregar módulos/pruebas.
3. [Uso](03-usage.md) — ejemplos Rust y notas de comportamiento.
4. [Requisitos](04-requirements.md) — requisitos funcionales/no funcionales,
   límites, defaults de seguridad, pruebas, próximos hitos.
5. [Seguridad y pruebas](05-security-testing.md) — modelo de amenazas, defensas
   y pruebas, brechas, checklist de revisión, comandos de verificación.

## Dependencias y dirección

Dependencias directas (todas de `corvnox/libs`, puras y sin `unsafe`):

| Crate | Fuente | Uso |
|---|---|---|
| `corvnox-types` | `corvnox/libs` | `Attrs`, `AttrFlags`, `ColorSpec`, `Rgb8`, `UnderlineStyle`, `CellPos`, `CellSize` |
| `corvnox-text` | `corvnox/libs` | `Cluster`, `ClusterTable`, `char_width` |
| `corvnox-vt` | `corvnox/libs` | `Parser`, `ParserLimits`, `Params`, `Perform` |

Dirección: `corvnox-kernel` -> `corvnox-vt` -> `corvnox-text` -> `corvnox-types`
(el kernel también depende directamente de los crates inferiores). Ningún crate
de este repositorio consume hoy al kernel. Los consumidores objetivo
(`corvnox-render`, sesión/daemon, CLI, web core) son miembros del roadmap.

## Benchmarks

Base con `cargo bench` (optimizado, corrida local): `screen` 6,24 MiB/s,
`input` 15,32 MiB/s, `scroll` 122.998 líneas/s. Objetivos en `benches/`;
el objetivo `cargo-fuzz` de pantalla está en `fuzz/fuzz_screen.rs`.

## Licencia

- Código: `GPL-3.0-or-later` (`../LICENSE`, `../NOTICE`).
- Documentación: `CC-BY-SA-4.0` salvo que se indique otra cosa; los fragmentos de
  código heredan `GPL-3.0-or-later`.
