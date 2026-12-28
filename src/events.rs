// SPDX-License-Identifier: GPL-3.0-or-later

//! Kernel events and their bounded queue.

use alloc::collections::VecDeque;
use alloc::string::String;
use alloc::vec::Vec;

use corvnox_types::CellPos;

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

/// Raw graphics payload forwarded unchanged to the host/session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GraphicsEvent {
    /// OSC 1337 payload after `1337;` (e.g. `File=...`), cursor `(row,col)`.
    Iterm2 {
        /// Raw OSC 1337 payload bytes.
        payload: Vec<u8>,
        /// Screen cursor when the OSC completed.
        cursor: CellPos,
    },
    /// DCS `P1;P2;P3 q <payload> ST` Sixel image at cursor.
    Sixel {
        /// Sixel header parameters `P1;P2;P3` (missing values default to 0).
        params: [u32; 3],
        /// Raw Sixel payload bytes.
        payload: Vec<u8>,
        /// Screen cursor when the DCS completed.
        cursor: CellPos,
    },
    /// APC payload including its leading `G` byte (Kitty graphics), cursor.
    Kitty {
        /// Raw APC payload bytes, including the leading `G`.
        payload: Vec<u8>,
        /// Screen cursor when the APC completed.
        cursor: CellPos,
    },
    /// Full display erase or hard reset: drop all image placements/images.
    Clear,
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
    /// Bounded raw graphics payload (OSC 1337, Sixel, Kitty APC).
    Graphics(GraphicsEvent),
    /// Full-screen content scrolled: positive rows moved down, negative up.
    Scroll {
        /// Signed row delta to apply to scroll-anchored graphics placements.
        delta_rows: i32,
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
