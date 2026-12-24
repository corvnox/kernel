// SPDX-License-Identifier: GPL-3.0-or-later

//! DCS query module wiring.

mod dispatch;
mod getcap;
mod reqss;
mod sgr;
mod state;

pub(crate) use dispatch::{abort, hook, put, unhook};
pub(crate) use state::DcsCapture;
