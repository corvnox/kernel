// SPDX-License-Identifier: GPL-3.0-or-later

//! OSC dispatch into policy events and palette operations.

use crate::engine::Engine;
use crate::events::{CoreEvent, GraphicsEvent, ShellMarkKind};

use super::{color, handlers};

pub(crate) fn dispatch(engine: &mut Engine, number: u32, payload: &[u8]) {
    match number {
        0..=2 => engine
            .events
            .push(CoreEvent::TitleChanged(handlers::sanitize(
                payload,
                handlers::MAX_TITLE_CHARS,
            ))),
        4 | 10 | 11 | 12 | 104 | 105 | 110 | 111 | 112 => {
            color::dispatch(engine, number, payload);
        }
        7 => engine.events.push(CoreEvent::CwdChanged(handlers::sanitize(
            payload,
            handlers::MAX_CWD_CHARS,
        ))),
        8 => handle_hyperlink(engine, payload),
        9 => handlers::notification_or_progress(engine, payload),
        52 => handle_clipboard(engine, payload),
        133 => handle_shell_mark(engine, payload),
        777 => handlers::handle_777(engine, payload),
        1337 => handle_iterm2_graphics(engine, payload),
        _ => {}
    }
}

fn handle_hyperlink(engine: &mut Engine, payload: &[u8]) {
    let Some((_, uri_bytes)) = handlers::split_once(payload, b';') else {
        return;
    };
    let uri = handlers::sanitize(uri_bytes, handlers::MAX_URI_CHARS);
    if !uri.is_empty() && handlers::safe_hyperlink_scheme(&uri) {
        engine.events.push(CoreEvent::Hyperlink { uri });
    }
}

fn handle_clipboard(engine: &mut Engine, payload: &[u8]) {
    let Some((selection_bytes, data)) = handlers::split_once(payload, b';') else {
        return;
    };
    let selection = selection_bytes.first().copied().unwrap_or(b'c');
    if !valid_clipboard_selection(selection) {
        return;
    }
    if data == b"?" {
        engine.events.push(CoreEvent::ClipboardRead { selection });
    } else if data.len() <= handlers::MAX_CLIPBOARD_BYTES {
        engine.events.push(CoreEvent::ClipboardWrite {
            selection,
            payload: data.to_vec(),
        });
    }
}

fn handle_shell_mark(engine: &mut Engine, payload: &[u8]) {
    let Some(kind_byte) = payload.first().copied() else {
        return;
    };
    let kind = match kind_byte {
        b'A' => ShellMarkKind::PromptStart,
        b'B' => ShellMarkKind::PromptEnd,
        b'C' => ShellMarkKind::CommandStart,
        b'D' => ShellMarkKind::CommandEnd,
        _ => return,
    };
    let exit_code = if kind == ShellMarkKind::CommandEnd {
        payload.strip_prefix(b"D;").and_then(handlers::parse_i32)
    } else {
        None
    };
    engine.events.push(CoreEvent::ShellMark { kind, exit_code });
}

fn handle_iterm2_graphics(engine: &mut Engine, payload: &[u8]) {
    if !engine.policy.graphics || payload.len() > engine.policy.max_graphics_bytes {
        return;
    }
    let cursor = engine.screen.cursor();
    engine
        .events
        .push(CoreEvent::Graphics(GraphicsEvent::Iterm2 {
            payload: payload.to_vec(),
            cursor,
        }));
}

fn valid_clipboard_selection(selection: u8) -> bool {
    matches!(selection, b'c' | b'p' | b'q' | b's' | b'0'..=b'7')
}
