// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab navigation and cursor style tests.

use corvnox_kernel::CoreEvent;
use corvnox_types::CellPos;

use super::fixture::term;

#[test]
fn tabs_and_cursor_style() {
    let mut terminal = term(16, 2);
    terminal.feed(b"\t");
    assert_eq!(terminal.screen().cursor(), CellPos::new(0, 8));
    terminal.feed(b"\t");
    assert_eq!(terminal.screen().cursor(), CellPos::new(0, 15));
    terminal.feed(b"\x1b[Z");
    assert_eq!(terminal.screen().cursor(), CellPos::new(0, 8));
    terminal.feed(b"\x1b[3g\x1b[1;1H\t");
    assert_eq!(terminal.screen().cursor(), CellPos::new(0, 15));
    terminal.feed(b"\x1b[5 q");
    assert_eq!(terminal.modes().cursor_style(), 5);
    terminal.feed(b"\x1b[0 q");
    assert_eq!(terminal.modes().cursor_style(), 0);
    assert!(terminal.take_events().is_empty());
    let _ = CoreEvent::Bell;
}
