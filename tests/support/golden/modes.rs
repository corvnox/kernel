// SPDX-License-Identifier: GPL-3.0-or-later

//! Public mode getters captured as a comparable plain data snapshot.

use corvnox_kernel::{Modes, MouseMode};

/// Public mode getters captured as a comparable plain data snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModeSnapshot {
    pub application_cursor_keys: bool,
    pub application_keypad: bool,
    pub origin_mode: bool,
    pub auto_wrap: bool,
    pub insert_mode: bool,
    pub newline_mode: bool,
    pub cursor_visible: bool,
    pub cursor_blink: bool,
    pub cursor_style: u8,
    pub focus_events: bool,
    pub bracketed_paste: bool,
    pub sync_output: bool,
    pub grapheme_clustering: bool,
    pub mouse_mode: MouseMode,
    pub mouse_utf8: bool,
    pub mouse_sgr: bool,
    pub mouse_urxvt: bool,
    pub mouse_pixel: bool,
    pub left_right_margin: bool,
}

impl Default for ModeSnapshot {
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
        }
    }
}

impl From<&Modes> for ModeSnapshot {
    fn from(modes: &Modes) -> Self {
        Self {
            application_cursor_keys: modes.application_cursor_keys(),
            application_keypad: modes.application_keypad(),
            origin_mode: modes.origin_mode(),
            auto_wrap: modes.auto_wrap(),
            insert_mode: modes.insert_mode(),
            newline_mode: modes.newline_mode(),
            cursor_visible: modes.cursor_visible(),
            cursor_blink: modes.cursor_blink(),
            cursor_style: modes.cursor_style(),
            focus_events: modes.focus_events(),
            bracketed_paste: modes.bracketed_paste(),
            sync_output: modes.sync_output(),
            grapheme_clustering: modes.grapheme_clustering(),
            mouse_mode: modes.mouse_mode(),
            mouse_utf8: modes.mouse_utf8(),
            mouse_sgr: modes.mouse_sgr(),
            mouse_urxvt: modes.mouse_urxvt(),
            mouse_pixel: modes.mouse_pixel(),
            left_right_margin: modes.left_right_margin(),
        }
    }
}
