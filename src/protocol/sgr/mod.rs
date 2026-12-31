// SPDX-License-Identifier: GPL-3.0-or-later

//! Select Graphic Rendition (SGR) parsing and attribute updates.

mod apply;
mod color;
mod rules;

pub(crate) use apply::apply;
