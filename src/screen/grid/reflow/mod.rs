// SPDX-License-Identifier: GPL-3.0-or-later

//! Logical-line packing for resize reflow.

mod cells;
mod line;
mod packer;

pub(crate) use cells::trimmed_len;
pub(crate) use packer::{CursorMap, Packer, ReflowRow};
