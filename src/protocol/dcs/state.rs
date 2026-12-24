// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded capture state for XTGETTCAP and DECRQSS payloads.

use alloc::vec::Vec;

/// Maximum bytes retained for a single DCS query payload.
pub(crate) const MAX_QUERY_PAYLOAD_BYTES: usize = 4096;

/// Query kind recognised from the DCS header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum QueryKind {
    /// `DCS + q <hex-name>[;<hex-name>...] ST` (XTGETTCAP).
    GetCap,
    /// `DCS $ q <setting> ST` (DECRQSS).
    Reqss,
}

/// Capture buffer that is active only for the exact query DCS headers.
pub(crate) struct DcsCapture {
    kind: Option<QueryKind>,
    payload: Vec<u8>,
}

impl DcsCapture {
    pub(crate) fn new() -> Self {
        Self {
            kind: None,
            payload: Vec::new(),
        }
    }

    pub(crate) fn start(&mut self, kind: QueryKind) {
        self.kind = Some(kind);
        self.payload.clear();
    }

    pub(crate) fn reset(&mut self) {
        self.kind = None;
        self.payload.clear();
    }

    pub(crate) fn put(&mut self, byte: u8) {
        if self.kind.is_none() {
            return;
        }
        if self.payload.len() >= MAX_QUERY_PAYLOAD_BYTES {
            self.reset();
            return;
        }
        self.payload.push(byte);
    }

    pub(crate) fn finish(&mut self) -> Option<(QueryKind, Vec<u8>)> {
        let kind = self.kind.take()?;
        let payload = core::mem::take(&mut self.payload);
        Some((kind, payload))
    }
}
