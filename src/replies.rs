// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded queue of protocol replies that must be written to the PTY input.

use alloc::collections::VecDeque;
use alloc::vec::Vec;

/// Bounded FIFO queue of raw reply byte strings. Oldest replies are dropped first.
#[derive(Clone, Debug)]
pub(crate) struct ReplyQueue {
    queue: VecDeque<Vec<u8>>,
    cap: usize,
}

impl ReplyQueue {
    pub(crate) fn new(cap: usize) -> Self {
        Self {
            queue: VecDeque::new(),
            cap,
        }
    }

    pub(crate) fn push(&mut self, reply: Vec<u8>) {
        if self.cap == 0 {
            return;
        }
        if self.queue.len() >= self.cap {
            let _ = self.queue.pop_front();
        }
        self.queue.push_back(reply);
    }

    pub(crate) fn take_all(&mut self) -> Vec<Vec<u8>> {
        self.queue.drain(..).collect()
    }
}
