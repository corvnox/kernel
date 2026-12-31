// SPDX-License-Identifier: GPL-3.0-or-later

//! ASCII printing, wrapping and charset tests.

use corvnox_kernel::CoreEvent;
use corvnox_types::CellPos;

use super::fixture::{row_text, term};

#[test]
fn prints_ascii_and_handles_controls() {
    let mut terminal = term(16, 4);
    terminal.feed_str("ab");
    assert_eq!(terminal.screen().cursor(), CellPos::new(0, 2));
    terminal.feed(b"\x08");
    assert_eq!(terminal.screen().cursor(), CellPos::new(0, 1));
    terminal.feed(b"\r");
    terminal.feed(b"\t");
    assert_eq!(terminal.screen().cursor(), CellPos::new(0, 8));
    terminal.feed_str("b");
    assert_eq!(row_text(&terminal, 0), "ab      b");
    terminal.feed(b"\x07");
    assert!(
        terminal
            .take_events()
            .iter()
            .any(|event| matches!(event, CoreEvent::Bell))
    );
}

#[test]
fn wraps_with_pending_wrap_and_newline() {
    let mut terminal = term(5, 3);
    terminal.feed_str("hello");
    assert_eq!(row_text(&terminal, 0), "hello");
    assert_eq!(terminal.screen().cursor(), CellPos::new(0, 4));
    terminal.feed_str("x");
    assert_eq!(row_text(&terminal, 0), "hello");
    assert_eq!(row_text(&terminal, 1), "x");
    assert_eq!(terminal.screen().cursor(), CellPos::new(1, 1));
    terminal.feed_str("\r\ny");
    assert_eq!(terminal.screen().cursor(), CellPos::new(2, 1));
    assert_eq!(row_text(&terminal, 2), "y");
}

#[test]
fn dec_special_graphics_charset() {
    let mut terminal = term(4, 1);
    terminal.feed(b"\x1b(0");
    terminal.feed_str("qx");
    terminal.feed(b"\x1b(B");
    assert_eq!(row_text(&terminal, 0), "─│");
}
