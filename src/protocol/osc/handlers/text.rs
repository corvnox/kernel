// SPDX-License-Identifier: GPL-3.0-or-later

//! OSC notification, progress and 777 handlers.

use alloc::string::String;

use crate::engine::Engine;
use crate::events::CoreEvent;

use super::sanitize::{MAX_NOTIFICATION_CHARS, parse_u32, sanitize, split_once};

pub(crate) fn notification_or_progress(engine: &mut Engine, payload: &[u8]) {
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

pub(crate) fn handle_777(engine: &mut Engine, payload: &[u8]) {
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
