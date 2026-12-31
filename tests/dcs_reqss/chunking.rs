// SPDX-License-Identifier: GPL-3.0-or-later

//! DCS query chunk-boundary invariance test.

use super::fixture::check_stream;

#[test]
fn dcs_queries_are_chunk_boundary_independent() {
    check_stream(b"\x1bP+q544E;436F;5463\x1b\\");
    check_stream(b"\x1bP+q544E;ZZ\x1b\\");
    check_stream(b"\x1bP+q\x1b\\");
    check_stream(b"\x1b[1;31;4:2m\x1bP$qm\x1b\\\x1bP$qr\x1b\\\x1bP$q q\x1b\\\x1bP$qs\x1b\\");
    check_stream(b"\x1b[2;4r\x1bP$qr\x1b\\");
    check_stream(b"\x1b[?69h\x1b[2;5s\x1bP$qs\x1b\\\x1b[?69l\x1bP$qs\x1b\\");
}
