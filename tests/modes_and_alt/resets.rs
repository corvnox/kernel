// SPDX-License-Identifier: GPL-3.0-or-later

//! Mode save/restore, DECSTR and hard reset tests.

use corvnox_kernel::MouseMode;
use corvnox_types::CellPos;

use super::fixture::{row_text, term};

#[test]
fn save_restore_xtsave_and_resets() {
    let mut terminal = term(8, 3);
    terminal.feed(b"\x1b[?7l\x1b[?7s\x1b[?7h");
    assert!(terminal.modes().auto_wrap());
    terminal.feed(b"\x1b[?7r");
    assert!(!terminal.modes().auto_wrap());

    terminal.feed(b"\x1b[1m\x1b[31m\x1b[2J");
    terminal.feed(b"\x1b[!p");
    assert_eq!(
        terminal
            .screen()
            .cell(CellPos::new(0, 0))
            .expect("cell")
            .attrs()
            .fg,
        corvnox_types::ColorSpec::Default
    );
    assert!(terminal.modes().auto_wrap());

    terminal.feed(b"\x1b[?25l\x1b[?2004h\x1b[2Jx");
    terminal.feed(b"\x1bc");
    assert!(terminal.modes().cursor_visible());
    assert_eq!(row_text(&terminal, 0), "");
    assert_eq!(terminal.screen().cursor(), CellPos::new(0, 0));
    let _ = terminal.take_events();
}

#[test]
fn decstr_resets_mouse_and_saved_modes() {
    let mut terminal = term(8, 2);
    terminal.feed(b"\x1b[?1000h\x1b[?1006h\x1b[?1015h\x1b[?25l\x1b[?25s\x1b[!p");
    assert_eq!(terminal.modes().mouse_mode(), MouseMode::Off);
    assert!(!terminal.modes().mouse_sgr());
    assert!(!terminal.modes().mouse_urxvt());
    assert!(terminal.modes().cursor_visible());
    terminal.feed(b"\x1b[?25r");
    assert!(terminal.modes().cursor_visible());
}
