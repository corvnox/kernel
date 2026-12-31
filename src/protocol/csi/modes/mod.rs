// SPDX-License-Identifier: GPL-3.0-or-later

//! DEC/ANSI mode set/reset, mode save/restore and DECRQM replies.

mod decrqm;
mod dispatch;
mod private;

pub(crate) use dispatch::{dispatch_ansi, dispatch_private};
