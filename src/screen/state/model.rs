// SPDX-License-Identifier: GPL-3.0-or-later

//! Screen state fields, construction and mutation helpers.

use corvnox_text::ClusterTable;
use corvnox_types::{Attrs, CellPos};

use crate::screen::charset::Charsets;
use crate::screen::cursor::SavedCursor;
use crate::screen::damage::Damage;
use crate::screen::grid::Grid;
use crate::screen::modes::Modes;
use crate::screen::scrollback::Scrollback;
use crate::style::Palette;

/// Default maximum scrollback lines when not configured otherwise.
pub const DEFAULT_SCROLLBACK_LINES: usize = 10_000;

/// Upper bound on interned display clusters per screen (bounded memory).
pub(crate) const MAX_CLUSTER_ENTRIES: usize = 65_536;

/// Complete kernel screen state.
pub struct Screen {
    pub(crate) grid: Grid,
    pub(crate) saved_main: Option<Grid>,
    pub(crate) attrs: Attrs,
    pub(crate) saved_cursor: Option<SavedCursor>,
    pub(crate) charsets: Charsets,
    pub(crate) clusters: ClusterTable,
    pub(crate) fallback_cluster: u32,
    pub(crate) scrollback: Scrollback,
    pub(crate) damage: Damage,
    pub(crate) modes: Modes,
    pub(crate) palette: Palette,
    pub(crate) scroll_delta: i32,
}

impl Screen {
    pub(crate) fn new(cols: usize, rows: usize, scrollback_lines: usize) -> Self {
        let cols = cols.max(1);
        let rows = rows.max(1);
        let mut clusters = ClusterTable::new();
        let fallback_cluster = clusters
            .try_intern(corvnox_text::Cluster::new('\u{FFFD}'))
            .unwrap_or_default();
        Self {
            grid: Grid::new(cols, rows),
            saved_main: None,
            attrs: Attrs::default(),
            saved_cursor: None,
            charsets: Charsets::default(),
            clusters,
            fallback_cluster,
            scrollback: Scrollback::new(scrollback_lines),
            damage: Damage::new(rows),
            modes: Modes::default(),
            palette: Palette::default(),
            scroll_delta: 0,
        }
    }

    /// Takes the accumulated full-screen scroll delta (positive = content down).
    pub(crate) fn take_scroll_delta(&mut self) -> i32 {
        core::mem::take(&mut self.scroll_delta)
    }

    pub(crate) fn saved_cursor_present(&self) -> bool {
        self.saved_cursor.is_some()
    }

    pub(crate) fn erase_attrs(&self) -> Attrs {
        Attrs {
            bg: self.attrs.bg,
            ..Attrs::default()
        }
    }

    pub(crate) fn set_cursor(&mut self, pos: CellPos) {
        self.grid.cursor.row = pos.row.min(self.grid.rows.saturating_sub(1));
        self.grid.cursor.col = pos.col.min(self.grid.cols.saturating_sub(1));
        self.grid.pending_wrap = false;
    }
}
