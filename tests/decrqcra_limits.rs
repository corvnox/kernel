// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::{Terminal, TerminalConfig};

fn enabled(cols: usize, rows: usize) -> Terminal {
    let mut config = TerminalConfig::new(cols, rows);
    config.policy.decrqcra = true;
    Terminal::new(config)
}

fn query(terminal: &mut Terminal, sequence: &[u8]) -> Vec<Vec<u8>> {
    terminal.feed(sequence);
    terminal.take_replies()
}

fn burst(count: usize) -> Vec<u8> {
    b"\x1b[1*y".repeat(count)
}

#[test]
fn reply_id_echoes_decimal_and_clamps_to_u16() {
    let mut config = TerminalConfig::new(4, 1);
    config.policy.decrqcra = true;
    config.parser_limits.max_param_value = 1_000_000;
    let mut terminal = Terminal::new(config);
    let replies = query(
        &mut terminal,
        b"\x1b[0;0;0;0;0;0*y\x1b[42;0;0;0;0;0*y\x1b[65535;0;0;0;0;0*y\
          \x1b[65536;0;0;0;0;0*y\x1b[70000;0;0;0;0;0*y",
    );
    assert_eq!(
        replies,
        vec![
            b"\x1bP0!~0000\x1b\\".to_vec(),
            b"\x1bP42!~0000\x1b\\".to_vec(),
            b"\x1bP65535!~0000\x1b\\".to_vec(),
            b"\x1bP65535!~0000\x1b\\".to_vec(),
            b"\x1bP65535!~0000\x1b\\".to_vec(),
        ]
    );
}

#[test]
fn checksum_is_zero_padded_uppercase_hex_and_wraps_u16() {
    let mut terminal = enabled(256, 1);
    terminal.feed(b"\x1b[1;4;7;8m");
    let mut body = vec![b'H'; 255];
    body.extend_from_slice(b"\x1b[0;1mf");
    terminal.feed(&body);
    assert_eq!(
        query(&mut terminal, b"\x1b[7;0;0;0;0;0*y"),
        vec![b"\x1bP7!~001A\x1b\\".to_vec()]
    );
}

#[test]
fn per_feed_budget_and_reply_queue_are_bounded() {
    let requests = burst(100);
    let mut terminal = enabled(8, 2);
    terminal.feed(&requests);
    let first = terminal.take_replies();
    assert_eq!(first.len(), 32);
    assert!(
        first
            .iter()
            .all(|reply| reply.as_slice() == b"\x1bP1!~0000\x1b\\")
    );
    terminal.feed(&requests);
    assert_eq!(terminal.take_replies().len(), 32);

    let mut configured = TerminalConfig::new(8, 2);
    configured.policy.decrqcra = true;
    configured.policy.max_replies_per_feed = 5;
    let mut terminal = Terminal::new(configured);
    terminal.feed(&requests);
    assert_eq!(terminal.take_replies().len(), 5);

    let mut queued = enabled(8, 2);
    for _ in 0..3 {
        queued.feed(&requests);
    }
    assert_eq!(queued.take_replies().len(), 64);
}

#[test]
fn byte_chunking_is_invariant() {
    let stream = b"\x1b[1;1H\x1b[1mA\x1b[0m \x1b[9;0;1;1;1;3*y\
                   \x1b[2;1H\x1b[3m \x1b[0m\x1b[9;0;0;0;0;0*y";
    let mut whole = enabled(4, 2);
    whole.feed(stream);
    let expected_replies = whole.take_replies();
    assert_eq!(
        expected_replies,
        vec![
            b"\x1bP9!~FF3F\x1b\\".to_vec(),
            b"\x1bP9!~FF1F\x1b\\".to_vec(),
        ]
    );
    let expected_events = whole.take_events();

    for chunk in 1..stream.len() {
        let mut split = enabled(4, 2);
        for part in stream.chunks(chunk) {
            split.feed(part);
        }
        assert_eq!(split.take_events(), expected_events, "events chunk {chunk}");
        assert_eq!(
            split.take_replies(),
            expected_replies,
            "replies chunk {chunk}"
        );
    }
}

#[test]
fn malformed_private_intermediate_and_old_sequences_are_ignored() {
    let mut terminal = enabled(4, 2);
    let replies = query(
        &mut terminal,
        b"\x1b[*y\x1b[1*y\x1b[;;;*y\x1b[1:2;0;1;1;1;1*y\x1b[7;0;1;1;1;1*y\
          \x1b[1;1;1;1;1;1$y\x1b[1;1;1;1;1;1#y\x1b[?1*y\x1b[>1*y\
          \x1b[1;1;1;1;1;1**y\x1b[1;1;1;1;1;1 y",
    );
    assert_eq!(
        replies,
        vec![
            b"\x1bP0!~0000\x1b\\".to_vec(),
            b"\x1bP1!~0000\x1b\\".to_vec(),
            b"\x1bP0!~0000\x1b\\".to_vec(),
            b"\x1bP1!~0000\x1b\\".to_vec(),
            b"\x1bP7!~0000\x1b\\".to_vec(),
        ]
    );
}
