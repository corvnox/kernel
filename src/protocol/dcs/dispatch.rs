// SPDX-License-Identifier: GPL-3.0-or-later

//! DCS hook/put/unhook/abort dispatch for query sequences.

use corvnox_vt::Params;

use crate::engine::Engine;

use super::state::QueryKind;
use super::{getcap, reqss};

pub(crate) fn hook(
    engine: &mut Engine,
    params: &Params,
    intermediates: &[u8],
    private: Option<u8>,
    final_byte: u8,
) {
    let kind = if final_byte == b'q' && private.is_none() && params.is_empty() {
        if intermediates == b"+" {
            Some(QueryKind::GetCap)
        } else if intermediates == b"$" {
            Some(QueryKind::Reqss)
        } else {
            None
        }
    } else {
        None
    };
    if let Some(kind) = kind {
        engine.dcs.start(kind);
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
        QueryKind::GetCap => getcap::dispatch(engine, &payload),
        QueryKind::Reqss => reqss::dispatch(engine, &payload),
    }
}
