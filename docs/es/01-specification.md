# corvnox-kernel — especificación

[English](../en/01-specification.md) | Español

## Arquitectura y mapa de módulos RFMT

`src/lib.rs` cablea módulos y reexporta solo la API pública. `src/terminal.rs` es la fachada `Terminal`; `src/engine.rs` es el estado sink de `Perform` (pantalla, eventos, respuestas, política). `src/config.rs` contiene `TerminalConfig`/`Policy` y los topes de grilla; `src/events.rs` contiene `CoreEvent`/`ShellMarkKind` y la cola acotada de eventos; `src/replies.rs` contiene la cola acotada de respuestas.

`src/screen/`: `state.rs` (`Screen`), `cell.rs`, `cursor.rs`, `charset.rs`, `damage.rs`, `print.rs`, `motion.rs`, `erase.rs`, `shift.rs`, `lifecycle.rs`, `scrollback.rs`, `grid/{model,resize,scroll,tabs}.rs`, `modes/{model,getters,set,query}.rs`. `src/style/{mod,palette}.rs` contiene la paleta de 256 colores y los colores dinámicos.

`src/protocol/`: `dispatcher.rs` implementa `Perform`; `control.rs` (C0), `esc.rs` (ESC), `csi/{dispatch,cursor,edit,modes,queries,param}.rs`, `sgr.rs` (SGR), `osc/{mod,dispatch,handlers,color}.rs` (OSC y paleta). Los callbacks DCS/APC no están implementados: el parser los drena y acota, y el kernel no realiza ninguna acción.

## Contrato de API pública

- `TerminalConfig { cols, rows, scrollback_lines, parser_limits, policy }`; `TerminalConfig::new(cols, rows)`; `Default` = 80x24; `scrollback_lines` usa `DEFAULT_SCROLLBACK_LINES` (10_000). `Policy { decrqcra, max_replies_per_feed }`; defaults `false`, `32`.
- `Terminal::new(config)` limita `cols` a `1..=4096` y `rows` a `1..=2048`; `resize(cols, rows)` usa los mismos límites. `feed(&mut self, bytes: &[u8])` reinicia el presupuesto de respuestas por feed; `feed_str(&mut self, text: &str)`; `screen() -> &Screen`; `modes() -> &Modes`; `take_events() -> Vec<CoreEvent>`; `take_replies() -> Vec<Vec<u8>>`.
- `Screen`: `size() -> CellSize` (filas, columnas), `cursor() -> CellPos` (base cero), `row_text(row) -> String` (blancos como espacios, continuaciones omitidas), `text_at(CellPos) -> Option<&str>` (solo clúster de celda inicial/angosta), `cell(CellPos) -> Option<&Cell>`, `alt_active()`, `scrollback_len()`, `damage() -> &Damage`.
- `Cell`: `width()`, `attrs()`, `is_blank()`. `CellWidth`: `Narrow`, `Wide`, `Continuation`. `Damage`: `mark_full()`, `clear()`, `is_full()`, `is_row_dirty(row)`.
- Getters de `Modes`: `application_cursor_keys`, `application_keypad`, `origin_mode`, `auto_wrap`, `insert_mode`, `newline_mode`, `cursor_visible`, `cursor_blink`, `cursor_style`, `focus_events`, `bracketed_paste`, `sync_output`, `grapheme_clustering`, `mouse_mode`, `mouse_sgr`, `mouse_utf8`, `mouse_urxvt`, `mouse_pixel`, `left_right_margin`. `MouseMode`: `Off`, `X10`, `Normal`, `ButtonEvent`, `AnyEvent`. Defaults: autowrap y cursor visibles activos; el resto off.
- La paleta/colores dinámicos viven en `src/style/palette.rs` (interno) y se leen con `Screen::palette_color`, `default_fg`, `default_bg`, `cursor_color`; las celdas guardan `ColorSpec` sin resolver.
- `CoreEvent`: `Bell`, `TitleChanged(String)`, `CwdChanged(String)`, `ClipboardRead { selection }`, `ClipboardWrite { selection, payload }`, `Notification(String)`, `Progress { state, percent }`, `ShellMark { kind, exit_code }`, `Hyperlink { uri }`. `ShellMarkKind`: `PromptStart`, `PromptEnd`, `CommandStart`, `CommandEnd`.

## Invariantes del modelo de pantalla

- Las celdas guardan id de clúster internado, clase de ancho y `Attrs`; los colores quedan como `ColorSpec` sin resolver. Las celdas en blanco no tienen clúster y son `Narrow`.
- El emparejamiento de clústeres es conservador (`corvnox-text`): escalares de ancho cero extienden el clúster anterior (VS16 sube ancho 1 a 2); un escalar tras ZWJ lo extiende; dos indicadores regionales forman un clúster de ancho 2; si no, comienza uno nuevo. Un clúster se acota a 64 bytes UTF-8; una pantalla admite como máximo 65,536 clústeres y luego usa el fallback `U+FFFD` de ancho 1. `?2027` se registra como flag, pero la unión de grafemas a nivel de pantalla se aplica siempre.
- El ancho se limita a 1 o 2 (escalares de ancho cero sueltos ocupan una celda). Las celdas anchas son un líder `Wide` más una `Continuation`; borrar, insertar/eliminar, redimensionar y solapar reparan para no dejar celdas anchas/continuaciones huérfanas.
- Imprimir en la última columna activa `pending_wrap` (el cursor queda ahí); el siguiente imprimible envuelve; el movimiento de cursor limpia el flag. Con autowrap desactivado se descarta una celda ancha que no cabe. Insertar desplaza a la derecha antes de imprimir.
- Los márgenes de scroll definen superior/inferior; márgenes inválidos se reinician a pantalla completa. El modo origen (`?6`) desplaza `CUP` y `DSR 6` por el margen superior; los movimientos verticales quedan dentro de la región. `?69` (márgenes izquierdo/derecho) solo se registra como flag.
- La pantalla alternativa (`47`/`1047`, sin guardar cursor; `1049`, guarda/restaura cursor) intercambia una grilla nueva y conserva la primaria. El scrollback registra solo scrolls ascendentes de región completa en primaria, es FIFO acotado y nunca se escribe ni borra mientras la alternativa está activa. `ED 3` limpia scrollback solo en primaria.
- El daño es por fila más un flag `full`; construcción, resets, cambios de pantalla alternativa, resize y scrolls marcan full o filas sucias.
- Guardar cursor (`DECSC`/`CSI s`) almacena posición, atributos, origen y autowrap; restaurar los aplica si existen. Los charsets soportan G0/G1 ASCII y DEC Special Graphics con SO/SI; por defecto ASCII.

## Comportamiento P0 implementado

- Entrada: UTF-8 y streaming independiente de chunks mediante `corvnox-vt` con límites del parser. C0: BEL (evento), BS, HT, LF/VT/FF, CR, SO/SI; el resto se ignora.
- ESC: `7`/`8` guardar/restaurar, `D` índice, `E` CR+índice, `H` fijar tab, `M` índice reverso, `c` RIS, `=`/`>` flag de keypad, `Z` DA1, `(`/`)` designadores de charset, `#8` relleno de alineación.
- CSI: cursor `A B C D E F G \` d H f`; borrado `J K X`; insertar/eliminar caracteres `@ P`; líneas `L M S T`; márgenes `r`; guardar/restaurar `s u`; tabs `g I Z`; modos ANSI `4`/`20`; modos privados `1 6 7 12 25 69 9 1000 1002 1003 1004 1005 1006 1015 1016 2004 2026 2027`; modos alt `47 1047 1048 1049`; XTSAVE/XTRESTORE `CSI ? mode s/r`; DECRQM `CSI ? mode $p` (hasta 8 modos por secuencia; 1 activo, 2 inactivo, 0 desconocido); DECSCUSR `CSI Ps SP q` (0..=6, si no 0); DECSTR `CSI ! p`.
- SGR: 0 reset; flags 1/2/3/5/6/7/8/9; 21 subrayado doble; 22 limpia BOLD y DIM; 23/24/25/27/28/29 resets; 30-37/39, 40-47/49, 90-97, 100-107; 38/48/58 con colon o punto y coma, indexado/256 y RGB de 24 bits; estilos de subrayado `4:x` 0..=5; 53/55 overline; 59 reset de color de subrayado. Los blancos de borrado/inserción usan BCE (fondo actual, resto de atributos default).
- Consultas/respuestas: DA1 `ESC[?1;2c` (`CSI c` sin parámetro o con 0 y `ESC Z`); DA2 `CSI > c` -> `ESC[>0;100;0c`; XTVERSION `CSI > 0 q` -> `DCS>|corvnox-kernel(0.1.0)ST`; `DSR 5` -> `ESC[0n`; `DSR 6` -> CPR ajustado por modo origen. DECRQCRA (`CSI ... $y`) está condicionado por `Policy::decrqcra` (off por defecto) y no emite nada en este hito aunque se active.
- OSC eventos/paleta: 0/2 título; 7 cwd; 8 URI de hipervínculo; 9 notificación y progreso `9;4;state[;percent]` (state 0..=4, percent 0..=100 si es válido); 52 lectura (`?`) o escritura de portapapeles; 133 marcas A/B/C/D con `D;code` opcional; 777 `notify;title;body`. Paleta/colores dinámicos: 4 set/query de índice, 10/11/12 set/query de fg/bg/cursor default, 104 reset de índices (todos o listados; máx 16 entradas por OSC), 105 reservado/no-op, 110/111/112 reset fg/bg/cursor; queries responden `OSC <n>[;idx];rgb:RRRR/GGGG/BBBB ST`. Otros números se ignoran. Las cadenas se sanean (control, DEL y rangos listados de bidi/ancho cero/separadores) y se acotan: título/notificación 512 chars, cwd 4096, URI 1024; payload de portapapeles 8192 bytes con selección `c p q s 0..7`; OSC 8 permite solo `http`, `https`, `mailto`.

## No objetivos y aún no implementado

Sin decodificación de imagen/media (Sixel, Kitty graphics, iTerm2 `OSC 1337`, `OSC 5522`), sin Kitty keyboard ni encoder de entrada, sin selección/marcas/bloques de comando, sin renderer/píxeles, sin reflow, sin retención/timeout de sync (`?2026` es solo flag), sin comportamiento de `?2027` más allá del flag, sin márgenes izquierdo/derecho, sin handoff DCS/APC, sin P1/P2 completo, sin parseo de config ni ejecución de política. El layout objetivo vive en el meta repositorio; este crate es un primer hito.

## Semántica de eventos de política y matriz de reset

El kernel nunca lee/escribe el portapapeles, abre enlaces, muestra notificaciones, escribe archivos ni decodifica media. Los eventos se encolan (capacidad 256, se descarta el más viejo) hasta `take_events()`; las respuestas se encolan (capacidad 64, se descarta la más vieja) hasta `take_replies()`, con un máximo de `max_replies_per_feed` (default 32) aceptadas por `feed`. Los hosts confirman/deniegan y auditan.

| Estado | RIS (`ESC c`) | DECSTR (`CSI ! p`) |
|---|---|---|
| Celdas/grilla del cursor | grilla nueva en blanco | preservada |
| Pantalla alt / principal guardada | sale/limpia | preservada |
| Atributos, cursor guardado | reset/ninguno | reset/ninguno |
| Charsets, márgenes, tabs | reset | reset |
| Modos incl. mouse/paste/sync/2027/guardados | default | `Modes::soft_reset` |
| Tabla de clústeres / fallback | reconstruida (`U+FFFD`) | preservada |
| Scrollback | limpiado (conserva tope) | preservado |
| Damage | full | full |
