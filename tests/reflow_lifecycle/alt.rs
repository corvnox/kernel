// SPDX-License-Identifier: GPL-3.0-or-later

//! Alternate-screen resize reflow test.

use super::fixture::{row_text, term, wrap_flags};

#[test]
fn alt_screen_resize_reflows_saved_main_and_crops_alt() {
    let mut terminal = term(5, 2, 10);
    terminal.feed_str("abcde");
    terminal.feed_str("fgh");
    assert_eq!(wrap_flags(&terminal), vec![true, false]);

    terminal.feed(b"\x1b[?1049h");
    terminal.feed_str("ALT");
    terminal.resize(4, 3);
    assert!(terminal.screen().alt_active());
    assert_eq!(row_text(&terminal, 0), "ALT");
    assert_eq!(wrap_flags(&terminal), vec![false, false, false]);

    terminal.feed(b"\x1b[?1049l");
    assert!(!terminal.screen().alt_active());
    assert_eq!(row_text(&terminal, 0), "abcd");
    assert_eq!(row_text(&terminal, 1), "efgh");
    assert_eq!(row_text(&terminal, 2), "");
    assert_eq!(wrap_flags(&terminal), vec![true, false, false]);
    assert_eq!(terminal.screen().scrollback_len(), 0);
}
