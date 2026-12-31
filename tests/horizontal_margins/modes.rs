// SPDX-License-Identifier: GPL-3.0-or-later

//! Margin mode gating, origin addressing and DSR tests.

use corvnox_types::CellPos;

use super::fixtures::{cursor, reqss, term};

#[test]
fn mode_gating_margins_and_decrqss() {
    let mut terminal = term(8, 3);
    terminal.feed(b"\x1b[2;2H\x1b[2;4s\x1b[1;1H\x1b[u");
    assert_eq!(cursor(&terminal), CellPos::new(1, 1));

    terminal.feed(b"\x1b[?69h\x1b[?69$p");
    assert!(terminal.modes().left_right_margin());
    assert_eq!(terminal.take_replies(), vec![b"\x1b[?69;1$y".to_vec()]);

    terminal.feed(b"\x1b[3;5H\x1b[2;2s\x1b[9;3s\x1b[0;1s");
    assert_eq!(cursor(&terminal), CellPos::new(2, 4));
    terminal.feed(b"\x1b[2;5s");
    assert_eq!(cursor(&terminal), CellPos::new(0, 0));
    assert_eq!(reqss(&mut terminal), vec![b"\x1bP1$r2;5s\x1b\\".to_vec()]);

    terminal.feed(b"\x1b[?6h");
    assert_eq!(cursor(&terminal), CellPos::new(0, 1));
    terminal.feed(b"\x1b[1;1H");
    assert_eq!(cursor(&terminal), CellPos::new(0, 1));
    terminal.feed(b"\x1b[s");
    assert_eq!(cursor(&terminal), CellPos::new(0, 0));
    assert_eq!(reqss(&mut terminal), vec![b"\x1bP1$r1;8s\x1b\\".to_vec()]);

    terminal.feed(b"\x1b[2;5s");
    assert_eq!(cursor(&terminal), CellPos::new(0, 1));
    terminal.feed(b"\x1b[?69l");
    assert_eq!(cursor(&terminal), CellPos::new(0, 1));
    assert_eq!(reqss(&mut terminal), vec![b"\x1bP0$r\x1b\\".to_vec()]);

    terminal.feed(b"\x1b[2;3H\x1b[2;6s\x1b[1;1H\x1b[u");
    assert_eq!(cursor(&terminal), CellPos::new(1, 2));
}

#[test]
fn origin_addressing_and_dsr_use_both_margins() {
    let mut terminal = term(10, 5);
    terminal.feed(b"\x1b[?69h\x1b[3;7s\x1b[2;4r\x1b[?6h");
    assert_eq!(cursor(&terminal), CellPos::new(1, 2));

    terminal.feed(b"\x1b[1;1H\x1b[2;3H");
    assert_eq!(cursor(&terminal), CellPos::new(2, 4));
    terminal.feed(b"\x1b[99;99H");
    assert_eq!(cursor(&terminal), CellPos::new(3, 6));
    terminal.feed(b"\x1b[1G");
    assert_eq!(cursor(&terminal), CellPos::new(3, 2));
    terminal.feed(b"\x1b[1d");
    assert_eq!(cursor(&terminal), CellPos::new(1, 2));
    terminal.feed(b"\x1b[6n");
    assert_eq!(terminal.take_replies(), vec![b"\x1b[1;1R".to_vec()]);

    terminal.feed(b"\x1b[?6l\x1b[2;3H\x1b[6n");
    assert_eq!(cursor(&terminal), CellPos::new(1, 2));
    assert_eq!(terminal.take_replies(), vec![b"\x1b[2;3R".to_vec()]);
    terminal.feed(b"\x1b[?6h");
    assert_eq!(cursor(&terminal), CellPos::new(1, 2));
}
