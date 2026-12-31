// SPDX-License-Identifier: GPL-3.0-or-later

//! Golden OSC test input stream.

pub(super) fn osc_stream() -> &'static [u8] {
    concat!(
        "\x1b]0;He\u{202E}llo\u{200B}\x07",
        "\x1b]7;file://host/tmp\x1b\\",
        "\x1b]8;id=1;https://example.test/x\x07",
        "\x1b]8;;javascript:alert(1)\x07",
        "\x1b]9;build done\x07",
        "\x1b]9;4;2;75\x07",
        "\x1b]9;4;0\x07",
        "\x1b]9;note\u{202E}ok\x07",
        "\x1b]133;A\x07",
        "\x1b]133;D;7\x07",
        "\x1b]777;notify;Title;Body\x07",
        "\x1b]52;c;?\x07",
        "\x1b]52;p;c2VjcmV0\x07",
        "\x1b]4;1;#102030\x07",
        "\x1b]4;1;?\x07",
        "\x1b]10;?\x07",
        "\x1b]11;?\x07",
        "\x1b]12;?\x07",
        "\x1b[>0q",
        "\x1b[c",
        "\x1b[5n",
        "\x1b[2;3H\x1b[6n",
    )
    .as_bytes()
}
