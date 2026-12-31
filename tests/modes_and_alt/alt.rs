// SPDX-License-Identifier: GPL-3.0-or-later

//! Alternate-screen and scrollback isolation tests.

use corvnox_types::CellPos;

use super::fixture::{row_text, term};

#[test]
fn alt_screen_and_save_restore() {
    let mut terminal = term(6, 2);
    terminal.feed_str("main");
    terminal.feed(b"\x1b[2;2H\x1b[?1049h");
    assert!(terminal.screen().alt_active());
    assert_eq!(row_text(&terminal, 0), "");
    terminal.feed_str("alt");
    assert_eq!(row_text(&terminal, 0), "alt");
    terminal.feed(b"\x1b[?1049l");
    assert!(!terminal.screen().alt_active());
    assert_eq!(row_text(&terminal, 0), "main");
    assert_eq!(terminal.screen().cursor(), CellPos::new(1, 1));

    terminal.feed(b"\x1b[?1048h\x1b[3;1H\x1b[?1048l");
    assert_eq!(terminal.screen().cursor(), CellPos::new(1, 1));
}

#[test]
fn alt_screen_erase_scrollback_does_not_touch_primary_history() {
    let mut terminal = term(4, 2);
    terminal.feed_str("a\r\nb\r\nc\r\nd");
    assert!(terminal.screen().scrollback_len() > 0);
    let before = terminal.screen().scrollback_len();
    terminal.feed(b"\x1b[?1049h\x1b[3J\x1b[?1049l");
    assert_eq!(terminal.screen().scrollback_len(), before);
}
