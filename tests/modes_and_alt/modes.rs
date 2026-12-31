// SPDX-License-Identifier: GPL-3.0-or-later

//! Private mode, DECRQM and origin addressing tests.

use corvnox_kernel::MouseMode;
use corvnox_types::CellPos;

use super::fixture::term;

#[test]
fn private_modes_and_deprqm() {
    let mut terminal = term(10, 3);
    assert!(terminal.modes().auto_wrap());
    assert!(terminal.modes().cursor_visible());
    assert_eq!(terminal.modes().mouse_mode(), MouseMode::Off);

    terminal.feed(b"\x1b[?7l\x1b[?25l\x1b[?1002h\x1b[?2004h\x1b[?2026h\x1b[?2027h");
    assert!(!terminal.modes().auto_wrap());
    assert!(!terminal.modes().cursor_visible());
    assert_eq!(terminal.modes().mouse_mode(), MouseMode::ButtonEvent);
    assert!(terminal.modes().bracketed_paste());
    assert!(terminal.modes().sync_output());
    assert!(terminal.modes().grapheme_clustering());

    terminal.feed(b"\x1b[?7$p\x1b[?25$p\x1b[?9999$p");
    let replies = terminal.take_replies();
    assert_eq!(replies.len(), 3);
    assert_eq!(replies[0], b"\x1b[?7;2$y");
    assert_eq!(replies[1], b"\x1b[?25;2$y");
    assert_eq!(replies[2], b"\x1b[?9999;0$y");

    terminal.feed(b"\x1b[4h\x1b[20h");
    assert!(terminal.modes().insert_mode());
    assert!(terminal.modes().newline_mode());
    terminal.feed(b"\x1b[4l\x1b[20l");
    assert!(!terminal.modes().insert_mode());
    assert!(!terminal.modes().newline_mode());
}

#[test]
fn origin_mode_and_cursor_addressing() {
    let mut terminal = term(8, 5);
    terminal.feed(b"\x1b[2;4r\x1b[?6h\x1b[1;1H");
    assert_eq!(terminal.screen().cursor(), CellPos::new(1, 0));
    terminal.feed(b"\x1b[2;3H");
    assert_eq!(terminal.screen().cursor(), CellPos::new(2, 2));
    terminal.feed(b"\x1b[?6l\x1b[1;1H");
    assert_eq!(terminal.screen().cursor(), CellPos::new(0, 0));
}
