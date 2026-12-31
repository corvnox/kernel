// SPDX-License-Identifier: GPL-3.0-or-later

//! Grid module wiring.

mod model;
mod reflow;
mod resize;
mod scroll;
mod scroll_rect;
mod tabs;
mod wrapped;

pub(crate) use model::Grid;
pub(crate) use reflow::{CursorMap, Packer, ReflowRow, trimmed_len};
pub(crate) use resize::repair_cells;
