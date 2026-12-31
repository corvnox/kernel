// SPDX-License-Identifier: GPL-3.0-or-later

//! Whole-vs-chunked feed equivalence assertions.

use corvnox_kernel::{Terminal, TerminalConfig};

use super::snapshot::snapshot;

/// Feeds `stream` whole and at every chunk size `1..=len`, comparing snapshots.
pub fn assert_chunk_invariant(config: &TerminalConfig, stream: &[u8]) {
    assert_chunk_invariant_with(config, stream, &|_| {});
}

/// Like [`assert_chunk_invariant`] with a post-feed action (e.g. resize).
pub fn assert_chunk_invariant_with<F: Fn(&mut Terminal)>(
    config: &TerminalConfig,
    stream: &[u8],
    after: &F,
) {
    let mut whole = Terminal::new(config.clone());
    whole.feed(stream);
    after(&mut whole);
    let expected = snapshot(&mut whole);
    for chunk in 1..=stream.len() {
        let mut split = Terminal::new(config.clone());
        for part in stream.chunks(chunk) {
            split.feed(part);
        }
        after(&mut split);
        assert_eq!(snapshot(&mut split), expected, "chunk size {chunk}");
    }
}
