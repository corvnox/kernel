// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvnox_kernel::{Terminal, TerminalConfig};

use support::{
    Rng, Snapshot, assert_invariants, assert_wide_invariants, feed_random_chunks, random_stream,
    snapshot, with_scrollback,
};

#[derive(Clone, Copy)]
enum Feeding {
    Whole,
    Byte,
    Random,
}

enum Step<'a> {
    Feed(&'a [u8]),
    Resize(usize, usize),
    Drain,
}

fn feed(terminal: &mut Terminal, bytes: &[u8], mode: Feeding, seed: u64) {
    match mode {
        Feeding::Whole => terminal.feed(bytes),
        Feeding::Byte => {
            for part in bytes.chunks(1) {
                terminal.feed(part);
            }
        }
        Feeding::Random => feed_random_chunks(terminal, bytes, seed),
    }
}

fn run(config: &TerminalConfig, steps: &[Step<'_>], mode: Feeding, seed: u64) -> Snapshot {
    let mut terminal = Terminal::new(config.clone());
    for step in steps {
        match *step {
            Step::Feed(bytes) => feed(&mut terminal, bytes, mode, seed),
            Step::Resize(cols, rows) => terminal.resize(cols, rows),
            Step::Drain => {
                let _ = terminal.take_events();
                let _ = terminal.take_replies();
            }
        }
        assert_invariants(&terminal, config.scrollback_lines);
        assert_wide_invariants(&terminal);
    }
    snapshot(&mut terminal)
}

fn assert_chunk_equivalence(config: &TerminalConfig, steps: &[Step<'_>], seed: u64) -> Snapshot {
    let expected = run(config, steps, Feeding::Whole, seed);
    assert_eq!(
        run(config, steps, Feeding::Byte, seed),
        expected,
        "1-byte chunks"
    );
    assert_eq!(
        run(config, steps, Feeding::Random, seed),
        expected,
        "random chunks"
    );
    expected
}

fn steps_for<'a>(buffers: &'a [Vec<u8>], seed: u64, allow_resize: bool) -> Vec<Step<'a>> {
    let mut rng = Rng::new(seed);
    let mut steps = Vec::new();
    for (index, bytes) in buffers.iter().enumerate() {
        steps.push(Step::Feed(bytes));
        if allow_resize && rng.below(4) == 0 {
            steps.push(Step::Resize(3 + rng.below(10), 2 + rng.below(4)));
        }
        if index % 7 == 6 {
            steps.push(Step::Drain);
        }
    }
    steps
}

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
