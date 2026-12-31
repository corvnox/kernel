// SPDX-License-Identifier: GPL-3.0-or-later

//! Reset, resize and alternate-screen margin lifecycle test.

use super::fixtures::{reqss, term};

#[test]
fn soft_hard_reset_resize_and_alt_screen_margin_lifecycle() {
    let mut terminal = term(8, 3);
    terminal.feed(b"\x1b[?69h\x1b[2;5s");
    assert_eq!(reqss(&mut terminal), vec![b"\x1bP1$r2;5s\x1b\\".to_vec()]);
    terminal.feed(b"\x1b[!p");
    assert!(!terminal.modes().left_right_margin());
    assert_eq!(reqss(&mut terminal), vec![b"\x1bP0$r\x1b\\".to_vec()]);

    terminal.feed(b"\x1b[?69h\x1b[2;5s");
    terminal.resize(10, 4);
    assert!(terminal.modes().left_right_margin());
    assert_eq!(reqss(&mut terminal), vec![b"\x1bP1$r1;10s\x1b\\".to_vec()]);

    terminal.feed(b"\x1b[2;5s\x1bc\x1b[?69h");
    assert_eq!(reqss(&mut terminal), vec![b"\x1bP1$r1;10s\x1b\\".to_vec()]);

    let mut alt = term(8, 2);
    alt.feed(b"\x1b[?69h\x1b[2;5s\x1b[?1049h");
    assert!(alt.screen().alt_active());
    assert_eq!(reqss(&mut alt), vec![b"\x1bP1$r1;8s\x1b\\".to_vec()]);
    alt.feed(b"\x1b[3;6s");
    assert_eq!(reqss(&mut alt), vec![b"\x1bP1$r3;6s\x1b\\".to_vec()]);
    alt.feed(b"\x1b[?1049l");
    assert!(!alt.screen().alt_active());
    assert_eq!(reqss(&mut alt), vec![b"\x1bP1$r2;5s\x1b\\".to_vec()]);
}
