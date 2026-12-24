// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::{CoreEvent, Terminal, TerminalConfig};

#[test]
fn event_and_reply_queues_are_bounded() {
    let mut terminal = Terminal::new(TerminalConfig::new(8, 2));
    for _ in 0..300 {
        terminal.feed(b"\x07");
    }
    let events = terminal.take_events();
    assert_eq!(events.len(), 256);
    assert!(events.iter().all(|event| matches!(event, CoreEvent::Bell)));

    for _ in 0..100 {
        terminal.feed(b"\x1b[c");
    }
    let replies = terminal.take_replies();
    assert_eq!(replies.len(), 64);
    assert!(replies.iter().all(|reply| reply == b"\x1b[?1;2c"));
}

#[test]
fn oversized_osc_payload_is_discarded() {
    let mut config = TerminalConfig::new(8, 2);
    config.parser_limits.max_osc_bytes = 16;
    let mut terminal = Terminal::new(config);
    terminal.feed(b"\x1b]52;c;QUFBQUFBQUFBQUFBQUFBQUFBQUFB\x07");
    assert!(terminal.take_events().is_empty());
}

#[test]
fn osc_clipboard_is_only_an_event() {
    let mut terminal = Terminal::new(TerminalConfig::new(8, 2));
    terminal.feed(b"\x1b]52;c;c2VjcmV0\x07");
    let events = terminal.take_events();
    assert_eq!(events.len(), 1);
    assert!(matches!(
        &events[0],
        CoreEvent::ClipboardWrite {
            selection: b'c',
            ..
        }
    ));
}

#[test]
fn reply_bursts_are_capped_per_feed_and_per_sequence() {
    let mut terminal = Terminal::new(TerminalConfig::new(8, 2));
    let mut burst = Vec::new();
    for _ in 0..100 {
        burst.extend_from_slice(b"\x1b[c");
    }
    terminal.feed(&burst);
    let replies = terminal.take_replies();
    assert!(replies.len() <= 32);

    terminal.feed(b"\x1b[?7;6;7;6;7;6;7;6;7;6;7;6$p");
    let replies = terminal.take_replies();
    assert_eq!(replies.len(), 8);
}
