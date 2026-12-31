// SPDX-License-Identifier: GPL-3.0-or-later

//! Scroll region setup and rectangle scroll operations.

use crate::screen::state::Screen;

impl Screen {
    pub(crate) fn scroll_up_lines(&mut self, count: usize) {
        let top = self.grid.scroll_top;
        let bottom = self.grid.scroll_bottom;
        let fill = self.erase_attrs();
        if self.has_horizontal_margins() {
            let left = self.grid.left_margin;
            let right = self.grid.right_margin.saturating_add(1);
            self.grid
                .scroll_up_rect(top, bottom, left, right, count, fill);
        } else {
            let removed = self.grid.scroll_up(top, bottom, count, fill);
            let full_screen = top == 0 && bottom == self.grid.rows.saturating_sub(1);
            if full_screen && !self.alt_active() {
                for (row, wrapped) in removed.iter() {
                    self.scrollback.push_row(row.clone(), *wrapped);
                }
            }
            if full_screen {
                let moved = i32::try_from(removed.len()).unwrap_or(i32::MAX);
                self.scroll_delta = self.scroll_delta.saturating_sub(moved);
            }
        }
        self.damage.mark_full();
    }

    pub(crate) fn scroll_down_lines(&mut self, count: usize) {
        let top = self.grid.scroll_top;
        let bottom = self.grid.scroll_bottom;
        let fill = self.erase_attrs();
        if self.has_horizontal_margins() {
            let left = self.grid.left_margin;
            let right = self.grid.right_margin.saturating_add(1);
            self.grid
                .scroll_down_rect(top, bottom, left, right, count, fill);
        } else {
            self.grid.scroll_down(top, bottom, count, fill);
            if top == 0 && bottom == self.grid.rows.saturating_sub(1) {
                let height = bottom.saturating_sub(top).saturating_add(1);
                let moved = i32::try_from(count.min(height)).unwrap_or(i32::MAX);
                self.scroll_delta = self.scroll_delta.saturating_add(moved);
            }
        }
        self.damage.mark_full();
    }

    pub(crate) fn set_scroll_region(&mut self, top: usize, bottom: usize) {
        if top < bottom && bottom < self.grid.rows {
            self.grid.scroll_top = top;
            self.grid.scroll_bottom = bottom;
        } else {
            self.grid.reset_vertical_margins();
        }
        self.home_cursor();
    }

    pub(crate) fn reset_scroll_region(&mut self) {
        self.grid.reset_vertical_margins();
        self.home_cursor();
    }
}
