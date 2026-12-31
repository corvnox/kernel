// SPDX-License-Identifier: GPL-3.0-or-later

//! Wide-cell DECRQCRA checksum test.

use super::fixture::{enabled, query};

#[test]
fn wide_cells_count_both_halves_as_escape() {
    let mut terminal = enabled(4, 1);
    terminal.feed_str("中");
    assert_eq!(
        query(&mut terminal, b"\x1b[1;0;0;0;0;0*y"),
        vec![b"\x1bP1!~FFCA\x1b\\".to_vec()]
    );
}
