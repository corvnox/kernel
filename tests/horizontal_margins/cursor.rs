// SPDX-License-Identifier: GPL-3.0-or-later

//! Cursor motion clamping at horizontal margins.

use corvnox_types::CellPos;

use super::fixtures::{cursor, term};

#[test]
fn cursor_motions_cr_bs_and_tabs_stop_at_margins() {
    let mut terminal = term(20, 3);
    terminal.feed(b"\x1b[?69h\x1b[3;7s");

    terminal.feed(b"\x1b[1;8H\x1b[99C");
    assert_eq!(cursor(&terminal), CellPos::new(0, 19));
    terminal.feed(b"\x1b[1;7H\x1b[99C");
    assert_eq!(cursor(&terminal), CellPos::new(0, 6));
    terminal.feed(b"\x1b[1;8H\x1b[99D");
    assert_eq!(cursor(&terminal), CellPos::new(0, 2));
    terminal.feed(b"\x1b[1;2H\x1b[99D");
    assert_eq!(cursor(&terminal), CellPos::new(0, 0));

    terminal.feed(b"\x1b[1;7H\r");
    assert_eq!(cursor(&terminal), CellPos::new(0, 2));
    terminal.feed(b"\x1b[1;2H\r");
    assert_eq!(cursor(&terminal), CellPos::new(0, 0));
    terminal.feed(b"\x1b[1;4H\x08\x08\x08");
    assert_eq!(cursor(&terminal), CellPos::new(0, 2));
    terminal.feed(b"\x1b[1;2H\x08");
    assert_eq!(cursor(&terminal), CellPos::new(0, 0));

    terminal.feed(b"\x1b[1;3H\t");
    assert_eq!(cursor(&terminal), CellPos::new(0, 6));
    terminal.feed(b"\t\x1b[2I");
    assert_eq!(cursor(&terminal), CellPos::new(0, 6));
    terminal.feed(b"\x1b[1;8H\t");
    assert_eq!(cursor(&terminal), CellPos::new(0, 8));

    terminal.feed(b"\x1b[1;6H\x1b[Z");
    assert_eq!(cursor(&terminal), CellPos::new(0, 0));
    terminal.feed(b"\x1b[?6h\x1b[3C\x1b[Z");
    assert_eq!(cursor(&terminal), CellPos::new(0, 2));
}
