// SPDX-License-Identifier: GPL-3.0-or-later

//! Chunk-boundary invariance and aborted graphics capture tests.

use super::fixtures::{snapshot, term};

#[test]
fn graphics_events_are_chunk_boundary_independent() {
    let stream = concat!(
        "x\x1b]1337;File=inline=1:QUJD\x1b\\",
        "\x1b[2;3H\x1bP0;1;0q\"1;1;2;2~~\x1b\\",
        "\x1b[3;4H\x1b_Gi=1;AAAA\x1b\\",
        "\x1bP+q544E\x1b\\",
        "\x1bP$qm\x1b\\",
    )
    .as_bytes();

    let mut whole = term(12, 4);
    whole.feed(stream);
    let expected = snapshot(&mut whole);
    assert_eq!(expected.2.len(), 3);
    assert_eq!(expected.3.len(), 2);

    for chunk in 1..=stream.len() {
        let mut split = term(12, 4);
        for part in stream.chunks(chunk) {
            split.feed(part);
        }
        assert_eq!(snapshot(&mut split), expected, "chunk size {chunk}");
    }
}

#[test]
fn aborted_apc_and_dcs_emit_no_graphics_events() {
    let mut terminal = term(8, 2);
    terminal.feed(b"\x1bPqAAAA\x18");
    terminal.feed(b"\x1bP1;2qBBBB\x1b7");
    terminal.feed(b"\x1b_GAH4AAAA\x18");
    terminal.feed(b"\x1b_Gi=1;AAAA\x1b[1;1H");
    assert!(terminal.take_events().is_empty());
    assert!(terminal.take_replies().is_empty());

    let mut open_dcs = term(8, 2);
    open_dcs.feed(b"\x1bPqAAAA");
    assert!(open_dcs.take_events().is_empty());
    open_dcs.feed(b"\x18");
    assert!(open_dcs.take_events().is_empty());

    let mut open_apc = term(8, 2);
    open_apc.feed(b"\x1b_Gi=1;AAAA");
    assert!(open_apc.take_events().is_empty());
    open_apc.feed(b"\x18");
    assert!(open_apc.take_events().is_empty());
}
