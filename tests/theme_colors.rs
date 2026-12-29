// SPDX-License-Identifier: GPL-3.0-or-later

//! Public API tests for configurable initial terminal colours.

use corvnox_kernel::{Terminal, TerminalColors, TerminalConfig};
use corvnox_types::Rgb8;

#[test]
fn custom_ansi_preserves_other_colors() {
    let custom = Rgb8::new(138, 169, 255);
    let default = Terminal::new(TerminalConfig::new(2, 1));
    let terminal = Terminal::with_colors(
        TerminalConfig::new(2, 1),
        TerminalColors {
            ansi: [Some(custom); 16],
            ..TerminalColors::default()
        },
    );

    for index in 0..16 {
        assert_eq!(terminal.screen().palette_color(index), custom);
    }
    for index in 16..=255 {
        assert_eq!(
            terminal.screen().palette_color(index),
            default.screen().palette_color(index)
        );
    }
}

#[test]
fn configured_ansi_survives_resets() {
    let blue = Rgb8::new(138, 169, 255);
    let temporary = Rgb8::new(255, 0, 0);
    let mut terminal = Terminal::with_colors(
        TerminalConfig::new(2, 1),
        TerminalColors {
            ansi: core::array::from_fn(|index| (index == 4).then_some(blue)),
            ..TerminalColors::default()
        },
    );

    terminal.feed(b"\x1b]4;4;#ff0000\x07");
    assert_eq!(terminal.screen().palette_color(4), temporary);
    terminal.feed(b"\x1b]104;4\x07");
    assert_eq!(terminal.screen().palette_color(4), blue);

    terminal.feed(b"\x1b]4;4;#ff0000\x07");
    terminal.feed(b"\x1b]104\x07");
    assert_eq!(terminal.screen().palette_color(4), blue);

    terminal.feed(b"\x1b]4;4;#ff0000\x07");
    terminal.feed(b"\x1bc");
    assert_eq!(terminal.screen().palette_color(4), blue);
}
