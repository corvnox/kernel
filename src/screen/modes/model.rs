// SPDX-License-Identifier: GPL-3.0-or-later

//! Mode state model and defaults.

use alloc::collections::BTreeMap;

/// Active mouse tracking mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MouseMode {
    /// Mouse reporting disabled.
    #[default]
    Off,
    /// X10 compatibility mode (`?9`).
    X10,
    /// VT200 normal tracking (`?1000`).
    Normal,
    /// Button-event tracking (`?1002`).
    ButtonEvent,
    /// Any-event tracking (`?1003`).
    AnyEvent,
}

/// Terminal input, display and protocol modes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Modes {
    pub(crate) application_cursor_keys: bool,
    pub(crate) application_keypad: bool,
    pub(crate) origin_mode: bool,
    pub(crate) auto_wrap: bool,
    pub(crate) insert_mode: bool,
    pub(crate) newline_mode: bool,
    pub(crate) cursor_visible: bool,
    pub(crate) cursor_blink: bool,
    pub(crate) cursor_style: u8,
    pub(crate) focus_events: bool,
    pub(crate) bracketed_paste: bool,
    pub(crate) sync_output: bool,
    pub(crate) grapheme_clustering: bool,
    pub(crate) mouse_mode: MouseMode,
    pub(crate) mouse_utf8: bool,
    pub(crate) mouse_sgr: bool,
    pub(crate) mouse_urxvt: bool,
    pub(crate) mouse_pixel: bool,
    pub(crate) left_right_margin: bool,
    pub(crate) saved: BTreeMap<u32, bool>,
}

impl Default for Modes {
    fn default() -> Self {
        Self {
            application_cursor_keys: false,
            application_keypad: false,
            origin_mode: false,
            auto_wrap: true,
            insert_mode: false,
            newline_mode: false,
            cursor_visible: true,
            cursor_blink: false,
            cursor_style: 0,
            focus_events: false,
            bracketed_paste: false,
            sync_output: false,
            grapheme_clustering: false,
            mouse_mode: MouseMode::Off,
            mouse_utf8: false,
            mouse_sgr: false,
            mouse_urxvt: false,
            mouse_pixel: false,
            left_right_margin: false,
            saved: BTreeMap::new(),
        }
    }
}
