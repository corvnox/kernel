// SPDX-License-Identifier: GPL-3.0-or-later

//! Cursor save and restore operations.

use crate::screen::cursor::SavedCursor;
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
}
