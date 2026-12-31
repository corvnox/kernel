// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded primary-screen scrollback storage.

mod row;
mod scrollback;

pub(crate) use row::ScrollRow;
pub(crate) use scrollback::Scrollback;
