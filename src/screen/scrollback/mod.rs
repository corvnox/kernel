// SPDX-License-Identifier: GPL-3.0-or-later

//! Scrollback module wiring: bounded storage plus read-only screen accessors.

mod storage;
mod view;

pub(crate) use storage::{ScrollRow, Scrollback};
