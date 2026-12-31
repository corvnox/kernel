// SPDX-License-Identifier: GPL-3.0-or-later

//! Existing OSC/DCS queries plus default large payload forwarding.

use corvnox_kernel::{CoreEvent, GraphicsEvent};
use corvnox_types::CellPos;

use super::fixtures::{graphics, term};

#[test]
fn existing_osc_and_dcs_queries_still_work_with_graphics() {
    let mut terminal = term(8, 4);
    terminal.feed(b"\x1b]1337;File=inline=1:AAAA\x07");
    terminal.feed(b"\x1bP+q544E\x1b\\");
    terminal.feed(b"\x1bP$qm\x1b\\");
    terminal.feed(b"\x1bP1;2;3qAB\x1b\\");
    assert_eq!(
        terminal.take_events(),
        vec![
            CoreEvent::Graphics(GraphicsEvent::Iterm2 {
                payload: b"File=inline=1:AAAA".to_vec(),
                cursor: CellPos::new(0, 0),
            }),
            CoreEvent::Graphics(GraphicsEvent::Sixel {
                params: [1, 2, 3],
                payload: b"AB".to_vec(),
                cursor: CellPos::new(0, 0),
            }),
        ]
    );
    assert_eq!(
        terminal.take_replies(),
        vec![
            b"\x1bP1+r544E=636F72766E6F78\x1b\\".to_vec(),
            b"\x1bP1$r0m\x1b\\".to_vec(),
        ]
    );
}

#[test]
fn default_limits_forward_large_payloads() {
    let payload = vec![b'A'; 128 * 1024];

    let mut osc = term(8, 2);
    osc.feed(b"\x1b]1337;");
    osc.feed(&payload);
    osc.feed(b"\x07");
    assert_eq!(
        graphics(&mut osc),
        vec![GraphicsEvent::Iterm2 {
            payload: payload.clone(),
            cursor: CellPos::new(0, 0),
        }]
    );

    let mut sixel = term(8, 2);
    sixel.feed(b"\x1bPq");
    sixel.feed(&payload);
    sixel.feed(b"\x1b\\");
    assert_eq!(
        graphics(&mut sixel),
        vec![GraphicsEvent::Sixel {
            params: [0, 0, 0],
            payload: payload.clone(),
            cursor: CellPos::new(0, 0),
        }]
    );

    let mut kitty = term(8, 2);
    kitty.feed(b"\x1b_G");
    kitty.feed(&payload);
    kitty.feed(b"\x1b\\");
    let mut expected = vec![b'G'];
    expected.extend_from_slice(&payload);
    assert_eq!(
        graphics(&mut kitty),
        vec![GraphicsEvent::Kitty {
            payload: expected,
            cursor: CellPos::new(0, 0),
        }]
    );
}
