// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::{CoreEvent, MouseMode, Terminal, TerminalConfig};
use corvnox_types::CellPos;

fn term(cols: usize, rows: usize) -> Terminal {
    Terminal::new(TerminalConfig::new(cols, rows))
}

fn row_text(terminal: &Terminal, row: usize) -> String {
    terminal.screen().row_text(row).trim_end().to_string()
}

#[test]
fn private_modes_and_deprqm() {
    let mut terminal = term(10, 3);
    assert!(terminal.modes().auto_wrap());
    assert!(terminal.modes().cursor_visible());
    assert_eq!(terminal.modes().mouse_mode(), MouseMode::Off);

    terminal.feed(b"\x1b[?7l\x1b[?25l\x1b[?1002h\x1b[?2004h\x1b[?2026h\x1b[?2027h");
    assert!(!terminal.modes().auto_wrap());
    assert!(!terminal.modes().cursor_visible());
    assert_eq!(terminal.modes().mouse_mode(), MouseMode::ButtonEvent);
    assert!(terminal.modes().bracketed_paste());
    assert!(terminal.modes().sync_output());
    assert!(terminal.modes().grapheme_clustering());

    terminal.feed(b"\x1b[?7$p\x1b[?25$p\x1b[?9999$p");
    let replies = terminal.take_replies();
    assert_eq!(replies.len(), 3);
    assert_eq!(replies[0], b"\x1b[?7;2$y");
    assert_eq!(replies[1], b"\x1b[?25;2$y");
    assert_eq!(replies[2], b"\x1b[?9999;0$y");

    terminal.feed(b"\x1b[4h\x1b[20h");
    assert!(terminal.modes().insert_mode());
    assert!(terminal.modes().newline_mode());
    terminal.feed(b"\x1b[4l\x1b[20l");
    assert!(!terminal.modes().insert_mode());
    assert!(!terminal.modes().newline_mode());
}

#[test]
fn origin_mode_and_cursor_addressing() {
    let mut terminal = term(8, 5);
    terminal.feed(b"\x1b[2;4r\x1b[?6h\x1b[1;1H");
    assert_eq!(terminal.screen().cursor(), CellPos::new(1, 0));
    terminal.feed(b"\x1b[2;3H");
    assert_eq!(terminal.screen().cursor(), CellPos::new(2, 2));
    terminal.feed(b"\x1b[?6l\x1b[1;1H");
    assert_eq!(terminal.screen().cursor(), CellPos::new(0, 0));
}

#[test]
fn alt_screen_and_save_restore() {
    let mut terminal = term(6, 2);
    terminal.feed_str("main");
    terminal.feed(b"\x1b[2;2H\x1b[?1049h");
    assert!(terminal.screen().alt_active());
    assert_eq!(row_text(&terminal, 0), "");
    terminal.feed_str("alt");
    assert_eq!(row_text(&terminal, 0), "alt");
    terminal.feed(b"\x1b[?1049l");
    assert!(!terminal.screen().alt_active());
    assert_eq!(row_text(&terminal, 0), "main");
    assert_eq!(terminal.screen().cursor(), CellPos::new(1, 1));

    terminal.feed(b"\x1b[?1048h\x1b[3;1H\x1b[?1048l");
    assert_eq!(terminal.screen().cursor(), CellPos::new(1, 1));
}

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
fn tabs_and_cursor_style() {
    let mut terminal = term(16, 2);
    terminal.feed(b"\t");
    assert_eq!(terminal.screen().cursor(), CellPos::new(0, 8));
    terminal.feed(b"\t");
    assert_eq!(terminal.screen().cursor(), CellPos::new(0, 15));
    terminal.feed(b"\x1b[Z");
    assert_eq!(terminal.screen().cursor(), CellPos::new(0, 8));
    terminal.feed(b"\x1b[3g\x1b[1;1H\t");
    assert_eq!(terminal.screen().cursor(), CellPos::new(0, 15));
    terminal.feed(b"\x1b[5 q");
    assert_eq!(terminal.modes().cursor_style(), 5);
    terminal.feed(b"\x1b[0 q");
    assert_eq!(terminal.modes().cursor_style(), 0);
    assert!(terminal.take_events().is_empty());
    let _ = CoreEvent::Bell;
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

#[test]
fn alt_screen_erase_scrollback_does_not_touch_primary_history() {
    let mut terminal = term(4, 2);
    terminal.feed_str("a\r\nb\r\nc\r\nd");
    assert!(terminal.screen().scrollback_len() > 0);
    let before = terminal.screen().scrollback_len();
    terminal.feed(b"\x1b[?1049h\x1b[3J\x1b[?1049l");
    assert_eq!(terminal.screen().scrollback_len(), before);
}
