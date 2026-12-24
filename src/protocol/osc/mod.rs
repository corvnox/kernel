// SPDX-License-Identifier: GPL-3.0-or-later

//! OSC module wiring.

mod color;
mod dispatch;
mod handlers;

pub(crate) use dispatch::dispatch;
