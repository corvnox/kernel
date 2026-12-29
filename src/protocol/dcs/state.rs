// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded capture state for XTGETTCAP, DECRQSS and Sixel payloads.

use alloc::vec::Vec;

/// Maximum bytes retained for a single DCS query payload.
pub(crate) const MAX_QUERY_PAYLOAD_BYTES: usize = 4096;

/// Capture kind recognised from the DCS header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CaptureKind {
    /// `DCS + q <hex-name>[;<hex-name>...] ST` (XTGETTCAP).
    GetCap,
    /// `DCS $ q <setting> ST` (DECRQSS).
    Reqss,
    /// `DCS P1;P2;P3 q <payload> ST` Sixel graphics.
    Sixel([u32; 3]),
}

/// Capture buffer that is active only for recognised DCS headers.
pub(crate) struct DcsCapture {
    kind: Option<CaptureKind>,
    payload: Vec<u8>,
    limit: usize,
}

impl DcsCapture {
    pub(crate) fn new() -> Self {
        Self {
            kind: None,
            payload: Vec::new(),
            limit: 0,
        }
    }

    pub(crate) fn start(&mut self, kind: CaptureKind, graphics_limit: usize) {
        self.kind = Some(kind);
        self.payload.clear();
        self.limit = match kind {
            CaptureKind::GetCap | CaptureKind::Reqss => MAX_QUERY_PAYLOAD_BYTES,
            CaptureKind::Sixel(_) => graphics_limit,
        };
    }

    pub(crate) fn reset(&mut self) {
        self.kind = None;
        self.payload.clear();
        self.limit = 0;
    }

    pub(crate) fn put(&mut self, byte: u8) {
        if self.kind.is_none() {
            return;
        }
        if self.payload.len() >= self.limit {
            self.reset();
            return;
        }
        self.payload.push(byte);
    }

    pub(crate) fn finish(&mut self) -> Option<(CaptureKind, Vec<u8>)> {
        let kind = self.kind.take()?;
        self.limit = 0;
        let payload = core::mem::take(&mut self.payload);
        Some((kind, payload))
    }
}
