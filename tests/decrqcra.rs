// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::{Terminal, TerminalConfig};

fn term(cols: usize, rows: usize) -> Terminal {
    Terminal::new(TerminalConfig::new(cols, rows))
}

fn enabled(cols: usize, rows: usize) -> Terminal {
    let mut config = TerminalConfig::new(cols, rows);
    config.policy.decrqcra = true;
    Terminal::new(config)
}

fn query(terminal: &mut Terminal, sequence: &[u8]) -> Vec<Vec<u8>> {
    terminal.feed(sequence);
    terminal.take_replies()
}

#[test]
fn policy_off_emits_nothing_even_for_valid_requests() {
    let mut terminal = term(6, 2);
    terminal.feed(b"\x1b[1mA B\x1b[0m");
    assert!(query(&mut terminal, b"\x1b[1;1;1;1;1;1*y").is_empty());
    assert!(query(&mut terminal, b"\x1b[0;0;0;0;0;0*y").is_empty());
    assert!(query(&mut terminal, b"\x1b[1*y").is_empty());
    assert!(query(&mut terminal, b"\x1b[1;1;1;1;1;1$y").is_empty());
    assert!(terminal.take_events().is_empty());
}

#[test]
fn policy_on_basic_ascii_and_reply_format() {
    let mut terminal = enabled(4, 1);
    terminal.feed_str("AB");
    assert_eq!(
        query(&mut terminal, b"\x1b[0;0;0;0;0;0*y"),
        vec![b"\x1bP0!~FF7D\x1b\\".to_vec()]
    );
    assert_eq!(
        query(&mut terminal, b"\x1b[42;0;1;1;1;2*y"),
        vec![b"\x1bP42!~FF7D\x1b\\".to_vec()]
    );
    assert!(terminal.take_events().is_empty());
}

#[test]
fn empty_and_inverted_rectangles_reply_zero() {
    let mut terminal = enabled(5, 3);
    terminal.feed_str("abc");
    assert_eq!(
        query(&mut terminal, b"\x1b[1;0;5;1;2;5*y"),
        vec![b"\x1bP1!~0000\x1b\\".to_vec()]
    );
    assert_eq!(
        query(&mut terminal, b"\x1b[2;0;1;4;3;2*y"),
        vec![b"\x1bP2!~0000\x1b\\".to_vec()]
    );
}

#[test]
fn attribute_weights_are_added_and_sum_is_negated() {
    let mut terminal = enabled(6, 1);
    terminal.feed(b"\x1b[0mA\x1b[0;1mA\x1b[0;5mA\x1b[0;7mA\x1b[0;4mA\x1b[0;8mA\x1b[0m");
    let queries = b"\x1b[1;0;1;1;1;1*y\x1b[2;0;1;2;1;2*y\x1b[3;0;1;3;1;3*y\
                    \x1b[4;0;1;4;1;4*y\x1b[5;0;1;5;1;5*y\x1b[6;0;1;6;1;6*y";
    assert_eq!(
        query(&mut terminal, queries),
        vec![
            b"\x1bP1!~FFBF\x1b\\".to_vec(),
            b"\x1bP2!~FF3F\x1b\\".to_vec(),
            b"\x1bP3!~FF7F\x1b\\".to_vec(),
            b"\x1bP4!~FF9F\x1b\\".to_vec(),
            b"\x1bP5!~FFAF\x1b\\".to_vec(),
            b"\x1bP6!~FFB7\x1b\\".to_vec(),
        ]
    );

    let mut combined = enabled(2, 1);
    combined.feed(b"\x1b[0;1;4;5;7;8mA\x1b[0m");
    assert_eq!(
        query(&mut combined, b"\x1b[1;0;0;0;0;0*y"),
        vec![b"\x1bP1!~FEC7\x1b\\".to_vec()]
    );
}

#[test]
fn extended_attributes_keep_written_spaces() {
    for (sgr, expected) in [
        ("2m", b"\x1bP1!~FF9F\x1b\\".as_slice()),
        ("3m", b"\x1bP1!~FF9F\x1b\\".as_slice()),
        ("9m", b"\x1bP1!~FF9F\x1b\\".as_slice()),
        ("4:2m", b"\x1bP1!~FF8F\x1b\\".as_slice()),
    ] {
        let mut terminal = enabled(3, 1);
        terminal.feed(b"A\x1b[0;");
        terminal.feed(sgr.as_bytes());
        terminal.feed(b" \x1b[0m");
        assert_eq!(
            query(&mut terminal, b"\x1b[1;0;0;0;0;0*y"),
            vec![expected.to_vec()]
        );
    }

    let mut plain = enabled(3, 1);
    plain.feed(b"A ");
    assert_eq!(
        query(&mut plain, b"\x1b[1;0;0;0;0;0*y"),
        vec![b"\x1bP1!~FFBF\x1b\\".to_vec()]
    );
}

#[test]
fn first_space_exemption_survives_undrawn_and_clears_after_row() {
    let mut terminal = enabled(6, 3);
    terminal.feed(b"\x1b[1;2H  \x1b[2;1H \x1b[3;1H ");
    assert_eq!(
        query(&mut terminal, b"\x1b[9;0;0;0;0;0*y"),
        vec![b"\x1bP9!~FFE0\x1b\\".to_vec()]
    );
}

#[test]
fn undrawn_and_bce_erased_cells_are_skipped() {
    let mut terminal = enabled(4, 2);
    terminal.feed(b"\x1b[1;44m\x1b[2J\x1b[0m");
    assert_eq!(
        query(&mut terminal, b"\x1b[0;0;0;0;0;0*y"),
        vec![b"\x1bP0!~0000\x1b\\".to_vec()]
    );
    terminal.feed(b"\x1b[1;1HA\x1b[2K");
    assert_eq!(
        query(&mut terminal, b"\x1b[0;0;0;0;0;0*y"),
        vec![b"\x1bP0!~0000\x1b\\".to_vec()]
    );
}

#[test]
fn rectangle_bounds_select_only_the_requested_cells() {
    let mut terminal = enabled(5, 3);
    let cells = [
        (1, 1, 'z'),
        (1, 5, 'g'),
        (2, 2, 'a'),
        (2, 3, 'b'),
        (2, 4, 'c'),
        (2, 5, 'f'),
        (3, 1, 'h'),
        (3, 2, 'd'),
        (3, 4, 'e'),
    ];
    for (row, col, ch) in cells {
        terminal.feed(format!("\x1b[{row};{col}H{ch}").as_bytes());
    }
    assert_eq!(
        query(&mut terminal, b"\x1b[3;0;2;2;3;4*y"),
        vec![b"\x1bP3!~FE11\x1b\\".to_vec()]
    );
}
