// SPDX-License-Identifier: GPL-3.0-or-later

//! Public terminal facade wiring a streaming parser to the kernel engine.

mod facade;
#[cfg(test)]
mod tests;

pub use facade::Terminal;
