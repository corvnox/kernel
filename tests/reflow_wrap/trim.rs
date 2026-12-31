// SPDX-License-Identifier: GPL-3.0-or-later

//! Trailing blank trimming behavior across reflow.

use corvnox_types::CellPos;

use super::fixture::{row_text, term, wrap_flags};

#[test]
fn trailing_untouched_blanks_trim_but_written_and_attributed_cells_stay() {
    let mut untouched = term(6, 2, 10);
    untouched.feed_str("abcd");
    untouched.resize(4, 2);
    assert_eq!(row_text(&untouched, 0), "abcd");
    assert_eq!(wrap_flags(&untouched), vec![false, false]);

    let mut written = term(6, 2, 10);
    written.feed_str("abcd ");
    written.resize(4, 2);
    assert_eq!(row_text(&written, 0), "abcd");
    assert_eq!(written.screen().text_at(CellPos::new(1, 0)), Some(" "));
    assert_eq!(wrap_flags(&written), vec![true, false]);

    let mut attributed = term(5, 2, 10);
    attributed.feed(b"abcd\x1b[44m\x1b[1X");
    attributed.resize(4, 2);
    assert_eq!(wrap_flags(&attributed), vec![true, false]);
    let cell = attributed.screen().cell(CellPos::new(1, 0)).expect("cell");
    assert_eq!(cell.attrs().bg, corvnox_types::ColorSpec::Indexed(4));
}
