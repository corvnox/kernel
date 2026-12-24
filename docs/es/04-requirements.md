# corvnox-kernel — requisitos

[English](../en/04-requirements.md) | Español

## Alcance

M0 es el único crate raíz `corvnox-kernel`. El kernel completo de los meta
documentos (niveles completos de protocolo, contratos de renderer/sesión) y el
repo separado `corvnox-input` todavía no se implementan.

## Requisitos funcionales

Actuales (implementados y probados):

- FR-C1 Crate puro `no_std + alloc` sin `unsafe`; sin dependencias de SO, E/S, GPU,
  ventana, reloj, async ni plugins; solo crates git de `corvnox/libs`:
  `corvnox-types`, `corvnox-text`, `corvnox-vt`.
- FR-C2 Alimentar chunks arbitrarios; decodificación UTF-8 y pantalla/eventos/
  respuestas finales son independientes de los límites de chunk.
- FR-C3 Modelo de pantalla: clústeres internados, pares ancho/continuación,
  pending wrap, autowrap off, insertar, márgenes (verticales/horizontales),
  origen, tabs, DEC Special Graphics, pantalla alt, scrollback primario acotado, cursor
  guardado, daño por fila, flags de soft-wrap, reflow/repack al redimensionar con márgenes completos, sin huérfanos.
- FR-C4 Protocolo de [la especificación](01-specification.md): C0/ESC/CSI/SGR/OSC,
  paleta/colores dinámicos OSC 4/10/11/12/104/110/111/112, DECRQM, DECLRMM/
  DECSLRM, DA1/DA2, DSR/CPR, XTVERSION, XTGETTCAP/DECRQSS, DECSCUSR, XTSAVE/
  XTRESTORE, RIS/DECSTR y checksums DECRQCRA con política.
- FR-C5 Eventos de política para BEL, título (OSC 0/1/2), cwd, portapapeles,
  notificación, progreso, marcas de shell e hipervínculos; nunca efectos
  secundarios.
- FR-C6 Colas y respuestas acotadas, presupuesto por feed; `TerminalConfig`
  configurable con límites de dimensiones al construir y en resize.

Objetivo (aún no implementado):

- FR-T1 Futura división en workspace para crates adicionales del kernel si hace
  falta; la codificación de entrada ya vive en `corvnox-input`.
- FR-T2 P0 completo (semántica restante, XTCHECKSUM `CSI Ps#y`), P1 (Kitty
  keyboard, modifyOtherKeys, IME, política OSC 5522/1337, Sixel/Kitty graphics
  descriptors, marcas/bloques de comando) y P2 (OSC 66, DnD, gateway tmux, agentes).
- FR-T3 Almacenamiento/vistas de política: selección, marcas, bloques de comando,
  `FrameInput`/snapshot del renderer, equivalencia de daño, cuotas de imágenes.
- FR-T4 El kernel nunca decodifica media ni ejecuta política; los payloads van a
  los crates dueños con cuotas explícitas.

## Requisitos no funcionales

- Determinismo: sin reloj, aleatoriedad, entorno, filesystem, red ni estado
  global; las pruebas son reproducibles a partir de bytes y config.
- Seguridad: sin pánicos ante entrada no confiable; aritmética chequeada, `get`,
  `try_from`; colecciones acotadas; `unsafe` prohibido; sin deps de terceros.
- Entorno: toolchain `1.100.0`, edición 2024, MSRV `1.100`, `no_std + alloc`; CI
  ejecuta fmt, clippy `-D warnings`, `cargo test`.
- Documentación: docs bilingües EN/ES bajo `docs/`; API pública documentada; RFMT.

## Límites de recursos

| Límite | Valor | Origen |
|---|---|---|
| Dimensiones de grilla | cols 1..=4096, rows 1..=2048 (mín. 1) | `config.rs`, `terminal.rs` |
| Límites del parser | params 32, subparams 8, valor 65535, intermedios 4 | `corvnox-vt` `ParserLimits` |
| Payloads del parser | OSC 65,536 B; DCS 4 MiB; APC 65,536 B | `ParserLimits` |
| Captura consultas DCS | 4096 B por consulta; solo cabeceras exactas; respuestas comparten cola/presupuesto | `protocol/dcs/state.rs`, `engine.rs` |
| Clúster | 64 bytes UTF-8; máx. 65,536 internados/pantalla; fallback `U+FFFD` | `corvnox-text`, `screen/state.rs` |
| Scrollback | por defecto 10,000 líneas, configurable; FIFO descarta el más viejo | `config.rs`, `screen/scrollback.rs` |
| Eventos / respuestas / por feed | 256 / 64 / 32 (`Policy.max_replies_per_feed`) | `engine.rs`, `events.rs`, `replies.rs`, `config.rs` |
| XTSAVE / DECRQM | 64 modos guardados / hasta 8 modos por consulta | `screen/modes/set.rs`, `protocol/csi/modes.rs` |
| Topes OSC | título 512, cwd 4096, URI 1024, notificación 512 caracteres, clipboard 8192 B | `protocol/osc.rs` |

## Requisitos de seguridad y defaults

OSC 52 es solo evento (selección `c p q s 0..7`, lectura `?` o escritura hasta
8192 B, sin portapapeles). OSC 8 emite solo URIs saneadas `http`/`https`/`mailto`
hasta 1024 caracteres, sin auto-apertura y con etiquetas ignoradas. Las cadenas de
eventos se sanean/acotan. DECRQCRA está off por defecto (off omite todo trabajo);
al activarse acota a la grilla activa, nunca muestrea scrollback/grillas
inactivas, envuelve sumas u16 y comparte cola/presupuesto de respuestas (sin
recorrido si se agota). XTCHECKSUM (`CSI Ps#y`) no está implementado;
XTGETTCAP/DECRQSS usan tope de captura 4096 B y respuestas acotadas, DCS/APC
no-query se parsean con topes sin acción, y números OSC no soportados se ignoran.
La pantalla alt aísla el scrollback, `ED 3` y scrolls alt no tocan la historia
primaria, y colas/presupuestos están acotados. Ver [seguridad y pruebas](05-security-testing.md).

## Estrategia de pruebas y cobertura

- `cargo test --workspace`: 90 pruebas de integración en 16 archivos (0 unitarias) que cubren
  texto/edición/anchos, márgenes/scroll rectangular, modos/alt/resets/tabs, SGR/OSC/DCS/
  DECRQCRA/seguridad, límites, reflow/soft-wrap, scrollback/cursor, chunks y fuzz smoke.
- Cobertura de integración escrita a mano; aún no hay `proptest`, `cargo-fuzz`, snapshots dorados, diferenciales/conformance, matriz PTY/apps ni benchmarks.

## Próximos hitos

1. Completar semántica P0 y matriz de reset/consultas; agregar pruebas doradas de
   splits, pruebas de tabla de reset/propiedades (daño, anchos, reset) y fuzz.
2. Dividir el workspace objetivo y agregar `corvnox-input` (teclado/mouse/pegado/
   foco/IME) con pruebas de matriz de teclas y pila acotada.
3. Agregar almacenamiento de marcas/selección, contrato de vista/lectura del
   renderer y pruebas de equivalencia de daño; gráficos fuera del kernel.
4. Agregar listeners de política P1/P2 y suites de fixtures hostiles/fuzz;
   integrar deny/auditoría, semver y chequeos de docs al CI.
