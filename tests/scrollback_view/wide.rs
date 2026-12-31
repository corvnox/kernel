// SPDX-License-Identifier: GPL-3.0-or-later

//! Scrollback wide-cell leader/continuation preservation test.

use corvnox_kernel::CellWidth;
use corvnox_types::ColorSpec;

use super::fixture::term;

#[test]
fn scrollback_preserves_wide_leader_continuation_and_attrs() {
    let mut terminal = term(5, 2, 8);
    terminal.feed_str("\x1b[42ma中b\x1b[0m\r\nxy\r\n");

    let screen = terminal.screen();
    assert_eq!(screen.scrollback_len(), 1);
    let leader = screen.scrollback_cell(0, 1).expect("wide leader");
    let continuation = screen.scrollback_cell(0, 2).expect("continuation");
    assert_eq!(leader.width(), CellWidth::Wide);
    assert_eq!(continuation.width(), CellWidth::Continuation);
    assert_eq!(leader.attrs().bg, ColorSpec::Indexed(2));
    assert_eq!(continuation.attrs().bg, ColorSpec::Indexed(2));
    assert_eq!(screen.scrollback_text_at(0, 1), Some("中"));
    assert_eq!(screen.scrollback_text_at(0, 2), None);
    assert_eq!(screen.scrollback_row_text(0), "a中b ");
}
