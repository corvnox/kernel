// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvnox_kernel::Terminal;
use corvnox_types::CellPos;

use support::{ModeSnapshot, Snapshot, assert_chunk_invariant, snapshot, with_scrollback};

fn expected(
    cols: usize,
    rows: usize,
    lines: &[&str],
    wrapped: &[bool],
    scrollback_len: usize,
) -> Snapshot {
    Snapshot {
        cols,
        rows,
        lines: lines.iter().map(|line| (*line).to_string()).collect(),
        cursor: CellPos::new(2, 2),
        modes: ModeSnapshot::default(),
        wrapped: wrapped.to_vec(),
        scrollback_len,
        events: vec![],
        replies: vec![],
    }
}

#[test]
fn shrink_and_grow_columns_reflows_wrapped_rows_scrollback_and_cursor() {
    let config = with_scrollback(5, 3, 10);
    let stream = b"abcdefghij\r\nkl";
    assert_chunk_invariant(&config, stream);

    let mut terminal = Terminal::new(config);
    terminal.feed(stream);
    assert_eq!(
        snapshot(&mut terminal),
        expected(5, 3, &["abcde", "fghij", "kl"], &[true, false, false], 0)
    );

    terminal.resize(3, 3);
    assert_eq!(
        snapshot(&mut terminal),
        expected(3, 3, &["ghi", "j", "kl"], &[true, false, false], 2)
    );

    terminal.resize(6, 3);
    assert_eq!(
        snapshot(&mut terminal),
        expected(6, 3, &["abcdef", "ghij", "kl"], &[true, false, false], 0)
    );
}
