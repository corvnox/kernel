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
