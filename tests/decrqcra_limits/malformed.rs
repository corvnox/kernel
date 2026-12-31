// SPDX-License-Identifier: GPL-3.0-or-later

//! DECRQCRA malformed sequence handling test.

use super::fixture::{enabled, query};

#[test]
fn malformed_private_intermediate_and_old_sequences_are_ignored() {
    let mut terminal = enabled(4, 2);
    let replies = query(
        &mut terminal,
        b"\x1b[*y\x1b[1*y\x1b[;;;*y\x1b[1:2;0;1;1;1;1*y\x1b[7;0;1;1;1;1*y\
          \x1b[1;1;1;1;1;1$y\x1b[1;1;1;1;1;1#y\x1b[?1*y\x1b[>1*y\
          \x1b[1;1;1;1;1;1**y\x1b[1;1;1;1;1;1 y",
    );
    assert_eq!(
        replies,
        vec![
            b"\x1bP0!~0000\x1b\\".to_vec(),
            b"\x1bP1!~0000\x1b\\".to_vec(),
            b"\x1bP0!~0000\x1b\\".to_vec(),
            b"\x1bP1!~0000\x1b\\".to_vec(),
            b"\x1bP7!~0000\x1b\\".to_vec(),
        ]
    );
}
