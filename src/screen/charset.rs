// SPDX-License-Identifier: GPL-3.0-or-later

//! G0/G1 character sets and DEC Special Graphics mapping.

/// A selectable character set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Charset {
    /// US-ASCII / UTF-8 passthrough.
    #[default]
    Ascii,
    /// DEC Special Graphics line-drawing set.
    DecSpecialGraphics,
}

/// Character-set state: G0/G1 plus the current shift (SO/SI).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Charsets {
    pub(crate) g0: Charset,
    pub(crate) g1: Charset,
    pub(crate) shift_g1: bool,
}

impl Charsets {
    pub(crate) fn set_g0(&mut self, designator: u8) {
        self.g0 = charset_from_designator(designator);
    }

    pub(crate) fn set_g1(&mut self, designator: u8) {
        self.g1 = charset_from_designator(designator);
    }

    pub(crate) fn map(&self, ch: char) -> char {
        let active = if self.shift_g1 { self.g1 } else { self.g0 };
        match active {
            Charset::Ascii => ch,
            Charset::DecSpecialGraphics => map_dec_special(ch),
        }
    }
}

fn charset_from_designator(designator: u8) -> Charset {
    if designator == b'0' {
        Charset::DecSpecialGraphics
    } else {
        Charset::Ascii
    }
}

fn map_dec_special(ch: char) -> char {
    match ch {
        'j' => '\u{2518}',
        'k' => '\u{2510}',
        'l' => '\u{250C}',
        'm' => '\u{2514}',
        'n' => '\u{253C}',
        'q' => '\u{2500}',
        't' => '\u{251C}',
        'u' => '\u{2524}',
        'v' => '\u{2534}',
        'w' => '\u{252C}',
        'x' => '\u{2502}',
        'a' => '\u{2592}',
        'f' => '\u{00B0}',
        'g' => '\u{00B1}',
        'o' => '\u{23BA}',
        'p' => '\u{23BB}',
        'r' => '\u{23BC}',
        's' => '\u{23BD}',
        'y' => '\u{2264}',
        'z' => '\u{2265}',
        '{' => '\u{03C0}',
        '|' => '\u{2260}',
        '}' => '\u{00A3}',
        '~' => '\u{00B7}',
        other => other,
    }
}
