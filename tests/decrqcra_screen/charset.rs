// SPDX-License-Identifier: GPL-3.0-or-later

//! DECRQCRA character-set and cluster mapping test.

use super::fixture::{enabled, query};

#[test]
fn dec_eight_bit_mapping_and_interned_charsets() {
    let cases: &[(&str, &[u8])] = &[
        ("a", b"\x1bP0!~FF9F\x1b\\"),
        ("é", b"\x1bP0!~FF97\x1b\\"),
        ("\u{00A1}", b"\x1bP0!~FFDF\x1b\\"),
        ("\u{00FF}", b"\x1bP0!~0000\x1b\\"),
        ("\u{0080}", b"\x1bP0!~0000\x1b\\"),
        ("\u{009F}", b"\x1bP0!~FFE1\x1b\\"),
        ("\u{20AC}", b"\x1bP0!~FFE5\x1b\\"),
        ("\u{2500}", b"\x1bP0!~FFE5\x1b\\"),
        ("\u{00A0}", b"\x1bP0!~FFE5\x1b\\"),
        ("\u{1F600}", b"\x1bP0!~FFCA\x1b\\"),
        ("e\u{0301}", b"\x1bP0!~FF9B\x1b\\"),
    ];
    for (text, expected) in cases {
        let mut terminal = enabled(4, 1);
        terminal.feed_str(text);
        assert_eq!(
            query(&mut terminal, b"\x1b[0;0;0;0;0;0*y"),
            vec![expected.to_vec()],
            "text {text:?}"
        );
    }
    let mut gfx = enabled(4, 1);
    gfx.feed(b"\x1b(0q");
    assert_eq!(
        query(&mut gfx, b"\x1b[0;0;0;0;0;0*y"),
        vec![b"\x1bP0!~FFE5\x1b\\".to_vec()]
    );
}
