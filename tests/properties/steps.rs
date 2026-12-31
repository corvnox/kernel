// SPDX-License-Identifier: GPL-3.0-or-later

//! Feeding modes, step scripts and chunk-equivalence steps.

use corvnox_kernel::{Terminal, TerminalConfig};

use crate::support::{
    Rng, Snapshot, assert_invariants, assert_wide_invariants, feed_random_chunks, snapshot,
};

#[derive(Clone, Copy)]
pub(super) enum Feeding {
    Whole,
    Byte,
    Random,
}

pub(super) enum Step<'a> {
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

pub(super) fn run(
    config: &TerminalConfig,
    steps: &[Step<'_>],
    mode: Feeding,
    seed: u64,
) -> Snapshot {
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

pub(super) fn assert_chunk_equivalence(
    config: &TerminalConfig,
    steps: &[Step<'_>],
    seed: u64,
) -> Snapshot {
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

pub(super) fn steps_for(buffers: &[Vec<u8>], seed: u64, allow_resize: bool) -> Vec<Step<'_>> {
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
