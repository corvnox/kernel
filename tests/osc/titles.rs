// SPDX-License-Identifier: GPL-3.0-or-later

//! OSC titles, sanitization, hyperlinks and clipboard bounds.

use corvnox_kernel::CoreEvent;

use super::fixture::term;

#[test]
fn osc1_icon_title_is_sanitized() {
    let mut terminal = term(8, 2);
    terminal.feed_str("\x1b]1;icon\u{202E}title\x07");
    let events = terminal.take_events();
    assert_eq!(events, vec![CoreEvent::TitleChanged("icontitle".into())]);
}

#[test]
fn sanitizer_strips_zero_width_and_line_separators() {
    let mut terminal = term(8, 2);
    terminal.feed_str("\x1b]2;x\u{200B}\u{200E}\u{2028}y\x07\x1b]777;notify;");
    let long_title = "T".repeat(400);
    let long_body = "B".repeat(400);
    terminal.feed_str(&long_title);
    terminal.feed(b";");
    terminal.feed_str(&long_body);
    terminal.feed(b"\x07");
    let events = terminal.take_events();
    assert!(events.contains(&CoreEvent::TitleChanged("xy".into())));
    for event in &events {
        if let CoreEvent::Notification(text) = event {
            assert!(!text.contains('\u{200B}'));
            assert!(!text.contains('\u{200E}'));
            assert!(!text.contains('\u{2028}'));
            assert!(text.chars().count() <= 512);
        }
    }
}

#[test]
fn hyperlink_scheme_allowlist() {
    let mut terminal = term(8, 2);
    terminal.feed(b"\x1b]8;;file:///etc/passwd\x07");
    terminal.feed(b"\x1b]8;;javascript:alert(1)\x07");
    terminal.feed(b"\x1b]8;;custom-scheme:thing\x07");
    terminal.feed(b"\x1b]8;;https://example.test/path\x07");
    let events = terminal.take_events();
    let links: Vec<&str> = events
        .iter()
        .filter_map(|event| match event {
            CoreEvent::Hyperlink { uri } => Some(uri.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(links, vec!["https://example.test/path"]);
}

#[test]
fn clipboard_payloads_are_bounded_and_selection_validated() {
    let mut terminal = term(8, 2);
    let mut sequence = b"\x1b]52;c;".to_vec();
    sequence.extend_from_slice(&vec![b'A'; 9000]);
    sequence.push(0x07);
    terminal.feed(&sequence);
    terminal.feed(b"\x1b]52;x;AAAA\x07");
    assert!(terminal.take_events().is_empty());
}
