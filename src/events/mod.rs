// SPDX-License-Identifier: GPL-3.0-or-later

//! Kernel events and their bounded queue.

mod core;
mod graphics;
mod queue;

pub use core::CoreEvent;
pub use graphics::{GraphicsEvent, ShellMarkKind};
pub(crate) use queue::EventQueue;
