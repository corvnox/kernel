// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::{Terminal, TerminalConfig};

fn state(terminal: &Terminal) -> (Vec<String>, usize) {
    let rows = terminal.screen().size().rows;
    let rows = (0..rows)
        .map(|row| terminal.screen().row_text(row))
        .collect();
    (rows, terminal.screen().scrollback_len())
}

#[test]
fn pseudo_random_bytes_do_not_panic_or_diverge_across_chunks() {
    let mut seed = 0x9e37_79b9_u64;
    for _ in 0..60 {
        let mut bytes = Vec::with_capacity(96);
        for _ in 0..96 {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let value = u8::try_from((seed >> 32) & 0xFF).unwrap_or(0);
            bytes.push(value);
        }
        let mut whole = Terminal::new(TerminalConfig::new(8, 3));
        whole.feed(&bytes);
        let expected_state = state(&whole);
        let expected_events = whole.take_events();
        let expected_replies = whole.take_replies();

        let mut split = Terminal::new(TerminalConfig::new(8, 3));
        for chunk in bytes.chunks(3) {
            split.feed(chunk);
        }
        assert_eq!(state(&split), expected_state);
        assert_eq!(split.take_events(), expected_events);
        assert_eq!(split.take_replies(), expected_replies);
        assert!(expected_replies.len() <= 64);
    }
}
