// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared CSI numeric argument helper.

use corvnox_vt::Params;

pub(crate) fn arg(params: &Params, index: usize, default: usize) -> usize {
    let fallback = u32::try_from(default).unwrap_or(u32::MAX);
    let raw = params.value(index, fallback);
    usize::try_from(raw).unwrap_or(usize::MAX)
}
