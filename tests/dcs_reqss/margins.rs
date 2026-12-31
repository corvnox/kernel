// SPDX-License-Identifier: GPL-3.0-or-later

//! DECRQSS margin and cursor style reply test.

use super::fixture::term;

#[test]
fn decrqss_margins_and_cursor_style() {
    let mut terminal = term(8, 6);
    terminal.feed(b"\x1b[2;4r");
    terminal.feed(b"\x1bP$qr\x1b\\");
    assert_eq!(
        terminal.take_replies(),
        vec![b"\x1bP1$r2;4r\x1b\\".to_vec()]
    );

    terminal.feed(b"\x1b[5 q");
    terminal.feed(b"\x1bP$q q\x1b\\");
    terminal.feed(b"\x1b[3 q");
    terminal.feed(b"\x1bP$q q\x1b\\");
    assert_eq!(
        terminal.take_replies(),
        vec![b"\x1bP1$r5 q\x1b\\".to_vec(), b"\x1bP1$r3 q\x1b\\".to_vec()]
    );

    terminal.feed(b"\x1b[?69h\x1b[2;6s\x1bP$qs\x1b\\");
    assert_eq!(
        terminal.take_replies(),
        vec![b"\x1bP1$r2;6s\x1b\\".to_vec()]
    );
    terminal.feed(b"\x1b[?69l\x1bP$qs\x1b\\");
    assert_eq!(terminal.take_replies(), vec![b"\x1bP0$r\x1b\\".to_vec()]);
}
