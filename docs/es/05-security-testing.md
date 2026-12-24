# corvnox-kernel — seguridad y pruebas

[English](../en/05-security-testing.md) | Español

## Modelo de amenazas (capa kernel)

Todos los bytes de salida de terminal son controlados por el atacante. Las
entradas confiables son `TerminalConfig`/`Policy`/`ParserLimits` del host y el
código host que consume eventos y respuestas. Amenazas de la capa kernel:

- Agotamiento de recursos: parámetros/cadenas gigantes, payloads OSC/DCS/APC,
  inundación de clústeres, ráfagas de colas/respuestas.
- Inyección de escapes en UI/logs: controles, DEL, bidi, ancho cero y separadores
  de línea en títulos, cwd, notificaciones, URIs o clipboard.
- Abuso de política: lectura/escritura silenciosa de portapapeles, apertura
  automática de enlaces, notificaciones, screen scraping (DECRQCRA), escritura de
  archivos/media o fuga de pantalla alt/historial.
- Pánicos/corrupción: UTF-8 inválido, secuencias malformadas/truncadas, celdas
  anchas huérfanas, aritmética sin chequear, índices fuera de rango.
- El kernel no es el broker de capacidades: emite pedidos como eventos; los hosts
  confirman/deniegan, aplican capacidades y auditan. Respuestas solo a la entrada
  PTY.

Fuera de alcance de este hito: renderer/píxeles/GPU, decodificadores de imagen/
media, codificación de entrada, IPC/plugins/agentes, parseo de config y
persistencia.

## Defensas implementadas y pruebas que las cubren

| Defensa | Implementación | Prueba(s) |
|---|---|---|
| Eventos/respuestas acotados | `EventQueue` 256, `ReplyQueue` 64, descarta el más viejo | `event_and_reply_queues_are_bounded` |
| Presupuesto por feed | `Engine::begin_feed`, `Policy.max_replies_per_feed` (32); DECRQM limita 8 por secuencia | `reply_bursts_are_capped_per_feed_and_per_sequence` |
| Topes del parser | `ParserLimits` (params 32, subparams 8, valor 65535, intermedios 4, OSC 64 KiB, DCS 4 MiB, APC 64 KiB); OSC sobredimensionado se descarta | `oversized_osc_payload_is_discarded` |
| OSC 52 solo evento | selección `c p q s 0..7`; lectura `?`/escritura como evento; tope 8192 B; sin acceso al portapapeles | `osc_clipboard_is_only_an_event`, `clipboard_payloads_are_bounded_and_selection_validated` |
| Allowlist OSC 8 | solo `http`/`https`/`mailto`, URI saneada/acotada, sin apertura automática, sin almacenar etiqueta | `hyperlink_scheme_allowlist` |
| Saneo de eventos | quita controles/DEL/bidi/ancho cero/separadores; título/notificación 512, cwd 4096, URI 1024 | `osc_events_and_sanitization`, `osc1_icon_title_is_sanitized`, `sanitizer_strips_zero_width_and_line_separators` |
| DECRQCRA off/acotado | `Policy::decrqcra` default false omite todo trabajo; activo: rectángulo de grilla activa acotado, offsets de origen/márgenes, sin scrollback/grilla inactiva, suma u16 con wrap, respuestas comparten cola/presupuesto y omiten recorrido al agotarse | `replies_and_decrqcra_policy`, `per_feed_budget_and_reply_queue_are_bounded`, `origin_mode_offsets_by_both_margins_and_clamps` |
| Consultas DCS acotadas / no-query no-op | solo cabeceras `+q`/`$q` exactas con tope de captura 4096 B; respuestas comparten cola/presupuesto 32 por feed; otros DCS/APC drenados/acotados y no-op | `dcs_query_capture_is_bounded`, `xtgettcap_burst_is_capped_per_feed`, `non_query_dcs_and_apc_remain_noops`, `osc_52_and_escape_sequences_no_side_effects` |
| Aislamiento pantalla alt | grilla alt separada; `ED 3` y scrolls alt no tocan scrollback primario | `alt_screen_erase_scrollback_does_not_touch_primary_history` |
| Invariantes de anchos | limpieza por solapamiento, reparación de fila en insert/delete/resize, costuras de márgenes; sin huérfanos | `insert_delete_and_resize_preserve_wide_invariants`, `join_at_last_column_does_not_create_orphan_wide`, `wide_chars_split_by_margin_seams_are_blanked` |
| UTF-8/entrada malformada | reemplazo lossy e ignorado seguro; sin pánico | `invalid_utf8_and_pending_sequence_before_escape` |

## Superficie de pruebas actual

- Chunking: cada flujo de `tests/chunking.rs` se alimenta completo y en todo
  tamaño `1..=len`; filas, eventos y respuestas deben coincidir;
  `tests/decrqcra_limits.rs` compara respuestas DECRQCRA completo vs chunks.
  `tests/fuzz_smoke.rs` alimenta 60 blobs pseudoaleatorios de 96 bytes y compara completo contra chunks de 3.
- Las pruebas de integración cubren texto/edición/anchos, reflow/soft-wrap,
  márgenes/scroll rectangular, modos/alt/resets, SGR/OSC/DCS/DECRQCRA/seguridad (90 pruebas, 0 unitarias).
- Invariantes escritos a mano: emparejamiento líder/continuación en
  `text_and_editing.rs`; aserciones de reset y tamaño de colas en el resto.
- Aún ausentes: propiedades `proptest` (reflow/daño/reset), objetivos `cargo-fuzz`,
  transcripciones doradas, suites diferenciales/conformance, matriz PTY/apps,
  Miri/cobertura/benchmarks. `deny.toml` existe pero CI no ejecuta `cargo deny`.

## Brechas conocidas y defensas pendientes

- Futuro renderer/vista: equivalencia de daño y no mutación de pantalla; píxeles/
  GPU son sensibles a contenido no confiable.
- Gráficos/media: aún sin decodificación Sixel/Kitty/iTerm2/OSC 5522, cuotas,
  política de directorio temporal ni fixtures hostiles; al agregarlos, rechazar
  antes de asignar.
- Codificador de entrada: aún sin pila/límites de Kitty keyboard,
  modifyOtherKeys, protección de pegado CR/LF/ESC, ni reset-safe de mouse/pegado/
  foco.
- Comportamiento de política: retención/timeout de sync `?2026`, semántica de
  modo `?2027`, XTCHECKSUM (`CSI Ps#y`), scroll horizontal (DECIC/DECDC/DECBI/
  DECFI), selección/marcas y lectura de scrollback no están implementados.
- Notas del código actual: DECRQCRA (off por defecto, respuestas acotadas) implementa
  checksums xterm por defecto; clústeres traducidos (p. ej. DEC line drawing) cuentan 0x1B; XTCHECKSUM ausente; DECRQM 0/1/2.

## Checklist para cambios futuros

- Handlers en módulos `protocol/` cableados desde el dispatcher; nunca agregar
  estado del parser aquí; ignorar entrada desconocida/malformada.
- Validar y acotar antes de asignar; aritmética chequeada, sin `unwrap`/pánico en
  entrada no confiable; mantener `#![forbid(unsafe_code)]` y `no_std + alloc`.
- Sanear y acotar cada cadena emitida en eventos; quitar C0/C1/DEL/bidi/ancho
  cero/separadores; mantener eventos de política libres de efectos secundarios.
- Preservar topes de colas, presupuesto por feed, DECRQCRA off por defecto y
  respuestas de checksum acotadas, captura DCS 4096 B/no-op no-query, allowlist
  OSC 8, OSC 52 solo evento, aislamiento de scrollback alt e invariantes.
- Agregar pruebas por cambio: splits completo/1 byte/aleatorio, entradas
  malformadas/enormes, celdas anchas/ancho cero, matriz de reset, topes de
  eventos/respuestas; sumar fuzz/propiedades al crecer la superficie. Actualizar
  docs EN y ES; mantener cabeceras SPDX.

## Comandos de verificación

Ejecutar en la raíz de `kernel/`:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
# opcional si cargo-deny está instalado:
cargo deny check
```
