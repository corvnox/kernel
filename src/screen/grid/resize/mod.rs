// SPDX-License-Identifier: GPL-3.0-or-later

//! Grid resize preserving the top-left region and repairing wide cells.

mod grid;
mod repair;

pub(crate) use repair::repair_cells;
