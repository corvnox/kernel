// SPDX-License-Identifier: GPL-3.0-or-later

//! OSC event ordering and graphics side-effect tests.

use corvnox_kernel::{CoreEvent, ShellMarkKind};

use super::fixture::term;

#[test]
fn osc_events_and_sanitization() {
    let mut terminal = term(10, 2);
    terminal.feed(b"\x1b]2;hello\x07");
    terminal.feed(b"\x1b]7;file://host/tmp\x1b\\");
    terminal.feed(b"\x1b]8;id=1;https://example.test\x07");
    terminal.feed(b"\x1b]9;build done\x07");
    terminal.feed(b"\x1b]9;4;1;42\x07");
    terminal.feed(b"\x1b]52;c;?\x07");
    terminal.feed(b"\x1b]52;c;aGVsbG8=\x07");
    terminal.feed(b"\x1b]133;A\x07\x1b]133;D;7\x07");
    terminal.feed(b"\x1b]777;notify;Title;Body\x07");
    terminal.feed_str("\x1b]2;ok\u{202E}bad\x07");
    let events = terminal.take_events();
    assert!(events.contains(&CoreEvent::TitleChanged("hello".into())));
    assert!(events.contains(&CoreEvent::CwdChanged("file://host/tmp".into())));
    assert!(events.contains(&CoreEvent::Hyperlink {
        uri: "https://example.test".into()
    }));
    assert!(events.contains(&CoreEvent::Notification("build done".into())));
    assert!(events.contains(&CoreEvent::Progress {
        state: 1,
        percent: Some(42)
    }));
    assert!(events.contains(&CoreEvent::ClipboardRead { selection: b'c' }));
    assert!(events.contains(&CoreEvent::ClipboardWrite {
        selection: b'c',
        payload: b"aGVsbG8=".to_vec()
    }));
    assert!(events.iter().any(|event| matches!(
        event,
        CoreEvent::ShellMark {
            kind: ShellMarkKind::PromptStart,
            exit_code: None
        }
    )));
    assert!(events.iter().any(|event| matches!(
        event,
        CoreEvent::ShellMark {
            kind: ShellMarkKind::CommandEnd,
            exit_code: Some(7)
        }
    )));
    assert!(events.contains(&CoreEvent::Notification("Title: Body".into())));
    assert!(events.contains(&CoreEvent::TitleChanged("okbad".into())));
}

#[test]
fn osc_52_and_escape_sequences_no_side_effects() {
    let mut terminal = term(4, 1);
    terminal.feed(b"\x1b]1337;File=inline=1:AAAA\x07");
    terminal.feed(b"\x1bPqAAAA\x1b\\");
    terminal.feed(b"\x1b_GAH4AAAA\x1b\\");
    let events = terminal.take_events();
    assert_eq!(events.len(), 3);
    assert!(
        events
            .iter()
            .all(|event| matches!(event, CoreEvent::Graphics(_)))
    );
    assert!(terminal.take_replies().is_empty());
    assert_eq!(terminal.screen().row_text(0).trim_end(), "");
}
