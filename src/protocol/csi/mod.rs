// SPDX-License-Identifier: GPL-3.0-or-later

//! CSI module wiring.

mod cursor;
mod decrqcra;
mod dispatch;
mod edit;
mod modes;
mod param;
mod queries;

pub(crate) use dispatch::dispatch;
pub(crate) use queries::send_da1;
