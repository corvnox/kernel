// SPDX-License-Identifier: GPL-3.0-or-later

//! Public terminal facade wiring a streaming parser to the kernel engine.

use alloc::vec::Vec;

use corvnox_vt::Parser;

use crate::config::{MAX_COLS, MAX_ROWS, TerminalColors, TerminalConfig};
use crate::engine::Engine;
use crate::events::CoreEvent;
use crate::screen::{Modes, Screen};

/// Headless terminal kernel: feed bytes, inspect the screen and drain events/replies.
pub struct Terminal {
    parser: Parser,
    engine: Engine,
}

impl Terminal {
    /// Creates a terminal with the configured dimensions and limits.
    #[must_use]
    pub fn new(mut config: TerminalConfig) -> Self {
        config.cols = config.cols.clamp(1, MAX_COLS);
        config.rows = config.rows.clamp(1, MAX_ROWS);
        let parser = Parser::new(config.parser_limits);
        Self {
            parser,
            engine: Engine::new(config),
        }
    }

    /// Creates a terminal with personalised initial colours.
    #[must_use]
    pub fn with_colors(config: TerminalConfig, colors: TerminalColors) -> Self {
        let mut terminal = Self::new(config);
        terminal.engine.screen.set_initial_colors(colors);
        terminal
    }

    /// Feeds raw terminal output bytes into the parser.
    pub fn feed(&mut self, bytes: &[u8]) {
        self.engine.begin_feed();
        self.parser.advance(&mut self.engine, bytes);
    }

    /// Feeds a UTF-8 string into the parser.
    pub fn feed_str(&mut self, text: &str) {
        self.feed(text.as_bytes());
    }

    /// Returns the current screen state.
    #[must_use]
    pub fn screen(&self) -> &Screen {
        &self.engine.screen
    }

    /// Returns the current input/display modes.
    #[must_use]
    pub fn modes(&self) -> &Modes {
        &self.engine.screen.modes
    }

    /// Drains queued kernel events.
    pub fn take_events(&mut self) -> Vec<CoreEvent> {
        self.engine.take_events()
    }

    /// Drains queued protocol replies (to be written to PTY input by a host).
    pub fn take_replies(&mut self) -> Vec<Vec<u8>> {
        self.engine.take_replies()
    }

    /// Resizes the screen, preserving the top-left region and clamping the cursor.
    pub fn resize(&mut self, cols: usize, rows: usize) {
        self.engine
            .screen
            .resize(cols.clamp(1, MAX_COLS), rows.clamp(1, MAX_ROWS));
    }
}

#[cfg(test)]
mod theme_tests {
    use super::*;
    use crate::config::TerminalColors;
    use corvnox_types::Rgb8;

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
}
