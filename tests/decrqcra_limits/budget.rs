// SPDX-License-Identifier: GPL-3.0-or-later

//! DECRQCRA reply budget and queue bound tests.

use corvnox_kernel::{Terminal, TerminalConfig};

use super::fixture::{burst, enabled};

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
