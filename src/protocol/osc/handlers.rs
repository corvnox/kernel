// SPDX-License-Identifier: GPL-3.0-or-later

//! OSC text helpers, notifications and sanitization.

use alloc::string::String;

use crate::engine::Engine;
use crate::events::CoreEvent;

pub(super) const MAX_TITLE_CHARS: usize = 512;
pub(super) const MAX_CWD_CHARS: usize = 4096;
pub(super) const MAX_URI_CHARS: usize = 1024;
pub(super) const MAX_NOTIFICATION_CHARS: usize = 512;
pub(super) const MAX_CLIPBOARD_BYTES: usize = 8192;

pub(super) fn notification_or_progress(engine: &mut Engine, payload: &[u8]) {
    if let Some(rest) = payload.strip_prefix(b"4;") {
        let (state_bytes, percent_bytes) = match split_once(rest, b';') {
            Some((state, percent)) => (state, Some(percent)),
            None => (rest, None),
        };
        let Some(state) = parse_u32(state_bytes).and_then(|value| u8::try_from(value).ok()) else {
            return;
        };
        if state > 4 {
            return;
        }
        let percent = percent_bytes
            .and_then(parse_u32)
            .and_then(|value| u8::try_from(value).ok())
            .filter(|value| *value <= 100);
        engine.events.push(CoreEvent::Progress { state, percent });
        return;
    }
    engine.events.push(CoreEvent::Notification(sanitize(
        payload,
        MAX_NOTIFICATION_CHARS,
    )));
}

pub(super) fn handle_777(engine: &mut Engine, payload: &[u8]) {
    let Some((prefix, rest)) = split_once(payload, b';') else {
        return;
    };
    if prefix != b"notify" {
        return;
    }
    let (title, body) = match split_once(rest, b';') {
        Some((title, body)) => (
            sanitize(title, MAX_NOTIFICATION_CHARS),
            sanitize(body, MAX_NOTIFICATION_CHARS),
        ),
        None => (String::new(), sanitize(rest, MAX_NOTIFICATION_CHARS)),
    };
    let text = if title.is_empty() {
        body
    } else if body.is_empty() {
        title
    } else {
        let mut combined = title;
        combined.push_str(": ");
        combined.push_str(&body);
        combined
    };
    let text: String = text.chars().take(MAX_NOTIFICATION_CHARS).collect();
    engine.events.push(CoreEvent::Notification(text));
}

pub(super) fn sanitize(bytes: &[u8], max_chars: usize) -> String {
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

pub(super) fn split_once(bytes: &[u8], separator: u8) -> Option<(&[u8], &[u8])> {
    let position = bytes.iter().position(|byte| *byte == separator)?;
    let left = bytes.get(..position)?;
    let right = bytes.get(position.saturating_add(1)..)?;
    Some((left, right))
}

pub(super) fn parse_u32(bytes: &[u8]) -> Option<u32> {
    core::str::from_utf8(bytes).ok()?.parse::<u32>().ok()
}

pub(super) fn parse_i32(bytes: &[u8]) -> Option<i32> {
    core::str::from_utf8(bytes).ok()?.parse::<i32>().ok()
}

pub(super) fn safe_hyperlink_scheme(uri: &str) -> bool {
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
