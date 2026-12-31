// SPDX-License-Identifier: GPL-3.0-or-later

//! DECRQCRA alternate-screen and scrollback isolation tests.

use super::fixture::{enabled, query};

#[test]
fn alt_screen_and_scrollback_are_not_leaked() {
    let mut terminal = enabled(4, 2);
    terminal.feed_str("main");
    terminal.feed(b"\x1b[?1049h");
    terminal.feed_str("alt");
    assert_eq!(
        query(&mut terminal, b"\x1b[0;0;0;0;0;0*y"),
        vec![b"\x1bP0!~FEBF\x1b\\".to_vec()]
    );
    terminal.feed(b"\x1b[?1049l");
    assert_eq!(
        query(&mut terminal, b"\x1b[0;0;0;0;0;0*y"),
        vec![b"\x1bP0!~FE5B\x1b\\".to_vec()]
    );

    let mut history = enabled(3, 2);
    history.feed_str("abc\r\ndef\r\nghi");
    assert_eq!(history.screen().scrollback_len(), 1);
    assert_eq!(
        query(&mut history, b"\x1b[0;0;0;0;0;0*y"),
        vec![b"\x1bP0!~FD99\x1b\\".to_vec()]
    );
}
