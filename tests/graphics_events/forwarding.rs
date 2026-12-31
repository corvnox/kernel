// SPDX-License-Identifier: GPL-3.0-or-later

//! OSC 1337, Sixel and Kitty payload forwarding tests.

use corvnox_kernel::{CoreEvent, GraphicsEvent};
use corvnox_types::CellPos;

use super::fixtures::{graphics, term};

#[test]
fn osc_1337_forwards_raw_payload_and_cursor() {
    let mut terminal = term(10, 4);
    terminal.feed(b"\x1b[2;3H");
    terminal.feed(b"\x1b]1337;File=inline=1:AAAA\x07");
    assert_eq!(
        terminal.take_events(),
        vec![CoreEvent::Graphics(GraphicsEvent::Iterm2 {
            payload: b"File=inline=1:AAAA".to_vec(),
            cursor: CellPos::new(1, 2),
        })]
    );
    assert!(terminal.take_replies().is_empty());
    assert_eq!(terminal.screen().cursor(), CellPos::new(1, 2));
    assert_eq!(terminal.screen().row_text(1).trim_end(), "");

    terminal.feed(b"\x1b]1337;a=1;b=2\x1b\\");
    assert_eq!(
        graphics(&mut terminal),
        vec![GraphicsEvent::Iterm2 {
            payload: b"a=1;b=2".to_vec(),
            cursor: CellPos::new(1, 2),
        }]
    );
}

#[test]
fn dcs_sixel_forwards_params_payload_and_cursor() {
    let mut terminal = term(10, 4);
    terminal.feed(b"\x1b[3;5H");
    terminal.feed(b"\x1bP1;2;3q#0;2;100;0;0#1~~\x1b\\");
    assert_eq!(
        terminal.take_events(),
        vec![CoreEvent::Graphics(GraphicsEvent::Sixel {
            params: [1, 2, 3],
            payload: b"#0;2;100;0;0#1~~".to_vec(),
            cursor: CellPos::new(2, 4),
        })]
    );
    assert!(terminal.take_replies().is_empty());
    assert_eq!(terminal.screen().cursor(), CellPos::new(2, 4));
    assert_eq!(terminal.screen().row_text(2).trim_end(), "");

    let mut defaults = term(10, 4);
    defaults.feed(b"\x1bPqAB\x1b\\");
    assert_eq!(
        graphics(&mut defaults),
        vec![GraphicsEvent::Sixel {
            params: [0, 0, 0],
            payload: b"AB".to_vec(),
            cursor: CellPos::new(0, 0),
        }]
    );

    let mut partial = term(10, 4);
    partial.feed(b"\x1bP5qCD\x1b\\");
    assert_eq!(
        graphics(&mut partial),
        vec![GraphicsEvent::Sixel {
            params: [5, 0, 0],
            payload: b"CD".to_vec(),
            cursor: CellPos::new(0, 0),
        }]
    );
}

#[test]
fn apc_kitty_forwards_payload_including_leading_g_and_cursor() {
    let mut terminal = term(10, 4);
    terminal.feed(b"\x1b[4;6H");
    terminal.feed(b"\x1b_Ga=T,f=32;AAAA\x1b\\");
    assert_eq!(
        terminal.take_events(),
        vec![CoreEvent::Graphics(GraphicsEvent::Kitty {
            payload: b"Ga=T,f=32;AAAA".to_vec(),
            cursor: CellPos::new(3, 5),
        })]
    );
    assert!(terminal.take_replies().is_empty());
    assert_eq!(terminal.screen().cursor(), CellPos::new(3, 5));
    assert_eq!(terminal.screen().row_text(3).trim_end(), "");
}
