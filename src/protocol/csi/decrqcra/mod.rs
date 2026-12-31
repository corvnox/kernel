// SPDX-License-Identifier: GPL-3.0-or-later

//! DECRQCRA (`CSI Pi ; Pg ; Pt ; Pl ; Pb ; Pr * y`) screen checksum.

mod checksum;
mod weight;

pub(crate) use checksum::dispatch;
