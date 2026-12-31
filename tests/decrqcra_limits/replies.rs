// SPDX-License-Identifier: GPL-3.0-or-later

//! DECRQCRA reply ID and checksum formatting tests.

use corvnox_kernel::{Terminal, TerminalConfig};

use super::fixture::{enabled, query};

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
