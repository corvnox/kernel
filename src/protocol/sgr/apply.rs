// SPDX-License-Identifier: GPL-3.0-or-later

//! SGR parameter walk dispatching to attribute and colour updates.

use corvnox_vt::Params;

use crate::engine::Engine;

use super::color::{parse_colon_color, parse_semicolon_color};
use super::rules::{apply_simple, underline_style};

pub(crate) fn apply(engine: &mut Engine, params: &Params) {
    let attrs = &mut engine.screen.attrs;
    let mut index = 0;
    while index < params.len() {
        let Some(values) = params.get(index) else {
            break;
        };
        let code = values.first().copied().unwrap_or(0);
        match code {
            38 | 48 | 58 => {
                let (spec, consumed) = if values.len() > 1 {
                    (parse_colon_color(values), 1)
                } else {
                    parse_semicolon_color(params, index)
                };
                if let Some(spec) = spec {
                    match code {
                        38 => attrs.fg = spec,
                        48 => attrs.bg = spec,
                        58 => attrs.underline_color = Some(spec),
                        _ => {}
                    }
                }
                index = index.saturating_add(consumed.max(1));
            }
            4 => {
                attrs.underline = underline_style(values.get(1).copied().unwrap_or(1));
                index = index.saturating_add(1);
            }
            _ => {
                apply_simple(attrs, code);
                index = index.saturating_add(1);
            }
        }
    }
}
