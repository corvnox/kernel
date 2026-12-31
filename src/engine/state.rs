// SPDX-License-Identifier: GPL-3.0-or-later

//! Internal terminal engine state and reply budget.

use alloc::vec::Vec;

use crate::config::{Policy, TerminalConfig};
use crate::events::{CoreEvent, EventQueue};
use crate::protocol::dcs::DcsCapture;
use crate::replies::ReplyQueue;
use crate::screen::Screen;

use super::apc::ApcCapture;

const EVENT_QUEUE_CAPACITY: usize = 256;
const REPLY_QUEUE_CAPACITY: usize = 64;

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
