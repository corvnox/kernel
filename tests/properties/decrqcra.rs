// SPDX-License-Identifier: GPL-3.0-or-later

//! DECRQCRA policy-off and on property test.

use crate::support::{random_stream, with_scrollback};

use super::steps::{Step, assert_chunk_equivalence};

#[test]
fn decrqcra_policy_off_skips_always_and_on_is_chunk_independent() {
    let off = with_scrollback(6, 2, 4);
    assert!(!off.policy.decrqcra);
    let off_stream = b"AB\x1b[1;0;1;1;1;2*y\x1b[7;0;0;0;0;0*y";
    let off_snapshot = assert_chunk_equivalence(&off, &[Step::Feed(off_stream)], 1);
    assert!(off_snapshot.replies.is_empty());

    let mut on = off;
    on.policy.decrqcra = true;
    for seed in 0..15_u64 {
        let mut stream = random_stream(seed.wrapping_mul(0x6a09_e667).wrapping_add(5), 160);
        stream.extend_from_slice(b"\x1b[7;0;0;0;0;0*y\x1b[1;0;2;1;2;3*y");
        let expected = assert_chunk_equivalence(&on, &[Step::Feed(&stream)], seed);
        assert!(expected.replies.len() <= 64);
    }
}
