// SPDX-License-Identifier: GPL-3.0-or-later

//! Deterministic pseudo-random stream generation and state invariants.

mod rng;
mod streams;
mod tokens;

pub use rng::Rng;
pub use streams::{assert_invariants, feed_random_chunks, random_stream, with_scrollback};
