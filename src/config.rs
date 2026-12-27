// SPDX-License-Identifier: GPL-3.0-or-later

//! Kernel configuration and policy defaults.

use corvnox_vt::ParserLimits;

/// Maximum grid columns accepted from configuration (trusted-bound cap).
pub(crate) const MAX_COLS: usize = 4096;
/// Maximum grid rows accepted from configuration (trusted-bound cap).
pub(crate) const MAX_ROWS: usize = 2048;

/// Policy switches controlling optional protocol behaviour.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Policy {
    /// DECRQCRA screen checksum requests are disabled by default.
    pub decrqcra: bool,
    /// Maximum replies accepted per `Terminal::feed` call (burst amplification cap).
    pub max_replies_per_feed: usize,
    /// Forward bounded raw graphics payloads (OSC 1337, Sixel, Kitty APC).
    pub graphics: bool,
    /// Maximum bytes accepted for a single raw graphics payload.
    pub max_graphics_bytes: usize,
    /// Emit [`crate::CoreEvent::Scroll`] events for full-screen scrolls.
    pub scroll_events: bool,
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            decrqcra: false,
            max_replies_per_feed: 32,
            graphics: true,
            max_graphics_bytes: 8 * 1024 * 1024,
            scroll_events: false,
        }
    }
}

/// Configuration for a [`crate::Terminal`] instance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalConfig {
    /// Grid width in cells (minimum 1 at construction).
    pub cols: usize,
    /// Grid height in cells (minimum 1 at construction).
    pub rows: usize,
    /// Maximum scrollback lines stored for the primary screen.
    pub scrollback_lines: usize,
    /// Limits enforced by the streaming VT parser.
    pub parser_limits: ParserLimits,
    /// Protocol policy defaults.
    pub policy: Policy,
}

impl TerminalConfig {
    /// Creates a configuration with default limits and policy.
    #[must_use]
    pub fn new(cols: usize, rows: usize) -> Self {
        Self {
            cols,
            rows,
            scrollback_lines: crate::screen::DEFAULT_SCROLLBACK_LINES,
            parser_limits: ParserLimits::default(),
            policy: Policy::default(),
        }
    }
}

impl Default for TerminalConfig {
    fn default() -> Self {
        Self::new(80, 24)
    }
}

/// Optional initial colours for a terminal session.
///
/// Unspecified colours retain the standard kernel defaults.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TerminalColors {
    /// Default foreground colour.
    pub foreground: Option<corvnox_types::Rgb8>,
    /// Default background colour.
    pub background: Option<corvnox_types::Rgb8>,
    /// Default cursor colour.
    pub cursor: Option<corvnox_types::Rgb8>,
    /// Optional overrides for the 16 ANSI colours.
    pub ansi: [Option<corvnox_types::Rgb8>; 16],
}
