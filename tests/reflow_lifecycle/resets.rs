// SPDX-License-Identifier: GPL-3.0-or-later

//! Reset and erase wrap-flag lifecycle tests.

use super::fixture::{row_text, term, wrap_flags};

#[test]
fn soft_and_hard_reset_clear_wrap_flags_and_history() {
    let mut terminal = term(5, 2, 10);
    terminal.feed_str("abcdef");
    assert!(terminal.screen().row_wrapped(0));
    terminal.feed(b"\x1b[!p");
    assert_eq!(wrap_flags(&terminal), vec![false, false]);

    terminal.feed(b"\x1b[2J\x1b[Habcdef");
    assert!(terminal.screen().row_wrapped(0));
    terminal.feed(b"\r\n");
    assert!(terminal.screen().scrollback_len() > 0);
    terminal.feed(b"\x1bc");
    assert_eq!(wrap_flags(&terminal), vec![false, false]);
    assert_eq!(terminal.screen().scrollback_len(), 0);
    assert_eq!(row_text(&terminal, 0), "");
}

#[test]
fn full_line_erases_reset_wrap_but_partial_erase_keeps_it() {
    let mut terminal = term(5, 2, 10);
    terminal.feed_str("abcdef");
    assert!(terminal.screen().row_wrapped(0));
    terminal.feed(b"\x1b[1;3H\x1b[K");
    assert!(terminal.screen().row_wrapped(0));
    terminal.feed(b"\x1b[1;1H\x1b[2K");
    assert!(!terminal.screen().row_wrapped(0));

    let mut ed0 = term(5, 2, 10);
    ed0.feed_str("abcdef");
    ed0.feed(b"\x1b[1;1H\x1b[J");
    assert!(!ed0.screen().row_wrapped(0));

    let mut ed1 = term(5, 2, 10);
    ed1.feed_str("abcdef");
    ed1.feed(b"\x1b[1;5H\x1b[1J");
    assert!(!ed1.screen().row_wrapped(0));
}
