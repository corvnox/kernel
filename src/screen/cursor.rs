// SPDX-License-Identifier: GPL-3.0-or-later

//! Cursor and saved-cursor state.

use corvnox_types::{Attrs, CellPos};

/// Active cursor position (zero-based cells).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Cursor {
    pub(crate) row: usize,
    pub(crate) col: usize,
}

impl Cursor {
    pub(crate) const fn pos(self) -> CellPos {
        CellPos::new(self.row, self.col)
    }
}

/// Cursor state saved by DECSC / alt-screen transitions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SavedCursor {
    pub(crate) pos: CellPos,
    pub(crate) attrs: Attrs,
    pub(crate) origin_mode: bool,
    pub(crate) auto_wrap: bool,
}
