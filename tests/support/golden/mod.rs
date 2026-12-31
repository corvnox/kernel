// SPDX-License-Identifier: GPL-3.0-or-later

//! Golden snapshot and whole-vs-chunked equivalence helpers.

mod chunking;
mod invariants;
mod modes;
mod snapshot;

pub use chunking::{assert_chunk_invariant, assert_chunk_invariant_with};
pub use invariants::assert_wide_invariants;
pub use modes::ModeSnapshot;
pub use snapshot::{Snapshot, snapshot};
