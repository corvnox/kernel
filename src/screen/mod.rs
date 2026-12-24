// SPDX-License-Identifier: GPL-3.0-or-later

//! Screen module wiring and explicit re-exports.

mod cell;
mod charset;
mod cursor;
mod damage;
mod erase;
mod grid;
mod lifecycle;
mod modes;
mod motion;
mod print;
mod scrollback;
mod shift;
mod state;

pub use cell::{Cell, CellWidth};
pub use damage::Damage;
pub use modes::{Modes, MouseMode};
pub use state::{DEFAULT_SCROLLBACK_LINES, Screen};
