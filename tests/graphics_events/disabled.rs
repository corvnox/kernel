// SPDX-License-Identifier: GPL-3.0-or-later

//! Graphics policy-off and non-Kitty APC behavior tests.

use corvnox_kernel::{CoreEvent, GraphicsEvent, Terminal, TerminalConfig};
use corvnox_types::CellPos;

use super::fixtures::{graphics, term};

#[test]
fn graphics_policy_disabled_ignores_all_three() {
    let mut config = TerminalConfig::new(8, 2);
    config.policy.graphics = false;
    let mut terminal = Terminal::new(config);
    terminal.feed(b"\x1b]1337;File=inline=1:AAAA\x07");
    terminal.feed(b"\x1bP1;2;3q#0;2;100;0;0#1~~\x1b\\");
    terminal.feed(b"\x1b_Gi=1;AAAA\x1b\\");
    assert!(terminal.take_events().is_empty());
    assert!(terminal.take_replies().is_empty());
    assert_eq!(terminal.screen().row_text(0).trim_end(), "");

    terminal.feed(b"\x07");
    assert_eq!(terminal.take_events(), vec![CoreEvent::Bell]);
    terminal.feed(b"\x1bP+q5463\x1b\\");
    assert_eq!(
        terminal.take_replies(),
        vec![b"\x1bP1+r5463\x1b\\".to_vec()]
    );
}

#[test]
fn non_kitty_apc_is_ignored() {
    let mut terminal = term(8, 2);
    terminal.feed(b"\x1b_Xpayload\x1b\\");
    terminal.feed(b"\x1b_AG1234\x1b\\");
    terminal.feed(b"\x1b_\x1b\\");
    assert!(terminal.take_events().is_empty());
    assert!(terminal.take_replies().is_empty());
    assert_eq!(terminal.screen().row_text(0).trim_end(), "");

    terminal.feed(b"\x1b_Gok\x1b\\");
    assert_eq!(
        graphics(&mut terminal),
        vec![GraphicsEvent::Kitty {
            payload: b"Gok".to_vec(),
            cursor: CellPos::new(0, 0),
        }]
    );
}
