// SPDX-License-Identifier: GPL-3.0-or-later

//! Rectangular scrolling between horizontal margins.

use corvnox_types::Attrs;

use crate::screen::grid::model::Grid;

impl Grid {
    pub(crate) fn scroll_up_rect(
        &mut self,
        top: usize,
        bottom: usize,
        left: usize,
        right: usize,
        count: usize,
        fill: Attrs,
    ) {
        self.scroll_rect(top, bottom, left, right, count, fill, true);
    }

    pub(crate) fn scroll_down_rect(
        &mut self,
        top: usize,
        bottom: usize,
        left: usize,
        right: usize,
        count: usize,
        fill: Attrs,
    ) {
        self.scroll_rect(top, bottom, left, right, count, fill, false);
    }

    #[allow(clippy::too_many_arguments)]
    fn scroll_rect(
        &mut self,
        top: usize,
        bottom: usize,
        left: usize,
        right: usize,
        count: usize,
        fill: Attrs,
        up: bool,
    ) {
        if top > bottom || bottom >= self.rows || left >= right || right > self.cols {
            return;
        }
        let height = bottom - top + 1;
        let moved = count.min(height);
        if moved == 0 {
            return;
        }
        if left == 0 && right == self.cols {
            if up {
                let _ = self.scroll_up(top, bottom, count, fill);
            } else {
                self.scroll_down(top, bottom, count, fill);
            }
            return;
        }
        for row in top..=bottom {
            let _ = self.split_wide_seam(row, left, fill);
            let _ = self.split_wide_seam(row, right, fill);
        }
        if up {
            if moved < height {
                for dst in top..=bottom - moved {
                    self.copy_row_span(dst + moved, dst, left, right);
                    let wrapped = self.row_wrapped(dst + moved);
                    self.set_wrapped(dst, wrapped);
                }
            }
            for row in bottom - moved + 1..=bottom {
                self.fill_row_span(row, left, right, fill);
                self.set_wrapped(row, false);
            }
        } else if moved < height {
            for dst in (top + moved..=bottom).rev() {
                self.copy_row_span(dst - moved, dst, left, right);
                let wrapped = self.row_wrapped(dst - moved);
                self.set_wrapped(dst, wrapped);
            }
            for row in top..top + moved {
                self.fill_row_span(row, left, right, fill);
                self.set_wrapped(row, false);
            }
        } else {
            for row in top..=bottom {
                self.fill_row_span(row, left, right, fill);
                self.set_wrapped(row, false);
            }
        }
        if top > 0 {
            self.set_wrapped(top.saturating_sub(1), false);
        }
        if !up && moved < height {
            self.set_wrapped(bottom, false);
        }
    }

    fn copy_row_span(&mut self, src: usize, dst: usize, left: usize, right: usize) {
        let len = right - left;
        let Some(src_start) = src.checked_mul(self.cols).and_then(|v| v.checked_add(left)) else {
            return;
        };
        let Some(dst_start) = dst.checked_mul(self.cols).and_then(|v| v.checked_add(left)) else {
            return;
        };
        let (Some(src_end), Some(dst_end)) =
            (src_start.checked_add(len), dst_start.checked_add(len))
        else {
            return;
        };
        if src_end > self.cells.len() || dst_end > self.cells.len() {
            return;
        }
        self.cells.copy_within(src_start..src_end, dst_start);
    }

    fn fill_row_span(&mut self, row: usize, left: usize, right: usize, attrs: Attrs) {
        for col in left..right {
            if let Some(cell) = self.cell_mut(row, col) {
                cell.clear(attrs);
            }
        }
    }
}
