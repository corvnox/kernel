// SPDX-License-Identifier: GPL-3.0-or-later

//! Hard-reset convergence property test.

use crate::support::{random_stream, with_scrollback};

use super::steps::{Feeding, Step, run};

#[test]
fn ris_converges_to_fresh_state_after_random_stream() {
    let config = with_scrollback(8, 3, 8);
    let fresh = run(&config, &[], Feeding::Whole, 0);
    for seed in 0..15_u64 {
        let stream = random_stream(seed.wrapping_mul(0xd1b5_4a32).wrapping_add(3), 256);
        let steps = [
            Step::Feed(&stream),
            Step::Drain,
            Step::Feed(b"\x1bc"),
            Step::Drain,
        ];
        assert_eq!(run(&config, &steps, Feeding::Whole, seed), fresh);
    }
}
