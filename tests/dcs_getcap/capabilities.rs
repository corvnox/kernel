// SPDX-License-Identifier: GPL-3.0-or-later

//! XTGETTCAP known and multiple capability queries.

use super::fixture::xtget;

#[test]
fn xtgettcap_known_capabilities() {
    assert_eq!(
        xtget(b"544E"),
        b"\x1bP1+r544E=636F72766E6F78\x1b\\".to_vec()
    );
    assert_eq!(
        xtget(b"6E616D65"),
        b"\x1bP1+r6E616D65=636F72766E6F78\x1b\\".to_vec()
    );
    assert_eq!(xtget(b"436F"), b"\x1bP1+r436F=323536\x1b\\".to_vec());
    assert_eq!(
        xtget(b"636F6C6F7273"),
        b"\x1bP1+r636F6C6F7273=323536\x1b\\".to_vec()
    );
    assert_eq!(
        xtget(b"524742"),
        b"\x1bP1+r524742=382F382F38\x1b\\".to_vec()
    );
    assert_eq!(xtget(b"5463"), b"\x1bP1+r5463\x1b\\".to_vec());
    assert_eq!(
        xtget(b"536D756C78"),
        b"\x1bP1+r536D756C78=5C455B343A25703125646D\x1b\\".to_vec()
    );
}

#[test]
fn xtgettcap_multiple_names_and_raw_echo() {
    assert_eq!(
        xtget(b"544E;636F6C6F7273;5463"),
        b"\x1bP1+r544E=636F72766E6F78;636F6C6F7273=323536;5463\x1b\\".to_vec()
    );
    assert_eq!(
        xtget(b"544e;436f"),
        b"\x1bP1+r544e=636F72766E6F78;436f=323536\x1b\\".to_vec()
    );
}
