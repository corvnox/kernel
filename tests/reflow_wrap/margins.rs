// SPDX-License-Identifier: GPL-3.0-or-later

//! Custom-margin and rows-only crop-path reflow test.

use super::fixture::{row_text, term, wrap_flags};

#[test]
fn same_dimensions_and_custom_margins_use_crop_path() {
    let mut margins = term(6, 3, 10);
    margins.feed_str("abcdef");
    margins.feed(b"\x1b[?69h\x1b[2;5s");
    margins.resize(4, 3);
    assert_eq!(row_text(&margins, 0), "abcd");
    assert_eq!(wrap_flags(&margins), vec![false, false, false]);

    let mut rows_only = term(5, 2, 10);
    rows_only.feed_str("abcdefgh");
    rows_only.resize(5, 4);
    assert_eq!(row_text(&rows_only, 0), "abcde");
    assert_eq!(row_text(&rows_only, 1), "fgh");
    assert_eq!(wrap_flags(&rows_only), vec![true, false, false, false]);
}
