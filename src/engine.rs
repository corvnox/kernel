// SPDX-License-Identifier: GPL-3.0-or-later

//! Sink state that receives parser actions: screen, events, replies and policy.

use alloc::vec::Vec;

use crate::config::{Policy, TerminalConfig};
use crate::events::{CoreEvent, EventQueue};
use crate::protocol::dcs::DcsCapture;
use crate::replies::ReplyQueue;
use crate::screen::Screen;

const EVENT_QUEUE_CAPACITY: usize = 256;
const REPLY_QUEUE_CAPACITY: usize = 64;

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
    fn new() -> Self {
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

/// Internal engine behind [`crate::Terminal`].
pub(crate) struct Engine {
    pub(crate) screen: Screen,
    pub(crate) events: EventQueue,
    pub(crate) replies: ReplyQueue,
    pub(crate) policy: Policy,
    pub(crate) dcs: DcsCapture,
    pub(crate) apc: ApcCapture,
    replies_this_feed: usize,
}

impl Engine {
    pub(crate) fn new(config: TerminalConfig) -> Self {
        Self {
            screen: Screen::new(config.cols, config.rows, config.scrollback_lines),
            events: EventQueue::new(EVENT_QUEUE_CAPACITY),
            replies: ReplyQueue::new(REPLY_QUEUE_CAPACITY),
            policy: config.policy,
            dcs: DcsCapture::new(),
            apc: ApcCapture::new(),
            replies_this_feed: 0,
        }
    }

    pub(crate) fn take_events(&mut self) -> Vec<CoreEvent> {
        self.events.take_all()
    }

    pub(crate) fn take_replies(&mut self) -> Vec<Vec<u8>> {
        self.replies.take_all()
    }

    pub(crate) fn begin_feed(&mut self) {
        self.replies_this_feed = 0;
    }

    pub(crate) fn flush_scroll(&mut self) {
        let delta_rows = self.screen.take_scroll_delta();
        if delta_rows != 0 && self.policy.scroll_events {
            self.events.push(CoreEvent::Scroll { delta_rows });
        }
    }

    pub(crate) fn reply_budget_exhausted(&self) -> bool {
        self.replies_this_feed >= self.policy.max_replies_per_feed
    }

    pub(crate) fn push_reply(&mut self, reply: Vec<u8>) {
        if self.reply_budget_exhausted() {
            return;
        }
        self.replies_this_feed = self.replies_this_feed.saturating_add(1);
        self.replies.push(reply);
    }
}
