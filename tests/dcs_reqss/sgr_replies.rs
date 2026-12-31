// SPDX-License-Identifier: GPL-3.0-or-later

//! DECRQSS SGR serialization and underline style tests.

use super::fixture::{reqss_after, term};

#[test]
fn decrqss_sgr_serialization_is_canonical() {
    assert_eq!(
        reqss_after(b"\x1b[1;2;3;4:3;5;7;8;9;53;31;42;58:5:200m"),
        b"\x1bP1$r1;2;3;4:3;5;7;8;9;53;31;42;58:5:200m\x1b\\".to_vec()
    );
    assert_eq!(
        reqss_after(b"\x1b[0;4:5;38;2;10;20;30;48;2;1;2;3;58;2;4;5;6m"),
        b"\x1bP1$r4:5;38:2::10:20:30;48:2::1:2:3;58:2::4:5:6m\x1b\\".to_vec()
    );
    assert_eq!(
        reqss_after(b"\x1b[0;32;101m"),
        b"\x1bP1$r32;101m\x1b\\".to_vec()
    );
    assert_eq!(
        reqss_after(b"\x1b[0;38:5:200;48:5:17m"),
        b"\x1bP1$r38:5:200;48:5:17m\x1b\\".to_vec()
    );
}

#[test]
fn decrqss_underline_styles_serialize() {
    for style in 1..=5u8 {
        let mut terminal = term(8, 2);
        let sequence = format!("\x1b[0;4:{style}m\x1bP$qm\x1b\\");
        terminal.feed(sequence.as_bytes());
        let replies = terminal.take_replies();
        assert_eq!(
            replies,
            vec![format!("\x1bP1$r4:{style}m\x1b\\").into_bytes()]
        );
    }
}
