// SPDX-License-Identifier: GPL-3.0-or-later

//! Core kernel event enum.

use alloc::string::String;
use alloc::vec::Vec;

use super::graphics::{GraphicsEvent, ShellMarkKind};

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
