// SPDX-License-Identifier: GPL-3.0-or-later

//! Deterministic random stream and resize property tests.

use crate::support::{Rng, random_stream, with_scrollback};

use super::steps::{Step, assert_chunk_equivalence, steps_for};

#[test]
fn deterministic_random_streams_are_chunk_independent() {
    let config = with_scrollback(10, 3, 16);
    for seed in 0..40_u64 {
        let stream = random_stream(seed.wrapping_mul(0x9e37_79b9).wrapping_add(7), 320);
        let expected = assert_chunk_equivalence(&config, &[Step::Feed(&stream)], seed);
        assert!(expected.replies.len() <= 64);
        assert!(expected.events.len() <= 256);
    }
}

#[test]
fn random_feeds_and_resizes_preserve_invariants() {
    let config = with_scrollback(8, 3, 8);
    for seed in 0..20_u64 {
        let base = seed.wrapping_mul(0x2545_f491).wrapping_add(11);
        let mut rng = Rng::new(base);
        let buffers: Vec<Vec<u8>> = (0..10).map(|_| random_stream(rng.next(), 48)).collect();
        let steps = steps_for(&buffers, base, true);
        assert_chunk_equivalence(&config, &steps, base);
    }
}
