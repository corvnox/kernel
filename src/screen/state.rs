// SPDX-License-Identifier: GPL-3.0-or-later

//! Screen state: active/primary grids, attributes, charset, clusters, damage.

use alloc::string::String;

use corvnox_text::ClusterTable;
use corvnox_types::{Attrs, CellPos, CellSize, Rgb8};

use crate::config::TerminalColors;
use crate::screen::cell::Cell;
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

    /// Returns the grid dimensions in cells.
    #[must_use]
    pub fn size(&self) -> CellSize {
        CellSize::new(self.grid.rows, self.grid.cols)
    }

    /// Returns the current cursor position (zero-based).
    #[must_use]
    pub fn cursor(&self) -> CellPos {
        self.grid.cursor.pos()
    }

    /// Returns the cluster text at `pos` for a leading/narrow printed cell.
    #[must_use]
    pub fn text_at(&self, pos: CellPos) -> Option<&str> {
        let cell = self.grid.cell(pos.row, pos.col)?;
        let cluster = cell.cluster_id()?;
        self.clusters.get(cluster).map(corvnox_text::Cluster::text)
    }

    /// Returns a row's text: blank cells become spaces, continuations are skipped.
    #[must_use]
    pub fn row_text(&self, row: usize) -> String {
        let mut output = String::new();
        if row >= self.grid.rows {
            return output;
        }
        for col in 0..self.grid.cols {
            let Some(cell) = self.grid.cell(row, col) else {
                continue;
            };
            match cell.width() {
                crate::screen::CellWidth::Continuation => {}
                _ => match cell.cluster_id().and_then(|id| self.clusters.get(id)) {
                    Some(cluster) => output.push_str(cluster.text()),
                    None => output.push(' '),
                },
            }
        }
        output
    }

    /// Returns `true` when `row` is soft-wrapped into the following row.
    #[must_use]
    pub fn row_wrapped(&self, row: usize) -> bool {
        self.grid.row_wrapped(row)
    }

    /// Returns the cell at `pos`, if within the active grid.
    #[must_use]
    pub fn cell(&self, pos: CellPos) -> Option<&Cell> {
        self.grid.cell(pos.row, pos.col)
    }

    /// Returns `true` while the alternate screen is active.
    #[must_use]
    pub fn alt_active(&self) -> bool {
        self.saved_main.is_some()
    }

    /// Returns current row damage information.
    #[must_use]
    pub fn damage(&self) -> &Damage {
        &self.damage
    }

    pub(crate) fn saved_cursor_present(&self) -> bool {
        self.saved_cursor.is_some()
    }

    /// Returns the current indexed palette colour for `index`.
    #[must_use]
    pub fn palette_color(&self, index: u8) -> Rgb8 {
        self.palette.color(index)
    }

    /// Replaces the palette defaults used after resets (internal constructor helper).
    pub(crate) fn set_initial_colors(&mut self, colors: TerminalColors) {
        self.palette.set_defaults(colors);
    }

    /// Returns the current default foreground colour (OSC 10).
    #[must_use]
    pub fn default_fg(&self) -> Rgb8 {
        self.palette.fg()
    }

    /// Returns the current default background colour (OSC 11).
    #[must_use]
    pub fn default_bg(&self) -> Rgb8 {
        self.palette.bg()
    }

    /// Returns the current cursor colour (OSC 12).
    #[must_use]
    pub fn cursor_color(&self) -> Rgb8 {
        self.palette.cursor()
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
