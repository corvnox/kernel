// SPDX-License-Identifier: GPL-3.0-or-later

//! DCS hook/put/unhook/abort dispatch for query and Sixel sequences.

use corvnox_vt::Params;

use crate::engine::Engine;
use crate::events::{CoreEvent, GraphicsEvent};

use super::state::CaptureKind;
use super::{getcap, reqss};

pub(crate) fn hook(
    engine: &mut Engine,
    params: &Params,
    intermediates: &[u8],
    private: Option<u8>,
    final_byte: u8,
) {
    let kind = if final_byte == b'q' && private.is_none() {
        if intermediates.is_empty() {
            if engine.policy.graphics {
                Some(CaptureKind::Sixel([
                    params.value(0, 0),
                    params.value(1, 0),
                    params.value(2, 0),
                ]))
            } else {
                None
            }
        } else if params.is_empty() && intermediates == b"+" {
            Some(CaptureKind::GetCap)
        } else if params.is_empty() && intermediates == b"$" {
            Some(CaptureKind::Reqss)
        } else {
            None
        }
    } else {
        None
    };
    if let Some(kind) = kind {
        let graphics_limit = engine.policy.max_graphics_bytes;
        engine.dcs.start(kind, graphics_limit);
    } else {
        engine.dcs.reset();
    }
}

pub(crate) fn put(engine: &mut Engine, byte: u8) {
    engine.dcs.put(byte);
}

pub(crate) fn abort(engine: &mut Engine) {
    engine.dcs.reset();
}

pub(crate) fn unhook(engine: &mut Engine) {
    let Some((kind, payload)) = engine.dcs.finish() else {
        return;
    };
    match kind {
        CaptureKind::GetCap => getcap::dispatch(engine, &payload),
        CaptureKind::Reqss => reqss::dispatch(engine, &payload),
        CaptureKind::Sixel(params) => {
            let cursor = engine.screen.cursor();
            engine
                .events
                .push(CoreEvent::Graphics(GraphicsEvent::Sixel {
                    params,
                    payload,
                    cursor,
                }));
        }
    }
}
