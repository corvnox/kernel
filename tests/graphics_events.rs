// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::{CoreEvent, GraphicsEvent, Terminal, TerminalConfig};
use corvnox_types::CellPos;

fn term(cols: usize, rows: usize) -> Terminal {
    Terminal::new(TerminalConfig::new(cols, rows))
}

fn graphics(terminal: &mut Terminal) -> Vec<GraphicsEvent> {
    terminal
        .take_events()
        .into_iter()
        .filter_map(|event| match event {
            CoreEvent::Graphics(graphics) => Some(graphics),
            _ => None,
        })
        .collect()
}

fn snapshot(terminal: &mut Terminal) -> (Vec<String>, CellPos, Vec<CoreEvent>, Vec<Vec<u8>>) {
    let rows = terminal.screen().size().rows;
    let lines = (0..rows)
        .map(|row| terminal.screen().row_text(row))
        .collect();
    let cursor = terminal.screen().cursor();
    let events = terminal.take_events();
    let replies = terminal.take_replies();
    (lines, cursor, events, replies)
}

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

#[test]
fn graphics_events_are_chunk_boundary_independent() {
    let stream = concat!(
        "x\x1b]1337;File=inline=1:QUJD\x1b\\",
        "\x1b[2;3H\x1bP0;1;0q\"1;1;2;2~~\x1b\\",
        "\x1b[3;4H\x1b_Gi=1;AAAA\x1b\\",
        "\x1bP+q544E\x1b\\",
        "\x1bP$qm\x1b\\",
    )
    .as_bytes();

    let mut whole = term(12, 4);
    whole.feed(stream);
    let expected = snapshot(&mut whole);
    assert_eq!(expected.2.len(), 3);
    assert_eq!(expected.3.len(), 2);

    for chunk in 1..=stream.len() {
        let mut split = term(12, 4);
        for part in stream.chunks(chunk) {
            split.feed(part);
        }
        assert_eq!(snapshot(&mut split), expected, "chunk size {chunk}");
    }
}

#[test]
fn aborted_apc_and_dcs_emit_no_graphics_events() {
    let mut terminal = term(8, 2);
    terminal.feed(b"\x1bPqAAAA\x18");
    terminal.feed(b"\x1bP1;2qBBBB\x1b7");
    terminal.feed(b"\x1b_GAH4AAAA\x18");
    terminal.feed(b"\x1b_Gi=1;AAAA\x1b[1;1H");
    assert!(terminal.take_events().is_empty());
    assert!(terminal.take_replies().is_empty());

    let mut open_dcs = term(8, 2);
    open_dcs.feed(b"\x1bPqAAAA");
    assert!(open_dcs.take_events().is_empty());
    open_dcs.feed(b"\x18");
    assert!(open_dcs.take_events().is_empty());

    let mut open_apc = term(8, 2);
    open_apc.feed(b"\x1b_Gi=1;AAAA");
    assert!(open_apc.take_events().is_empty());
    open_apc.feed(b"\x18");
    assert!(open_apc.take_events().is_empty());
}

fn bounded_terminal(limit: usize) -> Terminal {
    let mut config = TerminalConfig::new(8, 2);
    config.policy.max_graphics_bytes = limit;
    Terminal::new(config)
}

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
