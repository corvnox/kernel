// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded FIFO event queue with scroll coalescing.

use alloc::collections::VecDeque;
use alloc::vec::Vec;

use super::core::CoreEvent;

/// Bounded FIFO queue of kernel events. Oldest events are dropped first.
#[derive(Clone, Debug)]
pub(crate) struct EventQueue {
    queue: VecDeque<CoreEvent>,
    cap: usize,
}

impl EventQueue {
    pub(crate) fn new(cap: usize) -> Self {
        Self {
            queue: VecDeque::new(),
            cap,
        }
    }

    pub(crate) fn push(&mut self, event: CoreEvent) {
        if self.cap == 0 {
            return;
        }
        if let CoreEvent::Scroll { delta_rows } = event {
            if delta_rows == 0 {
                return;
            }
            if let Some(CoreEvent::Scroll { delta_rows: last }) = self.queue.back_mut() {
                *last = last.saturating_add(delta_rows);
                if *last == 0 {
                    let _ = self.queue.pop_back();
                }
                return;
            }
            if self.queue.len() >= self.cap {
                let _ = self.queue.pop_front();
            }
            self.queue.push_back(CoreEvent::Scroll { delta_rows });
            return;
        }
        if self.queue.len() >= self.cap {
            let _ = self.queue.pop_front();
        }
        self.queue.push_back(event);
    }

    pub(crate) fn take_all(&mut self) -> Vec<CoreEvent> {
        self.queue.drain(..).collect()
    }
}
