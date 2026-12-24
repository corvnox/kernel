// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_types::CellPos;

fn term(cols: usize, rows: usize, scrollback_lines: usize) -> Terminal {
    let mut config = TerminalConfig::new(cols, rows);
    config.scrollback_lines = scrollback_lines;
    Terminal::new(config)
}

fn row_text(terminal: &Terminal, row: usize) -> String {
    terminal.screen().row_text(row).trim_end().to_string()
}

fn wrap_flags(terminal: &Terminal) -> Vec<bool> {
    (0..terminal.screen().size().rows)
        .map(|row| terminal.screen().row_wrapped(row))
        .collect()
}

#[test]
fn alt_screen_resize_reflows_saved_main_and_crops_alt() {
    let mut terminal = term(5, 2, 10);
    terminal.feed_str("abcde");
    terminal.feed_str("fgh");
    assert_eq!(wrap_flags(&terminal), vec![true, false]);

    terminal.feed(b"\x1b[?1049h");
    terminal.feed_str("ALT");
    terminal.resize(4, 3);
    assert!(terminal.screen().alt_active());
    assert_eq!(row_text(&terminal, 0), "ALT");
    assert_eq!(wrap_flags(&terminal), vec![false, false, false]);

    terminal.feed(b"\x1b[?1049l");
    assert!(!terminal.screen().alt_active());
    assert_eq!(row_text(&terminal, 0), "abcd");
    assert_eq!(row_text(&terminal, 1), "efgh");
    assert_eq!(row_text(&terminal, 2), "");
    assert_eq!(wrap_flags(&terminal), vec![true, false, false]);
    assert_eq!(terminal.screen().scrollback_len(), 0);
}

#[test]
fn soft_and_hard_reset_clear_wrap_flags_and_history() {
    let mut terminal = term(5, 2, 10);
    terminal.feed_str("abcdef");
    assert!(terminal.screen().row_wrapped(0));
    terminal.feed(b"\x1b[!p");
    assert_eq!(wrap_flags(&terminal), vec![false, false]);

    terminal.feed(b"\x1b[2J\x1b[Habcdef");
    assert!(terminal.screen().row_wrapped(0));
    terminal.feed(b"\r\n");
    assert!(terminal.screen().scrollback_len() > 0);
    terminal.feed(b"\x1bc");
    assert_eq!(wrap_flags(&terminal), vec![false, false]);
    assert_eq!(terminal.screen().scrollback_len(), 0);
    assert_eq!(row_text(&terminal, 0), "");
}

#[test]
fn full_line_erases_reset_wrap_but_partial_erase_keeps_it() {
    let mut terminal = term(5, 2, 10);
    terminal.feed_str("abcdef");
    assert!(terminal.screen().row_wrapped(0));
    terminal.feed(b"\x1b[1;3H\x1b[K");
    assert!(terminal.screen().row_wrapped(0));
    terminal.feed(b"\x1b[1;1H\x1b[2K");
    assert!(!terminal.screen().row_wrapped(0));

    let mut ed0 = term(5, 2, 10);
    ed0.feed_str("abcdef");
    ed0.feed(b"\x1b[1;1H\x1b[J");
    assert!(!ed0.screen().row_wrapped(0));

    let mut ed1 = term(5, 2, 10);
    ed1.feed_str("abcdef");
    ed1.feed(b"\x1b[1;5H\x1b[1J");
    assert!(!ed1.screen().row_wrapped(0));
}

#[test]
fn scroll_down_breaks_wrap_link_at_region_bottom_and_cursor_clamps() {
    let mut terminal = term(5, 2, 10);
    terminal.feed_str("abcdef");
    assert_eq!(wrap_flags(&terminal), vec![true, false]);
    terminal.feed(b"\x1b[1;1H\x1bM");
    assert_eq!(row_text(&terminal, 0), "");
    assert_eq!(row_text(&terminal, 1), "abcde");
    assert_eq!(wrap_flags(&terminal), vec![false, false]);

    let mut clamped = term(4, 4, 10);
    clamped.feed(b"\x1b[4;4H");
    clamped.resize(2, 2);
    assert_eq!(clamped.screen().cursor(), CellPos::new(1, 0));
}

#[test]
fn pending_wrap_is_kept_when_shrunk_row_still_fills_the_width() {
    let mut terminal = term(6, 2, 10);
    terminal.feed_str("abcdef");
    terminal.resize(3, 3);
    assert_eq!(row_text(&terminal, 0), "abc");
    assert_eq!(row_text(&terminal, 1), "def");
    assert_eq!(wrap_flags(&terminal), vec![true, false, false]);
    assert_eq!(terminal.screen().cursor(), CellPos::new(1, 2));
    terminal.feed_str("g");
    assert_eq!(row_text(&terminal, 2), "g");
    assert_eq!(wrap_flags(&terminal), vec![true, true, false]);
    assert_eq!(terminal.screen().cursor(), CellPos::new(2, 1));
}

#[test]
fn horizontal_margin_wraps_set_flags_and_crop_resize_preserves_them() {
    let mut terminal = term(8, 3, 10);
    terminal.feed(b"\x1b[?69h\x1b[3;6s\x1b[1;3Habcdefgh");
    assert_eq!(row_text(&terminal, 0), "  abcd");
    assert_eq!(row_text(&terminal, 1), "  efgh");
    assert_eq!(wrap_flags(&terminal), vec![true, false, false]);

    terminal.resize(7, 3);
    assert_eq!(row_text(&terminal, 0), "  abcd");
    assert_eq!(wrap_flags(&terminal), vec![true, false, false]);
}
