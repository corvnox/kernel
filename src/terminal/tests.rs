// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal facade tests for personalised initial colours.

use corvnox_types::Rgb8;

use crate::config::{TerminalColors, TerminalConfig};
use crate::terminal::Terminal;

#[test]
fn custom_colors_survive_full_reset() {
    let fg = Rgb8::new(228, 226, 240);
    let bg = Rgb8::new(21, 21, 33);
    let cursor = Rgb8::new(196, 167, 231);

    let mut terminal = Terminal::with_colors(
        TerminalConfig::new(80, 24),
        TerminalColors {
            foreground: Some(fg),
            background: Some(bg),
            cursor: Some(cursor),
            ..TerminalColors::default()
        },
    );

    terminal.feed(b"\x1b]11;#112233\x07");
    terminal.feed(b"\x1bc");

    assert_eq!(terminal.screen().default_fg(), fg);
    assert_eq!(terminal.screen().default_bg(), bg);
    assert_eq!(terminal.screen().cursor_color(), cursor);
}

#[test]
fn custom_background_and_osc_reset() {
    let background = Rgb8::new(21, 21, 33);

    let mut terminal = Terminal::with_colors(
        TerminalConfig::new(80, 24),
        TerminalColors {
            background: Some(background),
            ..TerminalColors::default()
        },
    );

    assert_eq!(terminal.screen().default_bg(), background);

    terminal.feed(b"\x1b]11;#112233\x07");
    assert_eq!(terminal.screen().default_bg(), Rgb8::new(17, 34, 51));

    terminal.feed(b"\x1b]111\x07");
    assert_eq!(terminal.screen().default_bg(), background);
}
