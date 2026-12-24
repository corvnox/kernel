# corvnox-kernel — uso

[English](../en/03-usage.md) | Español

El paquete es `corvnox-kernel`. Sus dependencias se resuelven desde
`https://github.com/corvnox/libs`; agregá `corvnox-types` si nombrás `CellPos` o
tipos de atributos/colores directamente.

```toml
[dependencies]
corvnox-kernel = { git = "https://github.com/corvnox/kernel" }
corvnox-types = { git = "https://github.com/corvnox/libs", package = "corvnox-types" }
```

## Inspección básica de pantalla y estado

```rust
use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_types::CellPos;

fn main() {
    let mut terminal = Terminal::new(TerminalConfig::new(10, 3)); // limita dims
    terminal.feed_str("hi\r\n");
    terminal.feed(b"\x1b[31mred\x1b[0m"); // SGR rojo, luego reset

    let screen = terminal.screen();
    assert_eq!((screen.size().rows, screen.size().cols), (3, 10));
    assert_eq!(screen.row_text(0).trim_end(), "hi");
    assert_eq!(screen.text_at(CellPos::new(1, 0)), Some("r"));
    assert!(screen.cell(CellPos::new(1, 0)).is_some());
    assert_eq!(screen.cursor(), CellPos::new(1, 3));
    assert!(terminal.modes().auto_wrap());

    terminal.resize(20, 5); // mismos límites; marca damage full
    assert_eq!(terminal.screen().size().cols, 20);
    let _ = terminal.take_events();  // drena cola (capacidad 256)
    let _ = terminal.take_replies(); // drena cola (capacidad 64)
}
```

## Eventos, respuestas, DECRQM/DSR y atributos SGR

```rust
use corvnox_kernel::{CoreEvent, ShellMarkKind, Terminal, TerminalConfig};
use corvnox_types::{AttrFlags, CellPos, ColorSpec, Rgb8};

fn main() {
    let mut terminal = Terminal::new(TerminalConfig::new(20, 4));
    terminal.feed(b"\x1b]2;build\x07\x1b]8;;https://example.test\x07");
    terminal.feed(b"\x1b]52;c;?\x07\x1b]9;4;1;42\x07\x1b]133;D;7\x07");
    terminal.feed(b"\x1b[?7$p\x1b[6n");       // DECRQM autowrap on, cursor DSR
    terminal.feed(b"\x1b[1;38:2:10:20:30mX"); // SGR negrita + RGB, imprime X

    let events = terminal.take_events();
    assert!(events.contains(&CoreEvent::TitleChanged("build".into())));
    assert!(events.contains(&CoreEvent::Hyperlink {
        uri: "https://example.test".into()
    }));
    assert!(events.contains(&CoreEvent::ClipboardRead { selection: b'c' }));
    assert!(events.contains(&CoreEvent::Progress { state: 1, percent: Some(42) }));
    assert!(events.iter().any(|e| matches!(e, CoreEvent::ShellMark {
        kind: ShellMarkKind::CommandEnd,
        exit_code: Some(7)
    })));

    let replies = terminal.take_replies();
    assert_eq!(replies[0], b"\x1b[?7;1$y");
    assert_eq!(replies[1], b"\x1b[1;1R");

    let attrs = terminal.screen().cell(CellPos::new(0, 0)).expect("cell").attrs();
    assert!(attrs.flags.contains(AttrFlags::BOLD));
    assert_eq!(attrs.fg, ColorSpec::Rgb(Rgb8::new(10, 20, 30)));
}
```

## Notas de comportamiento

- `feed` inicia un presupuesto nuevo de respuestas (`Policy::max_replies_per_feed`,
  default 32); `feed_str` alimenta bytes UTF-8. `take_events`/`take_replies`
  drenan sus colas (topes 256/64; al desbordar se descartan las más viejas). Las
  respuestas son bytes para la entrada PTY; los eventos son pedidos de política
  que el host decide y audita.
- `screen().row_text(row)` conserva los blancos finales como espacios; usá
  `trim_end()` para aserciones. `text_at` devuelve `None` para blancos y
  continuaciones.
- Los márgenes horizontales (`CSI ?69 h`, luego `CSI Pl;Pr s`) llevan el cursor
  al inicio, mueven/editan solo entre márgenes y envuelven la impresión allí;
  `?69 l`, DECSTR, RIS y resize los reinician. Con `?69` off, `CSI s` guarda.
- El kernel no tiene efectos secundarios de portapapeles, enlaces,
  notificaciones, archivos ni media. La config no se parsea aquí; quien llama
  construye `TerminalConfig` y `Policy`.
