// SPDX-License-Identifier: GPL-3.0-or-later

//! DECRQSS terminal and stream-equivalence fixtures.

use corvnox_kernel::{Terminal, TerminalConfig};

pub(super) fn term(cols: usize, rows: usize) -> Terminal {
    Terminal::new(TerminalConfig::new(cols, rows))
}

pub(super) fn reqss_after(prefix: &[u8]) -> Vec<u8> {
    let mut terminal = term(8, 5);
    terminal.feed(prefix);
    terminal.feed(b"\x1bP$qm\x1b\\");
    let replies = terminal.take_replies();
    assert_eq!(replies.len(), 1);
    replies.into_iter().next().unwrap_or_default()
}

pub(super) fn check_stream(stream: &[u8]) {
    let mut whole = term(8, 5);
    whole.feed(stream);
    let expected_rows: Vec<String> = (0..whole.screen().size().rows)
        .map(|row| whole.screen().row_text(row))
        .collect();
    let expected_cursor = whole.screen().cursor();
    let expected_modes = whole.modes().clone();
    let expected_events = whole.take_events();
    let expected_replies = whole.take_replies();
    for chunk in 1..=stream.len() {
        let mut split = term(8, 5);
        for part in stream.chunks(chunk) {
            split.feed(part);
        }
        let rows: Vec<String> = (0..split.screen().size().rows)
            .map(|row| split.screen().row_text(row))
            .collect();
        assert_eq!(rows, expected_rows, "rows chunk {chunk}");
        assert_eq!(
            split.screen().cursor(),
            expected_cursor,
            "cursor chunk {chunk}"
        );
        assert_eq!(split.modes(), &expected_modes, "modes chunk {chunk}");
        assert_eq!(split.take_events(), expected_events, "events chunk {chunk}");
        assert_eq!(
            split.take_replies(),
            expected_replies,
            "replies chunk {chunk}"
        );
    }
}
