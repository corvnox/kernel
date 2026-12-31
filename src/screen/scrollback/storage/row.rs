// SPDX-License-Identifier: GPL-3.0-or-later

//! One stored scrollback row plus its soft-wrap flag.

use alloc::vec::Vec;

use crate::screen::cell::Cell;

#[derive(Clone, Debug)]
pub(crate) struct ScrollRow {
    pub(crate) cells: Vec<Cell>,
    pub(crate) wrapped: bool,
}
