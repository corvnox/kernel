// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::{Terminal, TerminalConfig};

fn make() -> Terminal {
    Terminal::new(TerminalConfig::new(8, 3))
}

fn snapshot(terminal: &Terminal) -> Vec<String> {
    let rows = terminal.screen().size().rows;
    (0..rows)
        .map(|row| terminal.screen().row_text(row))
        .collect()
}

fn feed_in_chunks(terminal: &mut Terminal, bytes: &[u8], chunk: usize) {
    for part in bytes.chunks(chunk.max(1)) {
        terminal.feed(part);
    }
}

fn check_stream(stream: &[u8]) {
    let mut whole = make();
    whole.feed(stream);
    let expected_screen = snapshot(&whole);
    let expected_events = whole.take_events();
    let expected_replies = whole.take_replies();
    for chunk in 1..=stream.len() {
        let mut split = make();
        feed_in_chunks(&mut split, stream, chunk);
        assert_eq!(snapshot(&split), expected_screen, "screen chunk {chunk}");
        assert_eq!(split.take_events(), expected_events, "events chunk {chunk}");
        assert_eq!(
            split.take_replies(),
            expected_replies,
            "replies chunk {chunk}"
        );
    }
}

#[test]
fn mixed_stream_is_chunk_boundary_independent() {
    check_stream(b"ab\x1b[31mCD\xe4\xb8\xad\xe6\x96\x87\x1b]0;title\x07\r\nline2\x1b[2;3HZ");
    check_stream(b"x\x08y\x07\x1b[?25l\x1b[?2004hhello\r\nworld\x1b[2;3H\x1b[K\x1b[?25h");
    check_stream(b"\x1b[1;1H\x1b[31mA\x1b[0m\xc3\xa9\xe4\xb8\xad\x1b]9;4;1;50\x07");
}

#[test]
fn invalid_utf8_and_pending_sequence_before_escape() {
    let mut terminal = make();
    terminal.feed(b"a\xffb");
    assert!(terminal.screen().row_text(0).starts_with("a\u{FFFD}b"));

    let mut pending = make();
    pending.feed(b"\xe4\xb8");
    pending.feed(b"\x1b[31mX");
    assert!(pending.screen().row_text(0).starts_with('\u{FFFD}'));
    let attrs = pending
        .screen()
        .cell(corvnox_types::CellPos::new(0, 1))
        .expect("cell")
        .attrs();
    assert_eq!(attrs.fg, corvnox_types::ColorSpec::Indexed(1));
}
