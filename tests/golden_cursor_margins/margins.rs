// SPDX-License-Identifier: GPL-3.0-or-later

//! DECSLRM wrap and scroll snapshot test.

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_types::CellPos;

use crate::support::{ModeSnapshot, Snapshot, assert_chunk_invariant, snapshot};

#[test]
fn decslrm_wraps_and_scrolls_only_inside_horizontal_margins() {
    let config = TerminalConfig::new(6, 3);
    let stream = b"\x1b[?69h\x1b[2;5s\x1b[1;2Habcdefghijklm";
    assert_chunk_invariant(&config, stream);

    let mut terminal = Terminal::new(config);
    terminal.feed(stream);
    let modes = ModeSnapshot {
        left_right_margin: true,
        ..ModeSnapshot::default()
    };
    assert_eq!(
        snapshot(&mut terminal),
        Snapshot {
            cols: 6,
            rows: 3,
            lines: vec![" efgh".into(), " ijkl".into(), " m".into()],
            cursor: CellPos::new(2, 2),
            modes,
            wrapped: vec![true, true, false],
            scrollback_len: 0,
            events: vec![],
            replies: vec![],
        }
    );
}
