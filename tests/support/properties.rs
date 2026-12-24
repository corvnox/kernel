// SPDX-License-Identifier: GPL-3.0-or-later

//! Deterministic pseudo-random stream generation and state invariants.

use corvnox_kernel::{Terminal, TerminalConfig};

use super::golden::assert_wide_invariants;

/// Small deterministic xorshift PRNG for reproducible property-style tests.
pub struct Rng(u64);

impl Rng {
    /// Creates a generator from `seed` (never the all-zero state).
    pub fn new(seed: u64) -> Self {
        Self(seed ^ 0x9e37_79b9_7f4a_7c15 | 1)
    }

    /// Returns the next pseudo-random word.
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    /// Returns a value in `0..n`, or zero when `n == 0`.
    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            return 0;
        }
        let modulus = u64::try_from(n).unwrap_or(1).max(1);
        usize::try_from(self.next() % modulus).unwrap_or(0)
    }

    /// Returns one pseudo-random byte.
    pub fn byte(&mut self) -> u8 {
        u8::try_from(self.next() & 0xff).unwrap_or(0)
    }
}

const TOKENS: &[&[u8]] = &[
    b"abc",
    b"XYZ 123",
    b"./path",
    b"\x00",
    b"\x07",
    b"\x08",
    b"\t",
    b"\n",
    b"\x0b",
    b"\x0c",
    b"\r",
    b"\x0e",
    b"\x0f",
    b"\x1b7",
    b"\x1b8",
    b"\x1bD",
    b"\x1bE",
    b"\x1bM",
    b"\x1bH",
    b"\x1b=",
    b"\x1b>",
    b"\x1b(0",
    b"\x1b(B",
    b"\x1b[2A",
    b"\x1b[2B",
    b"\x1b[3C",
    b"\x1b[2D",
    b"\x1b[H",
    b"\x1b[2;3H",
    b"\x1b[999;999H",
    b"\x1b[K",
    b"\x1b[J",
    b"\x1b[2J",
    b"\x1b[2L",
    b"\x1b[M",
    b"\x1b[2P",
    b"\x1b[2@",
    b"\x1b[X",
    b"\x1b[2;4r",
    b"\x1b[?69h",
    b"\x1b[?69l",
    b"\x1b[2;5s",
    b"\x1b[?6h",
    b"\x1b[?6l",
    b"\x1b[?7l",
    b"\x1b[?7h",
    b"\x1b[?25l",
    b"\x1b[?1049h",
    b"\x1b[?1049l",
    b"\x1b[!p",
    b"\x1bc",
    b"\x1b[3g",
    b"\x1b[0m",
    b"\x1b[1;31m",
    b"\x1b[4:3;32;44m",
    b"\x1b[38;2;1;2;3;48;5;200m",
    b"\x1b[?7;6;25$p",
    b"\x1b[c",
    b"\x1b[6n",
    b"\x1b[>0q",
    b"\x1b[1;0;1;1;1;1*y",
    b"\x1b]0;title\x07",
    b"\x1b]7;file://h/p\x1b\\",
    b"\x1b]8;;https://x\x07",
    b"\x1b]9;hi\x07",
    b"\x1b]9;4;1;50\x07",
    b"\x1b]133;A\x07",
    b"\x1b]52;c;?\x07",
    b"\x1b]4;1;?\x07",
    b"\x1b]10;?\x07",
    b"\x1b]2;bad\xe2\x80\xaeok\x07",
    b"\x1bP+q544E\x1b\\",
    b"\x1bP$qm\x1b\\",
    b"\x1bP$qr\x1b\\",
    b"\x1bP$qs\x1b\\",
    b"\x1bP0$r\x1b\\",
    b"\x1bP$q",
    b"\x1b_Gx\x1b\\",
    b"\x1b_APC\x1b\\",
    b"\xc3\xa9",
    b"\xe4\xb8\xad",
    b"\xf0\x9f\x98\x80",
    b"\xe4\xb8",
    b"\xff",
    b"\xcc\x81",
    b"\xf0\x9f\x91\xa8\xe2\x80\x8d\xf0\x9f\x91\xa9",
];

/// Builds a pseudo-random stream mixing text, controls, escapes and UTF-8.
pub fn random_stream(seed: u64, len: usize) -> Vec<u8> {
    let mut rng = Rng::new(seed);
    let mut out = Vec::with_capacity(len);
    while out.len() < len {
        if rng.below(8) == 0 {
            out.push(rng.byte());
        } else {
            let token = TOKENS.get(rng.below(TOKENS.len())).copied().unwrap_or(b"x");
            out.extend_from_slice(token);
        }
    }
    out.truncate(len);
    out
}

/// Feeds `stream` using pseudo-random chunk sizes of 1..=7 bytes.
pub fn feed_random_chunks(terminal: &mut Terminal, stream: &[u8], seed: u64) {
    let mut rng = Rng::new(seed);
    let mut index = 0;
    while index < stream.len() {
        let size = 1 + rng.below(7);
        let end = index.saturating_add(size).min(stream.len());
        if let Some(chunk) = stream.get(index..end) {
            terminal.feed(chunk);
        }
        index = end;
    }
}

/// Asserts cursor bounds, scrollback bound and wide-cell pairing.
pub fn assert_invariants(terminal: &Terminal, scrollback_max: usize) {
    let screen = terminal.screen();
    let size = screen.size();
    assert!(size.cols >= 1 && size.rows >= 1);
    let cursor = screen.cursor();
    assert!(
        cursor.row < size.rows,
        "cursor row {} >= {}",
        cursor.row,
        size.rows
    );
    assert!(
        cursor.col < size.cols,
        "cursor col {} >= {}",
        cursor.col,
        size.cols
    );
    assert!(screen.scrollback_len() <= scrollback_max);
    assert_wide_invariants(terminal);
}

/// Convenience constructor used by tests that only vary policy.
pub fn with_scrollback(cols: usize, rows: usize, scrollback: usize) -> TerminalConfig {
    let mut config = TerminalConfig::new(cols, rows);
    config.scrollback_lines = scrollback;
    config
}
