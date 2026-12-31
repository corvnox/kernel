// SPDX-License-Identifier: GPL-3.0-or-later

//! Primary-screen reflow on resize: join wrapped rows, rewrap and repack.

mod combined;
mod finish;
mod primary;

pub(crate) use primary::resize_primary;
