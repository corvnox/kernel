// SPDX-License-Identifier: GPL-3.0-or-later

//! Large payload policy boundary test.

use corvnox_kernel::GraphicsEvent;
use corvnox_types::CellPos;

use super::fixtures::{bounded_terminal, graphics};

#[test]
fn payload_over_policy_limit_is_dropped_without_panic() {
    let mut osc = bounded_terminal(8);
    osc.feed(b"\x1b]1337;12345678\x07");
    assert_eq!(
        graphics(&mut osc),
        vec![GraphicsEvent::Iterm2 {
            payload: b"12345678".to_vec(),
            cursor: CellPos::new(0, 0),
        }]
    );
    osc.feed(b"\x1b]1337;123456789\x07");
    assert!(osc.take_events().is_empty());
    assert!(osc.take_replies().is_empty());
    osc.feed(b"Z");
    assert_eq!(osc.screen().row_text(0).trim_end(), "Z");

    let mut sixel = bounded_terminal(8);
    sixel.feed(b"\x1bPq12345678\x1b\\");
    assert_eq!(
        graphics(&mut sixel),
        vec![GraphicsEvent::Sixel {
            params: [0, 0, 0],
            payload: b"12345678".to_vec(),
            cursor: CellPos::new(0, 0),
        }]
    );
    sixel.feed(b"\x1bPq123456789\x1b\\");
    assert!(sixel.take_events().is_empty());
    assert!(sixel.take_replies().is_empty());
    sixel.feed(b"Z");
    assert_eq!(sixel.screen().row_text(0).trim_end(), "Z");

    let mut kitty = bounded_terminal(8);
    kitty.feed(b"\x1b_G1234567\x1b\\");
    assert_eq!(
        graphics(&mut kitty),
        vec![GraphicsEvent::Kitty {
            payload: b"G1234567".to_vec(),
            cursor: CellPos::new(0, 0),
        }]
    );
    kitty.feed(b"\x1b_G12345678\x1b\\");
    assert!(kitty.take_events().is_empty());
    assert!(kitty.take_replies().is_empty());
    kitty.feed(b"Z");
    assert_eq!(kitty.screen().row_text(0).trim_end(), "Z");
}
