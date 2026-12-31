// SPDX-License-Identifier: GPL-3.0-or-later

//! DECRQCRA off/on snapshot test.

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_types::CellPos;

use crate::support::{ModeSnapshot, Snapshot, assert_chunk_invariant, snapshot};

#[test]
fn decrqcra_off_emits_nothing_and_on_negates_sum() {
    let off_config = TerminalConfig::new(8, 2);
    let off_stream = b"\x1b[1;31mA B\x1b[0m\x1b[1;1;1;1;1;1*y\x1b[0;0;0;0;0;0*y";
    assert_chunk_invariant(&off_config, off_stream);
    let mut off = Terminal::new(off_config);
    off.feed(off_stream);
    assert_eq!(
        snapshot(&mut off),
        Snapshot {
            cols: 8,
            rows: 2,
            lines: vec!["A B".into(), String::new()],
            cursor: CellPos::new(0, 3),
            modes: ModeSnapshot::default(),
            wrapped: vec![false, false],
            scrollback_len: 0,
            events: vec![],
            replies: vec![],
        }
    );

    let mut on_config = TerminalConfig::new(4, 1);
    on_config.policy.decrqcra = true;
    let on_stream = b"AB\x1b[42;0;0;0;0;0*y";
    assert_chunk_invariant(&on_config, on_stream);
    let mut on = Terminal::new(on_config);
    on.feed(on_stream);
    assert_eq!(
        snapshot(&mut on),
        Snapshot {
            cols: 4,
            rows: 1,
            lines: vec!["AB".into()],
            cursor: CellPos::new(0, 2),
            modes: ModeSnapshot::default(),
            wrapped: vec![false],
            scrollback_len: 0,
            events: vec![],
            replies: vec![b"\x1bP42!~FF7D\x1b\\".to_vec()],
        }
    );
}
