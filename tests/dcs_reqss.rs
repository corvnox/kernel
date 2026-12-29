// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::{Terminal, TerminalConfig};

fn term(cols: usize, rows: usize) -> Terminal {
    Terminal::new(TerminalConfig::new(cols, rows))
}

fn reqss_after(prefix: &[u8]) -> Vec<u8> {
    let mut terminal = term(8, 5);
    terminal.feed(prefix);
    terminal.feed(b"\x1bP$qm\x1b\\");
    let replies = terminal.take_replies();
    assert_eq!(replies.len(), 1);
    replies.into_iter().next().unwrap_or_default()
}

fn check_stream(stream: &[u8]) {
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

#[test]
fn decrqss_default_settings_and_unknown() {
    let mut terminal = term(8, 5);
    terminal.feed(
        b"\x1bP$qm\x1b\\\x1bP$qr\x1b\\\x1bP$q q\x1b\\\x1bP$qs\x1b\\\x1bP$qx\x1b\\\x1bP$q\x1b\\",
    );
    let replies = terminal.take_replies();
    assert_eq!(replies.len(), 6);
    assert_eq!(replies[0], b"\x1bP1$r0m\x1b\\");
    assert_eq!(replies[1], b"\x1bP1$r1;5r\x1b\\");
    assert_eq!(replies[2], b"\x1bP1$r0 q\x1b\\");
    assert_eq!(replies[3], b"\x1bP0$r\x1b\\");
    assert_eq!(replies[4], b"\x1bP0$r\x1b\\");
    assert_eq!(replies[5], b"\x1bP0$r\x1b\\");
    assert!(terminal.take_events().is_empty());
}

#[test]
fn decrqss_sgr_serialization_is_canonical() {
    assert_eq!(
        reqss_after(b"\x1b[1;2;3;4:3;5;7;8;9;53;31;42;58:5:200m"),
        b"\x1bP1$r1;2;3;4:3;5;7;8;9;53;31;42;58:5:200m\x1b\\".to_vec()
    );
    assert_eq!(
        reqss_after(b"\x1b[0;4:5;38;2;10;20;30;48;2;1;2;3;58;2;4;5;6m"),
        b"\x1bP1$r4:5;38:2::10:20:30;48:2::1:2:3;58:2::4:5:6m\x1b\\".to_vec()
    );
    assert_eq!(
        reqss_after(b"\x1b[0;32;101m"),
        b"\x1bP1$r32;101m\x1b\\".to_vec()
    );
    assert_eq!(
        reqss_after(b"\x1b[0;38:5:200;48:5:17m"),
        b"\x1bP1$r38:5:200;48:5:17m\x1b\\".to_vec()
    );
}

#[test]
fn decrqss_underline_styles_serialize() {
    for style in 1..=5u8 {
        let mut terminal = term(8, 2);
        let sequence = format!("\x1b[0;4:{style}m\x1bP$qm\x1b\\");
        terminal.feed(sequence.as_bytes());
        let replies = terminal.take_replies();
        assert_eq!(
            replies,
            vec![format!("\x1bP1$r4:{style}m\x1b\\").into_bytes()]
        );
    }
}

#[test]
fn decrqss_margins_and_cursor_style() {
    let mut terminal = term(8, 6);
    terminal.feed(b"\x1b[2;4r");
    terminal.feed(b"\x1bP$qr\x1b\\");
    assert_eq!(
        terminal.take_replies(),
        vec![b"\x1bP1$r2;4r\x1b\\".to_vec()]
    );

    terminal.feed(b"\x1b[5 q");
    terminal.feed(b"\x1bP$q q\x1b\\");
    terminal.feed(b"\x1b[3 q");
    terminal.feed(b"\x1bP$q q\x1b\\");
    assert_eq!(
        terminal.take_replies(),
        vec![b"\x1bP1$r5 q\x1b\\".to_vec(), b"\x1bP1$r3 q\x1b\\".to_vec()]
    );

    terminal.feed(b"\x1b[?69h\x1b[2;6s\x1bP$qs\x1b\\");
    assert_eq!(
        terminal.take_replies(),
        vec![b"\x1bP1$r2;6s\x1b\\".to_vec()]
    );
    terminal.feed(b"\x1b[?69l\x1bP$qs\x1b\\");
    assert_eq!(terminal.take_replies(), vec![b"\x1bP0$r\x1b\\".to_vec()]);
}

#[test]
fn non_query_dcs_and_apc_remain_noops() {
    let mut terminal = term(8, 2);
    terminal.feed(b"\x1bP?qAAAA\x1b\\");
    terminal.feed(b"\x1bP?1;2pXYZ\x1b\\");
    terminal.feed(b"\x1bP0$qm\x1b\\");
    terminal.feed(b"\x1bP?$qm\x1b\\");
    terminal.feed(b"\x1bP0+q5463\x1b\\");
    terminal.feed(b"\x1b_APC\x1b\\");
    assert!(terminal.take_replies().is_empty());
    assert!(terminal.take_events().is_empty());
    assert_eq!(terminal.screen().row_text(0).trim_end(), "");
}

#[test]
fn dcs_queries_are_chunk_boundary_independent() {
    check_stream(b"\x1bP+q544E;436F;5463\x1b\\");
    check_stream(b"\x1bP+q544E;ZZ\x1b\\");
    check_stream(b"\x1bP+q\x1b\\");
    check_stream(b"\x1b[1;31;4:2m\x1bP$qm\x1b\\\x1bP$qr\x1b\\\x1bP$q q\x1b\\\x1bP$qs\x1b\\");
    check_stream(b"\x1b[2;4r\x1bP$qr\x1b\\");
    check_stream(b"\x1b[?69h\x1b[2;5s\x1bP$qs\x1b\\\x1b[?69l\x1bP$qs\x1b\\");
}
