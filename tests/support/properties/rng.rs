// SPDX-License-Identifier: GPL-3.0-or-later

//! Small deterministic xorshift PRNG for reproducible property-style tests.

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
