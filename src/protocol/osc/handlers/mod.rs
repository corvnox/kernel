// SPDX-License-Identifier: GPL-3.0-or-later

//! OSC text helpers, notifications and sanitization.

mod sanitize;
mod text;

pub(super) use sanitize::{
    MAX_CLIPBOARD_BYTES, MAX_CWD_CHARS, MAX_TITLE_CHARS, MAX_URI_CHARS, parse_i32,
    safe_hyperlink_scheme, sanitize, split_once,
};
pub(super) use text::{handle_777, notification_or_progress};
