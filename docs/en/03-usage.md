# corvnox-kernel — usage

English | [Español](../es/03-usage.md)

The package is `corvnox-kernel`. Its dependencies resolve from
`https://github.com/corvnox/libs`; add `corvnox-types` if you name `CellPos` or
attribute/color types directly.

```toml
[dependencies]
corvnox-kernel = { git = "https://github.com/corvnox/kernel" }
corvnox-types = { git = "https://github.com/corvnox/libs", package = "corvnox-types" }
```

## Basic screen and state inspection

```rust
use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_types::CellPos;

fn main() {
    let mut terminal = Terminal::new(TerminalConfig::new(10, 3)); // clamps dims
    terminal.feed_str("hi\r\n");
    terminal.feed(b"\x1b[31mred\x1b[0m"); // SGR red, then reset

    let screen = terminal.screen();
    assert_eq!((screen.size().rows, screen.size().cols), (3, 10));
    assert_eq!(screen.row_text(0).trim_end(), "hi");
    assert_eq!(screen.text_at(CellPos::new(1, 0)), Some("r"));
    assert!(screen.cell(CellPos::new(1, 0)).is_some());
    assert_eq!(screen.cursor(), CellPos::new(1, 3));
    assert!(terminal.modes().auto_wrap());

    terminal.resize(20, 5); // same clamps; marks damage full
    assert_eq!(terminal.screen().size().cols, 20);
    let _ = terminal.take_events();  // drains queue (cap 256)
    let _ = terminal.take_replies(); // drains queue (cap 64)
}
```

## Events, replies, DECRQM/DSR and SGR attributes

```rust
use corvnox_kernel::{CoreEvent, ShellMarkKind, Terminal, TerminalConfig};
use corvnox_types::{AttrFlags, CellPos, ColorSpec, Rgb8};

fn main() {
    let mut terminal = Terminal::new(TerminalConfig::new(20, 4));
    terminal.feed(b"\x1b]2;build\x07\x1b]8;;https://example.test\x07");
    terminal.feed(b"\x1b]52;c;?\x07\x1b]9;4;1;42\x07\x1b]133;D;7\x07");
    terminal.feed(b"\x1b[?7$p\x1b[6n");       // DECRQM auto-wrap on, DSR cursor
    terminal.feed(b"\x1b[1;38:2:10:20:30mX"); // SGR bold + RGB, print X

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

## Behavioral notes

- `feed` starts a new reply budget (`Policy::max_replies_per_feed`, default 32);
  `feed_str` feeds UTF-8 bytes. `take_events`/`take_replies` drain their queues
  (caps 256/64; oldest dropped on overflow). Replies are bytes for PTY input;
  events are policy requests the host decides and audits.
- `screen().row_text(row)` keeps trailing blanks as spaces; use `trim_end()` for
  display assertions. `text_at` returns `None` for blanks and continuations.
- Horizontal margins (`CSI ?69 h`, then `CSI Pl;Pr s`) home the cursor, scroll/
  edit only between the margins, and wrap printing there; `?69 l`, DECSTR, RIS,
  and resize reset them. With `?69` off, `CSI s` saves the cursor.
- The kernel has no clipboard, link, notification, file, or media side effects.
  Config is not parsed here; callers construct `TerminalConfig` and `Policy`.
