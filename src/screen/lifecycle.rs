// SPDX-License-Identifier: GPL-3.0-or-later

//! Cursor save/restore, alternate screen, resets and resize lifecycle.

use corvnox_text::Cluster;
use corvnox_types::Attrs;

use crate::screen::charset::Charsets;
use crate::screen::cursor::SavedCursor;
use crate::screen::damage::Damage;
use crate::screen::grid::Grid;
use crate::screen::modes::Modes;
use crate::screen::scrollback::Scrollback;
use crate::screen::state::Screen;

impl Screen {
    pub(crate) fn save_cursor(&mut self) {
        self.saved_cursor = Some(SavedCursor {
            pos: self.grid.cursor.pos(),
            attrs: self.attrs,
            origin_mode: self.modes.origin_mode,
            auto_wrap: self.modes.auto_wrap,
        });
    }

    pub(crate) fn restore_cursor(&mut self) {
        if let Some(saved) = self.saved_cursor {
            self.set_cursor(saved.pos);
            self.attrs = saved.attrs;
            self.modes.origin_mode = saved.origin_mode;
            self.modes.auto_wrap = saved.auto_wrap;
        }
    }

    pub(crate) fn enter_alt(&mut self, save_cursor: bool) {
        if self.saved_main.is_some() {
            return;
        }
        if save_cursor {
            self.save_cursor();
        }
        let alt = Grid::new(self.grid.cols, self.grid.rows);
        let main = core::mem::replace(&mut self.grid, alt);
        self.saved_main = Some(main);
        self.grid.pending_wrap = false;
        self.damage.mark_full();
    }

    pub(crate) fn exit_alt(&mut self) {
        if let Some(main) = self.saved_main.take() {
            self.grid = main;
            self.damage.mark_full();
        }
    }

    pub(crate) fn reset_hard(&mut self) {
        let cols = self.grid.cols;
        let rows = self.grid.rows;
        let scrollback_lines = self.scrollback.max_lines();
        self.grid = Grid::new(cols, rows);
        self.saved_main = None;
        self.attrs = Attrs::default();
        self.saved_cursor = None;
        self.charsets = Charsets::default();
        self.clusters = corvnox_text::ClusterTable::new();
        self.fallback_cluster = self
            .clusters
            .try_intern(Cluster::new('\u{FFFD}'))
            .unwrap_or_default();
        self.scrollback = Scrollback::new(scrollback_lines);
        self.damage = Damage::new(rows);
        self.modes = Modes::default();
        self.palette = crate::style::Palette::default();
        self.scroll_delta = 0;
    }

    pub(crate) fn soft_reset(&mut self) {
        self.attrs = Attrs::default();
        self.saved_cursor = None;
        self.charsets = Charsets::default();
        self.grid.reset_vertical_margins();
        self.grid.reset_horizontal_margins();
        self.grid.reset_tabs();
        self.grid.clear_wrapped();
        self.grid.pending_wrap = false;
        self.modes.soft_reset();
        self.damage.mark_full();
    }

    pub(crate) fn resize(&mut self, cols: usize, rows: usize) {
        let cols = cols.max(1);
        let rows = rows.max(1);
        if let Some(main) = self.saved_main.take() {
            let resized =
                crate::screen::reflow::resize_primary(main, &mut self.scrollback, cols, rows);
            self.saved_main = Some(resized);
            self.grid.resize(cols, rows);
        } else {
            let main = core::mem::replace(&mut self.grid, Grid::new(1, 1));
            self.grid =
                crate::screen::reflow::resize_primary(main, &mut self.scrollback, cols, rows);
        }
        self.damage.resize(rows);
        self.damage.mark_full();
    }
}
