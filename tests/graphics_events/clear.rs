// SPDX-License-Identifier: GPL-3.0-or-later

//! Graphics clear on full erase/reset and scroll event tests.

use corvnox_kernel::{CoreEvent, GraphicsEvent, Terminal, TerminalConfig};

use super::fixtures::{graphics, term};

#[test]
fn full_display_erase_and_hard_reset_emit_graphics_clear() {
    let mut full = term(8, 2);
    full.feed(b"\x1b[2J");
    assert_eq!(graphics(&mut full), vec![GraphicsEvent::Clear]);

    let mut scrollback = term(8, 2);
    scrollback.feed(b"\x1b[3J");
    assert_eq!(graphics(&mut scrollback), vec![GraphicsEvent::Clear]);

    let mut partial = term(8, 2);
    partial.feed(b"\x1b[1J");
    assert!(graphics(&mut partial).is_empty());

    let mut reset = term(8, 2);
    reset.feed(b"\x1bc");
    assert_eq!(graphics(&mut reset), vec![GraphicsEvent::Clear]);

    let mut config = TerminalConfig::new(8, 2);
    config.policy.graphics = false;
    let mut disabled = Terminal::new(config);
    disabled.feed(b"\x1b[2J");
    assert!(disabled.take_events().is_empty());
}

#[test]
fn scroll_events_follow_full_screen_scroll_when_enabled() {
    let mut config = TerminalConfig::new(4, 2);
    config.policy.scroll_events = true;
    let mut terminal = Terminal::new(config);
    terminal.feed(b"a\r\nb\r\nc\r\nd");
    assert_eq!(
        terminal.take_events(),
        vec![CoreEvent::Scroll { delta_rows: -2 }]
    );

    let mut disabled = term(4, 2);
    disabled.feed(b"a\r\nb\r\nc\r\nd");
    assert!(disabled.take_events().is_empty());

    let mut reverse = Terminal::new({
        let mut config = TerminalConfig::new(4, 2);
        config.policy.scroll_events = true;
        config
    });
    reverse.feed(b"\x1b[H\x1bM");
    assert_eq!(
        reverse.take_events(),
        vec![CoreEvent::Scroll { delta_rows: 1 }]
    );
}
