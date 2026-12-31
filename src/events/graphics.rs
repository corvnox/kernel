// SPDX-License-Identifier: GPL-3.0-or-later

//! Graphics payload events and shell mark kinds.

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
