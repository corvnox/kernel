// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::{Terminal, TerminalConfig};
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
