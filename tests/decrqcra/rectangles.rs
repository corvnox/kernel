// SPDX-License-Identifier: GPL-3.0-or-later

//! DECRQCRA rectangle bounds tests.

use super::fixture::{enabled, query};

#[test]
fn empty_and_inverted_rectangles_reply_zero() {
    let mut terminal = enabled(5, 3);
    terminal.feed_str("abc");
    assert_eq!(
        query(&mut terminal, b"\x1b[1;0;5;1;2;5*y"),
        vec![b"\x1bP1!~0000\x1b\\".to_vec()]
    );
    assert_eq!(
        query(&mut terminal, b"\x1b[2;0;1;4;3;2*y"),
        vec![b"\x1bP2!~0000\x1b\\".to_vec()]
    );
}

#[test]
fn rectangle_bounds_select_only_the_requested_cells() {
    let mut terminal = enabled(5, 3);
    let cells = [
        (1, 1, 'z'),
        (1, 5, 'g'),
        (2, 2, 'a'),
        (2, 3, 'b'),
        (2, 4, 'c'),
        (2, 5, 'f'),
        (3, 1, 'h'),
        (3, 2, 'd'),
        (3, 4, 'e'),
    ];
    for (row, col, ch) in cells {
        terminal.feed(format!("\x1b[{row};{col}H{ch}").as_bytes());
    }
    assert_eq!(
        query(&mut terminal, b"\x1b[3;0;2;2;3;4*y"),
        vec![b"\x1bP3!~FE11\x1b\\".to_vec()]
    );
}
