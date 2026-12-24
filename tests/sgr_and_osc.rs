// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::{CoreEvent, ShellMarkKind, Terminal, TerminalConfig};
use corvnox_types::{AttrFlags, ColorSpec, Rgb8, UnderlineStyle};

fn term(cols: usize, rows: usize) -> Terminal {
    Terminal::new(TerminalConfig::new(cols, rows))
}

#[test]
fn sgr_colors_attributes_and_colon_forms() {
    let mut terminal = term(8, 2);
    terminal.feed(b"\x1b[1;2;3;4:3;31;44mX");
    let attrs = terminal
        .screen()
        .cell(corvnox_types::CellPos::new(0, 0))
        .expect("cell")
        .attrs();
    assert!(attrs.flags.contains(AttrFlags::BOLD));
    assert!(attrs.flags.contains(AttrFlags::DIM));
    assert!(attrs.flags.contains(AttrFlags::ITALIC));
    assert_eq!(attrs.underline, UnderlineStyle::Curly);
    assert_eq!(attrs.fg, ColorSpec::Indexed(1));
    assert_eq!(attrs.bg, ColorSpec::Indexed(4));

    terminal.feed(b"\x1b[0;38;5;200;48;2;1;2;3;58:2::4:5:6mY");
    let attrs = terminal
        .screen()
        .cell(corvnox_types::CellPos::new(0, 1))
        .expect("cell")
        .attrs();
    assert_eq!(attrs.fg, ColorSpec::Indexed(200));
    assert_eq!(attrs.bg, ColorSpec::Rgb(Rgb8::new(1, 2, 3)));
    assert_eq!(
        attrs.underline_color,
        Some(ColorSpec::Rgb(Rgb8::new(4, 5, 6)))
    );

    terminal.feed(b"\x1b[0;38:2:10:20:30;48:5:99mZ");
    let attrs = terminal
        .screen()
        .cell(corvnox_types::CellPos::new(0, 2))
        .expect("cell")
        .attrs();
    assert_eq!(attrs.fg, ColorSpec::Rgb(Rgb8::new(10, 20, 30)));
    assert_eq!(attrs.bg, ColorSpec::Indexed(99));

    terminal.feed(b"\x1b[0;1;2;22mX");
    let attrs = terminal
        .screen()
        .cell(corvnox_types::CellPos::new(0, 3))
        .expect("cell")
        .attrs();
    assert!(!attrs.flags.contains(AttrFlags::BOLD));
    assert!(!attrs.flags.contains(AttrFlags::DIM));

    terminal.feed(b"\x1b[0;91;102;9;53mW");
    let attrs = terminal
        .screen()
        .cell(corvnox_types::CellPos::new(0, 4))
        .expect("cell")
        .attrs();
    assert_eq!(attrs.fg, ColorSpec::Indexed(9));
    assert_eq!(attrs.bg, ColorSpec::Indexed(10));
    assert!(attrs.flags.contains(AttrFlags::STRIKETHROUGH));
    assert!(attrs.flags.contains(AttrFlags::OVERLINE));
}

#[test]
fn osc_events_and_sanitization() {
    let mut terminal = term(10, 2);
    terminal.feed(b"\x1b]2;hello\x07");
    terminal.feed(b"\x1b]7;file://host/tmp\x1b\\");
    terminal.feed(b"\x1b]8;id=1;https://example.test\x07");
    terminal.feed(b"\x1b]9;build done\x07");
    terminal.feed(b"\x1b]9;4;1;42\x07");
    terminal.feed(b"\x1b]52;c;?\x07");
    terminal.feed(b"\x1b]52;c;aGVsbG8=\x07");
    terminal.feed(b"\x1b]133;A\x07\x1b]133;D;7\x07");
    terminal.feed(b"\x1b]777;notify;Title;Body\x07");
    terminal.feed_str("\x1b]2;ok\u{202E}bad\x07");
    let events = terminal.take_events();
    assert!(events.contains(&CoreEvent::TitleChanged("hello".into())));
    assert!(events.contains(&CoreEvent::CwdChanged("file://host/tmp".into())));
    assert!(events.contains(&CoreEvent::Hyperlink {
        uri: "https://example.test".into()
    }));
    assert!(events.contains(&CoreEvent::Notification("build done".into())));
    assert!(events.contains(&CoreEvent::Progress {
        state: 1,
        percent: Some(42)
    }));
    assert!(events.contains(&CoreEvent::ClipboardRead { selection: b'c' }));
    assert!(events.contains(&CoreEvent::ClipboardWrite {
        selection: b'c',
        payload: b"aGVsbG8=".to_vec()
    }));
    assert!(events.iter().any(|event| matches!(
        event,
        CoreEvent::ShellMark {
            kind: ShellMarkKind::PromptStart,
            exit_code: None
        }
    )));
    assert!(events.iter().any(|event| matches!(
        event,
        CoreEvent::ShellMark {
            kind: ShellMarkKind::CommandEnd,
            exit_code: Some(7)
        }
    )));
    assert!(events.contains(&CoreEvent::Notification("Title: Body".into())));
    assert!(events.contains(&CoreEvent::TitleChanged("okbad".into())));
}

#[test]
fn replies_and_decrqcra_policy() {
    let mut terminal = term(10, 3);
    terminal.feed(b"\x1b[c");
    terminal.feed(b"\x1b[>c");
    terminal.feed(b"\x1b[>0q");
    terminal.feed(b"\x1b[5n\x1b[6n");
    terminal.feed(b"\x1b[1;2H\x1b[6n");
    let replies = terminal.take_replies();
    assert_eq!(replies.len(), 6);
    assert_eq!(replies[0], b"\x1b[?1;2c");
    assert_eq!(replies[1], b"\x1b[>0;100;0c");
    assert_eq!(replies[2], b"\x1bP>|corvnox-kernel(0.1.0)\x1b\\");
    assert_eq!(replies[3], b"\x1b[0n");
    assert_eq!(replies[4], b"\x1b[1;1R");
    assert_eq!(replies[5], b"\x1b[1;2R");

    terminal.feed(b"\x1b[1;1;1;1;1;1*y\x1b[1;1;1;1;1;1$y");
    assert!(terminal.take_replies().is_empty());
}

#[test]
fn osc_52_and_escape_sequences_no_side_effects() {
    let mut terminal = term(4, 1);
    terminal.feed(b"\x1b]1337;File=inline=1:AAAA\x07");
    terminal.feed(b"\x1bPqAAAA\x1b\\");
    terminal.feed(b"\x1b_GAH4AAAA\x1b\\");
    assert!(terminal.take_events().is_empty());
    assert!(terminal.take_replies().is_empty());
    assert_eq!(terminal.screen().row_text(0).trim_end(), "");
}

#[test]
fn osc1_icon_title_is_sanitized() {
    let mut terminal = term(8, 2);
    terminal.feed_str("\x1b]1;icon\u{202E}title\x07");
    let events = terminal.take_events();
    assert_eq!(events, vec![CoreEvent::TitleChanged("icontitle".into())]);
}

#[test]
fn sanitizer_strips_zero_width_and_line_separators() {
    let mut terminal = term(8, 2);
    terminal.feed_str("\x1b]2;x\u{200B}\u{200E}\u{2028}y\x07\x1b]777;notify;");
    let long_title = "T".repeat(400);
    let long_body = "B".repeat(400);
    terminal.feed_str(&long_title);
    terminal.feed(b";");
    terminal.feed_str(&long_body);
    terminal.feed(b"\x07");
    let events = terminal.take_events();
    assert!(events.contains(&CoreEvent::TitleChanged("xy".into())));
    for event in &events {
        if let CoreEvent::Notification(text) = event {
            assert!(!text.contains('\u{200B}'));
            assert!(!text.contains('\u{200E}'));
            assert!(!text.contains('\u{2028}'));
            assert!(text.chars().count() <= 512);
        }
    }
}

#[test]
fn hyperlink_scheme_allowlist() {
    let mut terminal = term(8, 2);
    terminal.feed(b"\x1b]8;;file:///etc/passwd\x07");
    terminal.feed(b"\x1b]8;;javascript:alert(1)\x07");
    terminal.feed(b"\x1b]8;;custom-scheme:thing\x07");
    terminal.feed(b"\x1b]8;;https://example.test/path\x07");
    let events = terminal.take_events();
    let links: Vec<&str> = events
        .iter()
        .filter_map(|event| match event {
            CoreEvent::Hyperlink { uri } => Some(uri.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(links, vec!["https://example.test/path"]);
}

#[test]
fn clipboard_payloads_are_bounded_and_selection_validated() {
    let mut terminal = term(8, 2);
    let mut sequence = b"\x1b]52;c;".to_vec();
    sequence.extend_from_slice(&vec![b'A'; 9000]);
    sequence.push(0x07);
    terminal.feed(&sequence);
    terminal.feed(b"\x1b]52;x;AAAA\x07");
    assert!(terminal.take_events().is_empty());
}

#[test]
fn osc_palette_and_dynamic_colours() {
    let mut terminal = term(8, 2);
    terminal.feed(b"\x1b]4;1;#102030\x07");
    assert_eq!(
        terminal.screen().palette_color(1),
        Rgb8::new(0x10, 0x20, 0x30)
    );
    terminal.feed(b"\x1b]4;1;?\x07");
    let replies = terminal.take_replies();
    assert_eq!(replies.len(), 1);
    assert_eq!(replies[0], b"\x1b]4;1;rgb:1010/2020/3030\x1b\\");

    terminal.feed(b"\x1b]10;#112233\x07\x1b]11;rgb:12/34/56\x07\x1b]12;#abcdef\x07");
    assert_eq!(terminal.screen().default_fg(), Rgb8::new(0x11, 0x22, 0x33));
    assert_eq!(terminal.screen().default_bg(), Rgb8::new(0x12, 0x34, 0x56));
    assert_eq!(
        terminal.screen().cursor_color(),
        Rgb8::new(0xab, 0xcd, 0xef)
    );
    terminal.feed(b"\x1b]10;?\x07\x1b]11;?\x07\x1b]12;?\x07");
    let replies = terminal.take_replies();
    assert_eq!(replies[0], b"\x1b]10;rgb:1111/2222/3333\x1b\\");
    assert_eq!(replies[1], b"\x1b]11;rgb:1212/3434/5656\x1b\\");
    assert_eq!(replies[2], b"\x1b]12;rgb:abab/cdcd/efef\x1b\\");

    terminal.feed(b"\x1b]110\x07\x1b]111\x07\x1b]112\x07");
    assert_eq!(terminal.screen().default_fg(), Rgb8::new(0xd0, 0xd0, 0xd0));
    assert_eq!(terminal.screen().default_bg(), Rgb8::new(0x00, 0x00, 0x00));
    assert_eq!(
        terminal.screen().cursor_color(),
        Rgb8::new(0xff, 0xff, 0xff)
    );

    terminal.feed(b"\x1b]104;1\x07");
    assert_eq!(
        terminal.screen().palette_color(1),
        Rgb8::new(0xcd, 0x00, 0x00)
    );
    terminal.feed(b"\x1b]4;2;#010203;3;?\x07");
    let replies = terminal.take_replies();
    assert_eq!(replies.len(), 1);
    assert_eq!(replies[0], b"\x1b]4;3;rgb:cdcd/cdcd/0000\x1b\\");
    assert_eq!(terminal.screen().palette_color(2), Rgb8::new(1, 2, 3));
}
