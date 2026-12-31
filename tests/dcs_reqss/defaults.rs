// SPDX-License-Identifier: GPL-3.0-or-later

//! DECRQSS default settings and non-query DCS/APC no-op tests.

use super::fixture::term;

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
