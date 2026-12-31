// SPDX-License-Identifier: GPL-3.0-or-later

//! DECRQCRA attribute weight and extended-attribute tests.

use super::fixture::{enabled, query};

#[test]
fn attribute_weights_are_added_and_sum_is_negated() {
    let mut terminal = enabled(6, 1);
    terminal.feed(b"\x1b[0mA\x1b[0;1mA\x1b[0;5mA\x1b[0;7mA\x1b[0;4mA\x1b[0;8mA\x1b[0m");
    let queries = b"\x1b[1;0;1;1;1;1*y\x1b[2;0;1;2;1;2*y\x1b[3;0;1;3;1;3*y\
                    \x1b[4;0;1;4;1;4*y\x1b[5;0;1;5;1;5*y\x1b[6;0;1;6;1;6*y";
    assert_eq!(
        query(&mut terminal, queries),
        vec![
            b"\x1bP1!~FFBF\x1b\\".to_vec(),
            b"\x1bP2!~FF3F\x1b\\".to_vec(),
            b"\x1bP3!~FF7F\x1b\\".to_vec(),
            b"\x1bP4!~FF9F\x1b\\".to_vec(),
            b"\x1bP5!~FFAF\x1b\\".to_vec(),
            b"\x1bP6!~FFB7\x1b\\".to_vec(),
        ]
    );

    let mut combined = enabled(2, 1);
    combined.feed(b"\x1b[0;1;4;5;7;8mA\x1b[0m");
    assert_eq!(
        query(&mut combined, b"\x1b[1;0;0;0;0;0*y"),
        vec![b"\x1bP1!~FEC7\x1b\\".to_vec()]
    );
}

#[test]
fn extended_attributes_keep_written_spaces() {
    for (sgr, expected) in [
        ("2m", b"\x1bP1!~FF9F\x1b\\".as_slice()),
        ("3m", b"\x1bP1!~FF9F\x1b\\".as_slice()),
        ("9m", b"\x1bP1!~FF9F\x1b\\".as_slice()),
        ("4:2m", b"\x1bP1!~FF8F\x1b\\".as_slice()),
    ] {
        let mut terminal = enabled(3, 1);
        terminal.feed(b"A\x1b[0;");
        terminal.feed(sgr.as_bytes());
        terminal.feed(b" \x1b[0m");
        assert_eq!(
            query(&mut terminal, b"\x1b[1;0;0;0;0;0*y"),
            vec![expected.to_vec()]
        );
    }

    let mut plain = enabled(3, 1);
    plain.feed(b"A ");
    assert_eq!(
        query(&mut plain, b"\x1b[1;0;0;0;0;0*y"),
        vec![b"\x1bP1!~FFBF\x1b\\".to_vec()]
    );
}
