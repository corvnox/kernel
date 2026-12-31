// SPDX-License-Identifier: GPL-3.0-or-later

//! DECRQCRA byte-chunking invariance test.

use super::fixture::enabled;

#[test]
fn byte_chunking_is_invariant() {
    let stream = b"\x1b[1;1H\x1b[1mA\x1b[0m \x1b[9;0;1;1;1;3*y\
                   \x1b[2;1H\x1b[3m \x1b[0m\x1b[9;0;0;0;0;0*y";
    let mut whole = enabled(4, 2);
    whole.feed(stream);
    let expected_replies = whole.take_replies();
    assert_eq!(
        expected_replies,
        vec![
            b"\x1bP9!~FF3F\x1b\\".to_vec(),
            b"\x1bP9!~FF1F\x1b\\".to_vec(),
        ]
    );
    let expected_events = whole.take_events();

    for chunk in 1..stream.len() {
        let mut split = enabled(4, 2);
        for part in stream.chunks(chunk) {
            split.feed(part);
        }
        assert_eq!(split.take_events(), expected_events, "events chunk {chunk}");
        assert_eq!(
            split.take_replies(),
            expected_replies,
            "replies chunk {chunk}"
        );
    }
}
