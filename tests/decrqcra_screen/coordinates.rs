// SPDX-License-Identifier: GPL-3.0-or-later

//! DECRQCRA default-parameter and origin-margin coordinate tests.

use super::fixture::{enabled, query};

#[test]
fn omitted_and_zero_parameters_use_defaults_and_clamp() {
    let mut terminal = enabled(4, 2);
    terminal.feed_str("A");
    assert_eq!(
        query(&mut terminal, b"\x1b[3*y"),
        vec![b"\x1bP3!~FFBF\x1b\\".to_vec()]
    );
    assert_eq!(
        query(&mut terminal, b"\x1b[3;0;0;0;0;0*y"),
        vec![b"\x1bP3!~FFBF\x1b\\".to_vec()]
    );
    assert_eq!(
        query(&mut terminal, b"\x1b[3;7;0;0;0;0*y"),
        vec![b"\x1bP3!~FFBF\x1b\\".to_vec()]
    );

    terminal.feed(b"\x1b[2;4HZ");
    assert_eq!(
        query(&mut terminal, b"\x1b[4;0;99;99;99;99*y"),
        vec![b"\x1bP4!~FFA6\x1b\\".to_vec()]
    );
    assert_eq!(
        query(&mut terminal, b"\x1b[5;0;1;1;1;0*y"),
        vec![b"\x1bP5!~FFBF\x1b\\".to_vec()]
    );
}

#[test]
fn origin_mode_offsets_by_both_margins_and_clamps() {
    let mut terminal = enabled(6, 5);
    for (row, col, ch) in [
        (1, 2, 'a'),
        (2, 1, 'b'),
        (2, 2, 'B'),
        (2, 5, 'x'),
        (2, 6, 'E'),
        (3, 3, 'C'),
        (3, 4, 'D'),
        (5, 6, 'Z'),
    ] {
        terminal.feed(format!("\x1b[{row};{col}H{ch}").as_bytes());
    }
    terminal.feed(b"\x1b[2;4r\x1b[?69h\x1b[2;5s\x1b[?6h");

    assert_eq!(
        query(&mut terminal, b"\x1b[7;0;1;1;2;3*y"),
        vec![b"\x1bP7!~FF37\x1b\\".to_vec()]
    );
    assert_eq!(
        query(&mut terminal, b"\x1b[8;0;1;1;1;99*y"),
        vec![b"\x1bP8!~FF01\x1b\\".to_vec()]
    );
    assert_eq!(
        query(&mut terminal, b"\x1b[9;0;99;99;99;99*y"),
        vec![b"\x1bP9!~FFA6\x1b\\".to_vec()]
    );

    terminal.feed(b"\x1b[?6l");
    assert_eq!(
        query(&mut terminal, b"\x1b[10;0;1;1;2;4*y"),
        vec![b"\x1bP10!~FEFB\x1b\\".to_vec()]
    );
}
