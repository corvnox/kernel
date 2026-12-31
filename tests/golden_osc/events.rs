// SPDX-License-Identifier: GPL-3.0-or-later

//! OSC event ordering snapshot test.

use corvnox_kernel::{CoreEvent, ShellMarkKind, Terminal, TerminalConfig};
use corvnox_types::{CellPos, Rgb8};

use crate::stream::osc_stream;
use crate::support::{ModeSnapshot, Snapshot, assert_chunk_invariant, snapshot};

#[test]
fn osc_events_are_sanitized_and_ordered_snapshot() {
    let config = TerminalConfig::new(8, 3);
    let stream = osc_stream();
    assert_chunk_invariant(&config, stream);

    let mut terminal = Terminal::new(config);
    terminal.feed(stream);
    let expected_events = vec![
        CoreEvent::TitleChanged("Hello".into()),
        CoreEvent::CwdChanged("file://host/tmp".into()),
        CoreEvent::Hyperlink {
            uri: "https://example.test/x".into(),
        },
        CoreEvent::Notification("build done".into()),
        CoreEvent::Progress {
            state: 2,
            percent: Some(75),
        },
        CoreEvent::Progress {
            state: 0,
            percent: None,
        },
        CoreEvent::Notification("noteok".into()),
        CoreEvent::ShellMark {
            kind: ShellMarkKind::PromptStart,
            exit_code: None,
        },
        CoreEvent::ShellMark {
            kind: ShellMarkKind::CommandEnd,
            exit_code: Some(7),
        },
        CoreEvent::Notification("Title: Body".into()),
        CoreEvent::ClipboardRead { selection: b'c' },
        CoreEvent::ClipboardWrite {
            selection: b'p',
            payload: b"c2VjcmV0".to_vec(),
        },
    ];
    let expected_replies = vec![
        b"\x1b]4;1;rgb:1010/2020/3030\x1b\\".to_vec(),
        b"\x1b]10;rgb:d0d0/d0d0/d0d0\x1b\\".to_vec(),
        b"\x1b]11;rgb:0000/0000/0000\x1b\\".to_vec(),
        b"\x1b]12;rgb:ffff/ffff/ffff\x1b\\".to_vec(),
        b"\x1bP>|corvnox-kernel(0.1.0)\x1b\\".to_vec(),
        b"\x1b[?1;2c".to_vec(),
        b"\x1b[0n".to_vec(),
        b"\x1b[2;3R".to_vec(),
    ];
    assert_eq!(
        snapshot(&mut terminal),
        Snapshot {
            cols: 8,
            rows: 3,
            lines: vec![String::new(), String::new(), String::new()],
            cursor: CellPos::new(1, 2),
            modes: ModeSnapshot::default(),
            wrapped: vec![false, false, false],
            scrollback_len: 0,
            events: expected_events,
            replies: expected_replies,
        }
    );
    assert_eq!(
        terminal.screen().palette_color(1),
        Rgb8::new(0x10, 0x20, 0x30)
    );
}
