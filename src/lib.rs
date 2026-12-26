// SPDX-License-Identifier: GPL-3.0-or-later

//! Minimal trusted terminal kernel for Corvnox Terminal.
//!
//! The crate is pure: no OS, I/O, GPU, window, clock, async or plugin runtime
//! dependencies. It parses bytes through `corvnox-vt`, maintains the screen
//! model, encodes no platform policy and emits policy requests as events.

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod config;
mod engine;
mod events;
mod protocol;
mod replies;
mod screen;
mod style;
mod terminal;

pub use config::{Policy, TerminalConfig};
pub use events::{CoreEvent, GraphicsEvent, ShellMarkKind};
pub use screen::{Cell, CellWidth, DEFAULT_SCROLLBACK_LINES, Damage, Modes, MouseMode, Screen};
pub use terminal::Terminal;

pub use config::TerminalColors;
