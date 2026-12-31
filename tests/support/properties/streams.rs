// SPDX-License-Identifier: GPL-3.0-or-later

//! Stream generation, chunked feeding and invariant assertions.

use corvnox_kernel::{Terminal, TerminalConfig};

use crate::support::golden::assert_wide_invariants;

use super::rng::Rng;
use super::tokens::TOKENS;

/// Builds a pseudo-random stream mixing text, controls, escapes and UTF-8.
pub fn random_stream(seed: u64, len: usize) -> Vec<u8> {
    let mut rng = Rng::new(seed);
    let mut out = Vec::with_capacity(len);
    while out.len() < len {
        if rng.below(8) == 0 {
            out.push(rng.byte());
        } else {
            let token = TOKENS.get(rng.below(TOKENS.len())).copied().unwrap_or(b"x");
            out.extend_from_slice(token);
        }
    }
    out.truncate(len);
    out
}

/// Feeds `stream` using pseudo-random chunk sizes of 1..=7 bytes.
pub fn feed_random_chunks(terminal: &mut Terminal, stream: &[u8], seed: u64) {
    let mut rng = Rng::new(seed);
    let mut index = 0;
    while index < stream.len() {
        let size = 1 + rng.below(7);
        let end = index.saturating_add(size).min(stream.len());
        if let Some(chunk) = stream.get(index..end) {
            terminal.feed(chunk);
        }
        index = end;
    }
}

/// Asserts cursor bounds, scrollback bound and wide-cell pairing.
pub fn assert_invariants(terminal: &Terminal, scrollback_max: usize) {
    let screen = terminal.screen();
    let size = screen.size();
    assert!(size.cols >= 1 && size.rows >= 1);
    let cursor = screen.cursor();
    assert!(
        cursor.row < size.rows,
        "cursor row {} >= {}",
        cursor.row,
        size.rows
    );
    assert!(
        cursor.col < size.cols,
        "cursor col {} >= {}",
        cursor.col,
        size.cols
    );
    assert!(screen.scrollback_len() <= scrollback_max);
    assert_wide_invariants(terminal);
}

/// Convenience constructor used by tests that only vary policy.
pub fn with_scrollback(cols: usize, rows: usize, scrollback: usize) -> TerminalConfig {
    let mut config = TerminalConfig::new(cols, rows);
    config.scrollback_lines = scrollback;
    config
}
