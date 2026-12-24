// SPDX-License-Identifier: GPL-3.0-or-later

//! Kernel events and their bounded queue.

use alloc::collections::VecDeque;
use alloc::string::String;
use alloc::vec::Vec;

/// Semantic shell mark kind from OSC 133.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellMarkKind {
    /// `OSC 133 ; A` prompt start.
    PromptStart,
    /// `OSC 133 ; B` prompt end.
    PromptEnd,
    /// `OSC 133 ; C` command start.
    CommandStart,
    /// `OSC 133 ; D` command finished.
    CommandEnd,
}

/// Events emitted by the kernel for a host or session to handle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CoreEvent {
    /// BEL was received.
    Bell,
    /// Window/tab title changed (sanitized, capped).
    TitleChanged(String),
    /// Shell reported a working directory (OSC 7, sanitized).
    CwdChanged(String),
    /// Clipboard read request (never fulfilled by the kernel).
    ClipboardRead {
        /// Clipboard selection byte (`c`, `p`, ...).
        selection: u8,
    },
    /// Clipboard write request with raw base64 payload (never written by kernel).
    ClipboardWrite {
        /// Clipboard selection byte.
        selection: u8,
        /// Raw base64 payload bytes.
        payload: Vec<u8>,
    },
    /// Desktop notification request (sanitized).
    Notification(String),
    /// Progress report (OSC 9;4): state 1..=4, optional 0..=100 percent.
    Progress {
        /// Progress state.
        state: u8,
        /// Optional progress percent.
        percent: Option<u8>,
    },
    /// Shell semantic mark (OSC 133).
    ShellMark {
        /// Mark kind.
        kind: ShellMarkKind,
        /// Exit code for `CommandEnd` when parseable.
        exit_code: Option<i32>,
    },
    /// Hyperlink target (OSC 8), with no automatic open side effect.
    Hyperlink {
        /// URI string (sanitized UTF-8).
        uri: String,
    },
}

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
        if self.queue.len() >= self.cap {
            let _ = self.queue.pop_front();
        }
        self.queue.push_back(event);
    }

    pub(crate) fn take_all(&mut self) -> Vec<CoreEvent> {
        self.queue.drain(..).collect()
    }
}
