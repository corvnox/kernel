// SPDX-License-Identifier: GPL-3.0-or-later

//! OSC payload sanitization, splitting and numeric parsing.

use alloc::string::String;

pub(crate) const MAX_TITLE_CHARS: usize = 512;
pub(crate) const MAX_CWD_CHARS: usize = 4096;
pub(crate) const MAX_URI_CHARS: usize = 1024;
pub(crate) const MAX_NOTIFICATION_CHARS: usize = 512;
pub(crate) const MAX_CLIPBOARD_BYTES: usize = 8192;

pub(crate) fn sanitize(bytes: &[u8], max_chars: usize) -> String {
    let lossy = String::from_utf8_lossy(bytes);
    let mut output = String::new();
    for ch in lossy
        .chars()
        .filter(|ch| {
            !ch.is_control()
                && *ch != '\u{7f}'
                && !matches!(
                    ch,
                    '\u{200B}'..='\u{200F}'
                        | '\u{2028}'..='\u{202E}'
                        | '\u{2060}'..='\u{2064}'
                        | '\u{2066}'..='\u{206F}'
                        | '\u{FEFF}'
                )
        })
        .take(max_chars)
    {
        output.push(ch);
    }
    output
}

pub(crate) fn split_once(bytes: &[u8], separator: u8) -> Option<(&[u8], &[u8])> {
    let position = bytes.iter().position(|byte| *byte == separator)?;
    let left = bytes.get(..position)?;
    let right = bytes.get(position.saturating_add(1)..)?;
    Some((left, right))
}

pub(crate) fn parse_u32(bytes: &[u8]) -> Option<u32> {
    core::str::from_utf8(bytes).ok()?.parse::<u32>().ok()
}

pub(crate) fn parse_i32(bytes: &[u8]) -> Option<i32> {
    core::str::from_utf8(bytes).ok()?.parse::<i32>().ok()
}

pub(crate) fn safe_hyperlink_scheme(uri: &str) -> bool {
    let Some(colon) = uri.find(':') else {
        return false;
    };
    let scheme = match uri.get(..colon) {
        Some(value) if !value.is_empty() && value.len() <= 16 => value,
        _ => return false,
    };
    let mut bytes = scheme.bytes();
    let Some(first) = bytes.next() else {
        return false;
    };
    if !first.is_ascii_alphabetic() {
        return false;
    }
    if !bytes.all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.')) {
        return false;
    }
    scheme.eq_ignore_ascii_case("http")
        || scheme.eq_ignore_ascii_case("https")
        || scheme.eq_ignore_ascii_case("mailto")
}
