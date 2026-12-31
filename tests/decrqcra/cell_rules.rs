// SPDX-License-Identifier: GPL-3.0-or-later

//! DECRQCRA space exemption and undrawn-cell tests.

use super::fixture::{enabled, query};

#[test]
fn first_space_exemption_survives_undrawn_and_clears_after_row() {
    let mut terminal = enabled(6, 3);
    terminal.feed(b"\x1b[1;2H  \x1b[2;1H \x1b[3;1H ");
    assert_eq!(
        query(&mut terminal, b"\x1b[9;0;0;0;0;0*y"),
        vec![b"\x1bP9!~FFE0\x1b\\".to_vec()]
    );
}

#[test]
fn undrawn_and_bce_erased_cells_are_skipped() {
    let mut terminal = enabled(4, 2);
    terminal.feed(b"\x1b[1;44m\x1b[2J\x1b[0m");
    assert_eq!(
        query(&mut terminal, b"\x1b[0;0;0;0;0;0*y"),
        vec![b"\x1bP0!~0000\x1b\\".to_vec()]
    );
    terminal.feed(b"\x1b[1;1HA\x1b[2K");
    assert_eq!(
        query(&mut terminal, b"\x1b[0;0;0;0;0;0*y"),
        vec![b"\x1bP0!~0000\x1b\\".to_vec()]
    );
}
