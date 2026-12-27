// SPDX-License-Identifier: GPL-3.0-or-later

//! Screen state: active/primary grids, attributes, charset, clusters, damage.

use alloc::string::String;

use corvnox_text::ClusterTable;
use corvnox_types::{Attrs, CellPos, CellSize, Rgb8};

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
        }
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

    /// Returns the number of stored scrollback lines.
    #[must_use]
    pub fn scrollback_len(&self) -> usize {
        self.scrollback.len()
    }

    /// Clamps the requested history offset to the available primary history.
    #[must_use]
    pub fn clamp_viewport_offset(&self, requested: usize) -> usize {
        if self.alt_active() {
            0
        } else {
            requested.min(self.scrollback.len())
        }
    }

    /// Returns a cell in a read-only viewport over history and live rows.
    #[must_use]
    pub fn viewport_cell(&self, offset: usize, pos: CellPos) -> Option<&Cell> {
        let offset = self.clamp_viewport_offset(offset);

        if pos.row >= self.grid.rows || pos.col >= self.grid.cols {
            return None;
        }

        if pos.row >= offset {
            return self.cell(CellPos::new(pos.row - offset, pos.col));
        }

        let index = self.scrollback.len() - offset + pos.row;
        self.scrollback.row(index)?.cells.get(pos.col)
    }

    /// Returns the printed cluster in a viewport cell.
    #[must_use]
    pub fn viewport_text_at(&self, offset: usize, pos: CellPos) -> Option<&str> {
        let cluster = self.viewport_cell(offset, pos)?.cluster_id()?;
        self.clusters.get(cluster).map(corvnox_text::Cluster::text)
    }

    /// Returns the soft-wrap flag of a visible viewport row.
    #[must_use]
    pub fn viewport_row_wrapped(&self, offset: usize, row: usize) -> bool {
        let offset = self.clamp_viewport_offset(offset);

        if row >= self.grid.rows {
            return false;
        }

        if row >= offset {
            return self.row_wrapped(row - offset);
        }

        let index = self.scrollback.len() - offset + row;
        self.scrollback.row(index).is_some_and(|line| line.wrapped)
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

    pub(crate) fn set_initial_colors(&mut self, colors: crate::config::TerminalColors) {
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

#[cfg(test)]
mod viewport_tests {
    use super::*;
    use crate::screen::CellWidth;

    #[test]
    fn viewport_combines_history_and_live_rows() {
        let mut screen = Screen::new(3, 2, 2);

        let a = screen
            .clusters
            .try_intern(corvnox_text::Cluster::new('A'))
            .unwrap();

        let b = screen
            .clusters
            .try_intern(corvnox_text::Cluster::new('B'))
            .unwrap();

        screen.scrollback.push_row(
            alloc::vec![Cell::new(a, CellWidth::Narrow, Attrs::default()); 3],
            true,
        );

        screen.scrollback.push_row(
            alloc::vec![Cell::new(b, CellWidth::Narrow, Attrs::default()); 3],
            false,
        );

        assert_eq!(screen.viewport_text_at(1, CellPos::new(0, 0)), Some("B"));
        assert_eq!(screen.viewport_text_at(1, CellPos::new(1, 0)), None);
        assert_eq!(screen.viewport_text_at(2, CellPos::new(0, 0)), Some("A"));
        assert_eq!(screen.viewport_text_at(2, CellPos::new(1, 0)), Some("B"));
        assert_eq!(screen.clamp_viewport_offset(usize::MAX), 2);
        assert!(screen.viewport_row_wrapped(2, 0));
        assert!(!screen.viewport_row_wrapped(2, 1));
        assert!(screen.viewport_cell(2, CellPos::new(2, 0)).is_none());
    }

    #[test]
    fn alternate_screen_disables_history_viewport() {
        let mut screen = Screen::new(3, 2, 10);

        screen
            .scrollback
            .push_row(alloc::vec![Cell::blank(Attrs::default()); 3], false);

        screen.saved_main = Some(Grid::new(3, 2));

        assert_eq!(screen.clamp_viewport_offset(1), 0);
    }
}
