// SPDX-License-Identifier: GPL-3.0-or-later

//! Wide, combining and ZWJ cluster tests.

use corvnox_kernel::CellWidth;
use corvnox_types::CellPos;

use super::fixture::{row_text, term};

#[test]
fn wide_combining_and_zwj_clusters() {
    let mut terminal = term(6, 2);
    terminal.feed_str("中a");
    let screen = terminal.screen();
    assert_eq!(screen.text_at(CellPos::new(0, 0)), Some("中"));
    assert_eq!(
        screen
            .cell(CellPos::new(0, 0))
            .map(corvnox_kernel::Cell::width),
        Some(CellWidth::Wide)
    );
    assert_eq!(screen.text_at(CellPos::new(0, 1)), None);
    assert_eq!(screen.text_at(CellPos::new(0, 2)), Some("a"));
    assert_eq!(row_text(&terminal, 0), "中a");
    assert_eq!(screen.cursor(), CellPos::new(0, 3));

    let mut combining = term(4, 1);
    combining.feed_str("e\u{0301}");
    assert_eq!(
        combining.screen().text_at(CellPos::new(0, 0)),
        Some("e\u{0301}")
    );
    assert_eq!(combining.screen().cursor(), CellPos::new(0, 1));

    let mut emoji = term(6, 1);
    emoji.feed_str("👨\u{200D}👩");
    assert_eq!(
        emoji.screen().text_at(CellPos::new(0, 0)),
        Some("👨\u{200D}👩")
    );
    assert_eq!(
        emoji
            .screen()
            .cell(CellPos::new(0, 0))
            .map(corvnox_kernel::Cell::width),
        Some(CellWidth::Wide)
    );
    assert_eq!(
        emoji
            .screen()
            .cell(CellPos::new(0, 1))
            .map(corvnox_kernel::Cell::width),
        Some(CellWidth::Continuation)
    );
}
