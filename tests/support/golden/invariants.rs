// SPDX-License-Identifier: GPL-3.0-or-later

//! Wide-cell pairing assertions for terminal screens.

use corvnox_kernel::{Cell, CellWidth, Terminal};
use corvnox_types::CellPos;

/// Asserts every wide cell has a continuation and vice versa.
pub fn assert_wide_invariants(terminal: &Terminal) {
    let screen = terminal.screen();
    let size = screen.size();
    for row in 0..size.rows {
        for col in 0..size.cols {
            let Some(cell) = screen.cell(CellPos::new(row, col)) else {
                continue;
            };
            match cell.width() {
                CellWidth::Wide => {
                    let next = col.saturating_add(1);
                    assert!(next < size.cols, "wide at row {row} col {col}");
                    let width = screen.cell(CellPos::new(row, next)).map(Cell::width);
                    assert_eq!(width, Some(CellWidth::Continuation));
                }
                CellWidth::Continuation => {
                    assert!(col > 0, "continuation at row {row} col 0");
                    let width = screen
                        .cell(CellPos::new(row, col.saturating_sub(1)))
                        .map(Cell::width);
                    assert_eq!(width, Some(CellWidth::Wide));
                }
                CellWidth::Narrow => {}
            }
        }
    }
}
