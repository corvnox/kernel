// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared integration-test helpers, wired explicitly.

#![allow(dead_code, unused_imports)]

mod golden;
mod properties;

pub use golden::{
    ModeSnapshot, Snapshot, assert_chunk_invariant, assert_chunk_invariant_with,
    assert_wide_invariants, snapshot,
};
pub use properties::{Rng, assert_invariants, feed_random_chunks, random_stream, with_scrollback};
