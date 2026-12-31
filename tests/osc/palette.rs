// SPDX-License-Identifier: GPL-3.0-or-later

//! OSC palette and dynamic colour tests.

use corvnox_types::Rgb8;

use super::fixture::term;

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
