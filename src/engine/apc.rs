// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded APC capture for Kitty graphics payloads.

use alloc::vec::Vec;

/// APC capture state for Kitty graphics forwarding.
enum ApcState {
    /// No capture in progress.
    Idle,
    /// APC started; the first payload byte has not arrived yet.
    Undecided,
    /// First byte was `G`; capturing the payload including that leading `G`.
    Kitty(Vec<u8>),
}

/// Bounded APC capture that only retains Kitty graphics payloads (`G...`).
pub(crate) struct ApcCapture {
    state: ApcState,
    limit: usize,
}

impl ApcCapture {
    pub(crate) fn new() -> Self {
        Self {
            state: ApcState::Idle,
            limit: 0,
        }
    }

    pub(crate) fn start(&mut self, graphics: bool, limit: usize) {
        if graphics {
            self.state = ApcState::Undecided;
            self.limit = limit;
        } else {
            self.abort();
        }
    }

    pub(crate) fn put(&mut self, byte: u8) {
        match core::mem::replace(&mut self.state, ApcState::Idle) {
            ApcState::Idle => {}
            ApcState::Undecided => {
                if byte == b'G' && self.limit > 0 {
                    self.state = ApcState::Kitty(b"G".to_vec());
                }
            }
            ApcState::Kitty(mut payload) => {
                if payload.len() < self.limit {
                    payload.push(byte);
                    self.state = ApcState::Kitty(payload);
                } else {
                    // Overflow: drop the whole payload instead of emitting a
                    // truncated graphics sequence.
                    self.limit = 0;
                }
            }
        }
    }

    pub(crate) fn finish(&mut self) -> Option<Vec<u8>> {
        self.limit = 0;
        match core::mem::replace(&mut self.state, ApcState::Idle) {
            ApcState::Kitty(payload) => Some(payload),
            ApcState::Idle | ApcState::Undecided => None,
        }
    }

    pub(crate) fn abort(&mut self) {
        self.state = ApcState::Idle;
        self.limit = 0;
    }
}
