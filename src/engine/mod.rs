// SPDX-License-Identifier: GPL-3.0-or-later

//! Sink state that receives parser actions: screen, events, replies and policy.

mod apc;
mod state;

pub(crate) use state::Engine;
