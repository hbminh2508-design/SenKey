// SenKey - Modern Vietnamese Input Method
// Derived in part from X-UniKey 1.0.4 (Copyright (C) 2000-2005 Pham Kim Long).
// SPDX-License-Identifier: GPL-3.0-or-later

//! Vietnamese lexical symbols, Unicode NFC/NFD tables, case/tone helpers.

/// All 186 Vietnamese lexical characters (vowels with 6 tones and consonants),
/// matching `enum VnLexiName` in `x-unikey-1.0.4/src/ukengine/vnlexi.h`.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[allow(non_camel_case_types)]
pub enum VnLexiName {
    A = 0,
    a,
    A1,
    a1,
    A2,
    a2,
    A3,
    a3,
    A4,
    a4,
    A5,
    a5,
    Ar,
    ar,
    Ar1,
    ar1,
    Ar2,
    ar2,
    Ar3,
    ar3,
    Ar4,
    ar4,
    Ar5,
    ar5,
    Ab,
    ab,
    Ab1,
    ab1,
    Ab2,
    ab2,
    Ab3,
    ab3,
    Ab4,
    ab4,
    Ab5,
    ab5,
    B,
    b,
    C,
    c,
    D,
    d,
    DD,
    dd,
    E,
    e,
    E1,
    e1,
    E2,
    e2,
    E3,
    e3,
    E4,
    e4,
    E5,
    e5,
    Er,
    er,
    Er1,
    er1,
    Er2,
    er2,
    Er3,
    er3,
    Er4,
    er4,
    Er5,
    er5,
    F,
    f,
    G,
    g,
    H,
    h,
    I,
    i,
    I1,
    i1,
    I2,
    i2,
    I3,
    i3,
    I4,
    i4,
    I5,
    i5,
    J,
    j,
    K,
    k,
    L,
    l,
    M,
    m,
    N,
    n,
    O,
    o,
    O1,
    o1,
    O2,
    o2,
    O3,
    o3,
    O4,
    o4,
    O5,
    o5,
    Or,
    or,
    Or1,
    or1,
    Or2,
    or2,
    Or3,
    or3,
    Or4,
    or4,
    Or5,
    or5,
    Oh,
    oh,
    Oh1,
    oh1,
    Oh2,
    oh2,
    Oh3,
    oh3,
    Oh4,
    oh4,
    Oh5,
    oh5,
    P,
    p,
    Q,
    q,
    R,
    r,
    S,
    s,
    T,
    t,
    U,
    u,
    U1,
    u1,
    U2,
    u2,
    U3,
    u3,
    U4,
    u4,
    U5,
    u5,
    Uh,
    uh,
    Uh1,
    uh1,
    Uh2,
    uh2,
    Uh3,
    uh3,
    Uh4,
    uh4,
    Uh5,
    uh5,
    V,
    v,
    W,
    w,
    X,
    x,
    Y,
    y,
    Y1,
    y1,
    Y2,
    y2,
    Y3,
    y3,
    Y4,
    y4,
    Y5,
    y5,
    Z,
    z,
}

impl VnLexiName {
    pub const COUNT: usize = 186;

    /// Converts an index `0..186` to `VnLexiName`.
    #[inline]
    pub const fn from_u8(v: u8) -> Option<Self> {
        if (v as usize) < Self::COUNT {
            Some(ALL_LEXI[v as usize])
        } else {
            None
        }
    }

    #[inline]
    pub const fn as_usize(self) -> usize {
        self as usize
    }

    #[inline]
    pub const fn is_upper(self) -> bool {
        (self as u8) & 1 == 0
    }

    #[inline]
    pub const fn to_lower(self) -> Self {
        ALL_LEXI[((self as u8) | 1) as usize]
    }

    #[inline]
    pub const fn to_upper(self) -> Self {
        ALL_LEXI[((self as u8) & !1) as usize]
    }

    #[inline]
    pub const fn change_case(self) -> Self {
        ALL_LEXI[((self as u8) ^ 1) as usize]
    }

    #[inline]
    pub const fn no_tone(self) -> Self {
        ALL_LEXI[STD_VN_NO_TONE[self as usize] as usize]
    }

    #[inline]
    pub const fn root_char(self) -> Self {
        ALL_LEXI[STD_VN_ROOT_CHAR[self as usize] as usize]
    }

    #[inline]
    pub const fn is_vowel(self) -> bool {
        IS_VN_VOWEL[self as usize]
    }

    /// Returns the tone index `0..=5` (`0=none, 1=acute, 2=grave, 3=hook, 4=tilde, 5=dot`).
    #[inline]
    pub const fn tone(self) -> u8 {
        if !self.is_vowel() {
            return 0;
        }
        let lower = self.to_lower() as u8;
        let base = self.to_lower().no_tone() as u8;
        (lower - base) / 2
    }

    /// Applies tone `0..=5` and optional uppercase flag to a base lexical symbol.
    #[inline]
    pub const fn with_case_and_tone(self, upper: bool, tone: u8) -> Self {
        let mut idx = self as u8;
        if upper {
            idx &= !1;
        } else {
            idx |= 1;
        }
        if tone > 0 && tone <= 5 && self.is_vowel() {
            let base_idx = STD_VN_NO_TONE[idx as usize];
            idx = base_idx + tone * 2;
        }
        ALL_LEXI[idx as usize]
    }

    /// Unicode precomposed (NFC / Unicode dựng sẵn) scalar value.
    #[inline]
    pub const fn to_unicode_nfc(self) -> char {
        UNICODE_NFC_TABLE[self as usize]
    }

    /// Unicode decomposed (NFD / Unicode tổ hợp compatible with UniKey `UniCompCharset`) string.
    #[inline]
    pub const fn to_unicode_nfd(self) -> &'static str {
        UNICODE_NFD_TABLE[self as usize]
    }

    /// Looks up a precomposed Vietnamese Unicode character into `VnLexiName`.
    pub fn from_unicode_nfc(ch: char) -> Option<Self> {
        // Fast ASCII path
        match ch {
            'A'..='Z' => return Some(AZ_UPPER[(ch as u8 - b'A') as usize]),
            'a'..='z' => return Some(AZ_LOWER[(ch as u8 - b'a') as usize]),
            _ => {}
        }
        for (idx, &u) in UNICODE_NFC_TABLE.iter().enumerate() {
            if u == ch {
                return Some(ALL_LEXI[idx]);
            }
        }
        None
    }

    /// Looks up a single ASCII / ISO-8859-1 character into `VnLexiName` (matching `IsoVnLexiMap`,
    /// with the `0xC3` -> `A4` fix from `inputproc.cpp:54`).
    pub fn from_iso_code(code: u32) -> Option<Self> {
        if code <= 255 {
            ISO_VN_LEXI_MAP[code as usize]
        } else if let Some(ch) = char::from_u32(code) {
            Self::from_unicode_nfc(ch)
        } else {
            None
        }
    }
}

pub const ALL_LEXI: [VnLexiName; 186] = [
    VnLexiName::A,
    VnLexiName::a,
    VnLexiName::A1,
    VnLexiName::a1,
    VnLexiName::A2,
    VnLexiName::a2,
    VnLexiName::A3,
    VnLexiName::a3,
    VnLexiName::A4,
    VnLexiName::a4,
    VnLexiName::A5,
    VnLexiName::a5,
    VnLexiName::Ar,
    VnLexiName::ar,
    VnLexiName::Ar1,
    VnLexiName::ar1,
    VnLexiName::Ar2,
    VnLexiName::ar2,
    VnLexiName::Ar3,
    VnLexiName::ar3,
    VnLexiName::Ar4,
    VnLexiName::ar4,
    VnLexiName::Ar5,
    VnLexiName::ar5,
    VnLexiName::Ab,
    VnLexiName::ab,
    VnLexiName::Ab1,
    VnLexiName::ab1,
    VnLexiName::Ab2,
    VnLexiName::ab2,
    VnLexiName::Ab3,
    VnLexiName::ab3,
    VnLexiName::Ab4,
    VnLexiName::ab4,
    VnLexiName::Ab5,
    VnLexiName::ab5,
    VnLexiName::B,
    VnLexiName::b,
    VnLexiName::C,
    VnLexiName::c,
    VnLexiName::D,
    VnLexiName::d,
    VnLexiName::DD,
    VnLexiName::dd,
    VnLexiName::E,
    VnLexiName::e,
    VnLexiName::E1,
    VnLexiName::e1,
    VnLexiName::E2,
    VnLexiName::e2,
    VnLexiName::E3,
    VnLexiName::e3,
    VnLexiName::E4,
    VnLexiName::e4,
    VnLexiName::E5,
    VnLexiName::e5,
    VnLexiName::Er,
    VnLexiName::er,
    VnLexiName::Er1,
    VnLexiName::er1,
    VnLexiName::Er2,
    VnLexiName::er2,
    VnLexiName::Er3,
    VnLexiName::er3,
    VnLexiName::Er4,
    VnLexiName::er4,
    VnLexiName::Er5,
    VnLexiName::er5,
    VnLexiName::F,
    VnLexiName::f,
    VnLexiName::G,
    VnLexiName::g,
    VnLexiName::H,
    VnLexiName::h,
    VnLexiName::I,
    VnLexiName::i,
    VnLexiName::I1,
    VnLexiName::i1,
    VnLexiName::I2,
    VnLexiName::i2,
    VnLexiName::I3,
    VnLexiName::i3,
    VnLexiName::I4,
    VnLexiName::i4,
    VnLexiName::I5,
    VnLexiName::i5,
    VnLexiName::J,
    VnLexiName::j,
    VnLexiName::K,
    VnLexiName::k,
    VnLexiName::L,
    VnLexiName::l,
    VnLexiName::M,
    VnLexiName::m,
    VnLexiName::N,
    VnLexiName::n,
    VnLexiName::O,
    VnLexiName::o,
    VnLexiName::O1,
    VnLexiName::o1,
    VnLexiName::O2,
    VnLexiName::o2,
    VnLexiName::O3,
    VnLexiName::o3,
    VnLexiName::O4,
    VnLexiName::o4,
    VnLexiName::O5,
    VnLexiName::o5,
    VnLexiName::Or,
    VnLexiName::or,
    VnLexiName::Or1,
    VnLexiName::or1,
    VnLexiName::Or2,
    VnLexiName::or2,
    VnLexiName::Or3,
    VnLexiName::or3,
    VnLexiName::Or4,
    VnLexiName::or4,
    VnLexiName::Or5,
    VnLexiName::or5,
    VnLexiName::Oh,
    VnLexiName::oh,
    VnLexiName::Oh1,
    VnLexiName::oh1,
    VnLexiName::Oh2,
    VnLexiName::oh2,
    VnLexiName::Oh3,
    VnLexiName::oh3,
    VnLexiName::Oh4,
    VnLexiName::oh4,
    VnLexiName::Oh5,
    VnLexiName::oh5,
    VnLexiName::P,
    VnLexiName::p,
    VnLexiName::Q,
    VnLexiName::q,
    VnLexiName::R,
    VnLexiName::r,
    VnLexiName::S,
    VnLexiName::s,
    VnLexiName::T,
    VnLexiName::t,
    VnLexiName::U,
    VnLexiName::u,
    VnLexiName::U1,
    VnLexiName::u1,
    VnLexiName::U2,
    VnLexiName::u2,
    VnLexiName::U3,
    VnLexiName::u3,
    VnLexiName::U4,
    VnLexiName::u4,
    VnLexiName::U5,
    VnLexiName::u5,
    VnLexiName::Uh,
    VnLexiName::uh,
    VnLexiName::Uh1,
    VnLexiName::uh1,
    VnLexiName::Uh2,
    VnLexiName::uh2,
    VnLexiName::Uh3,
    VnLexiName::uh3,
    VnLexiName::Uh4,
    VnLexiName::uh4,
    VnLexiName::Uh5,
    VnLexiName::uh5,
    VnLexiName::V,
    VnLexiName::v,
    VnLexiName::W,
    VnLexiName::w,
    VnLexiName::X,
    VnLexiName::x,
    VnLexiName::Y,
    VnLexiName::y,
    VnLexiName::Y1,
    VnLexiName::y1,
    VnLexiName::Y2,
    VnLexiName::y2,
    VnLexiName::Y3,
    VnLexiName::y3,
    VnLexiName::Y4,
    VnLexiName::y4,
    VnLexiName::Y5,
    VnLexiName::y5,
    VnLexiName::Z,
    VnLexiName::z,
];

pub const AZ_UPPER: [VnLexiName; 26] = [
    VnLexiName::A,
    VnLexiName::B,
    VnLexiName::C,
    VnLexiName::D,
    VnLexiName::E,
    VnLexiName::F,
    VnLexiName::G,
    VnLexiName::H,
    VnLexiName::I,
    VnLexiName::J,
    VnLexiName::K,
    VnLexiName::L,
    VnLexiName::M,
    VnLexiName::N,
    VnLexiName::O,
    VnLexiName::P,
    VnLexiName::Q,
    VnLexiName::R,
    VnLexiName::S,
    VnLexiName::T,
    VnLexiName::U,
    VnLexiName::V,
    VnLexiName::W,
    VnLexiName::X,
    VnLexiName::Y,
    VnLexiName::Z,
];

pub const AZ_LOWER: [VnLexiName; 26] = [
    VnLexiName::a,
    VnLexiName::b,
    VnLexiName::c,
    VnLexiName::d,
    VnLexiName::e,
    VnLexiName::f,
    VnLexiName::g,
    VnLexiName::h,
    VnLexiName::i,
    VnLexiName::j,
    VnLexiName::k,
    VnLexiName::l,
    VnLexiName::m,
    VnLexiName::n,
    VnLexiName::o,
    VnLexiName::p,
    VnLexiName::q,
    VnLexiName::r,
    VnLexiName::s,
    VnLexiName::t,
    VnLexiName::u,
    VnLexiName::v,
    VnLexiName::w,
    VnLexiName::x,
    VnLexiName::y,
    VnLexiName::z,
];

pub const STD_VN_NO_TONE: [u8; 186] = [
    0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, // a
    12, 13, 12, 13, 12, 13, 12, 13, 12, 13, 12, 13, // a^
    24, 25, 24, 25, 24, 25, 24, 25, 24, 25, 24, 25, // a(
    36, 37, 38, 39, 40, 41, // bcd
    42, 43, // dd
    44, 45, 44, 45, 44, 45, 44, 45, 44, 45, 44, 45, // e
    56, 57, 56, 57, 56, 57, 56, 57, 56, 57, 56, 57, // e^
    68, 69, 70, 71, 72, 73, // fgh
    74, 75, 74, 75, 74, 75, 74, 75, 74, 75, 74, 75, // i
    86, 87, 88, 89, 90, 91, 92, 93, 94, 95, // jklmn
    96, 97, 96, 97, 96, 97, 96, 97, 96, 97, 96, 97, // o
    108, 109, 108, 109, 108, 109, 108, 109, 108, 109, 108, 109, // o^
    120, 121, 120, 121, 120, 121, 120, 121, 120, 121, 120, 121, // o+
    132, 133, 134, 135, 136, 137, 138, 139, 140, 141, // pqrst
    142, 143, 142, 143, 142, 143, 142, 143, 142, 143, 142, 143, // u
    154, 155, 154, 155, 154, 155, 154, 155, 154, 155, 154, 155, // u+
    166, 167, 168, 169, 170, 171, // vwx
    172, 173, 172, 173, 172, 173, 172, 173, 172, 173, 172, 173, // y
    184, 185, // z
];

pub const STD_VN_ROOT_CHAR: [u8; 186] = [
    0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, // a
    0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, // a^ -> a
    0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, // a( -> a
    36, 37, 38, 39, 40, 41, // bcd
    40, 41, // DD, dd -> D, d
    44, 45, 44, 45, 44, 45, 44, 45, 44, 45, 44, 45, // e
    44, 45, 44, 45, 44, 45, 44, 45, 44, 45, 44, 45, // e^ -> e
    68, 69, 70, 71, 72, 73, // fgh
    74, 75, 74, 75, 74, 75, 74, 75, 74, 75, 74, 75, // i
    86, 87, 88, 89, 90, 91, 92, 93, 94, 95, // jklmn
    96, 97, 96, 97, 96, 97, 96, 97, 96, 97, 96, 97, // o
    96, 97, 96, 97, 96, 97, 96, 97, 96, 97, 96, 97, // o^ -> o
    96, 97, 96, 97, 96, 97, 96, 97, 96, 97, 96, 97, // o+ -> o
    132, 133, 134, 135, 136, 137, 138, 139, 140, 141, // pqrst
    142, 143, 142, 143, 142, 143, 142, 143, 142, 143, 142, 143, // u
    142, 143, 142, 143, 142, 143, 142, 143, 142, 143, 142, 143, // u+ -> u
    166, 167, 168, 169, 170, 171, // vwx
    172, 173, 172, 173, 172, 173, 172, 173, 172, 173, 172, 173, // y
    184, 185, // z
];

pub const IS_VN_VOWEL: [bool; 186] = {
    let mut t = [true; 186];
    let consonants: [usize; 42] = [
        36, 37, 38, 39, 40, 41, 42, 43, // b c d dd
        68, 69, 70, 71, 72, 73, // f g h
        86, 87, 88, 89, 90, 91, 92, 93, 94, 95, // j k l m n
        132, 133, 134, 135, 136, 137, 138, 139, 140, 141, // p q r s t
        166, 167, 168, 169, 170, 171, // v w x
        184, 185, // z
    ];
    let mut i = 0;
    while i < consonants.len() {
        t[consonants[i]] = false;
        i += 1;
    }
    t
};

pub const UNICODE_NFC_TABLE: [char; 186] = [
    '\u{0041}', '\u{0061}', '\u{00c1}', '\u{00e1}', '\u{00c0}', '\u{00e0}', '\u{1ea2}', '\u{1ea3}',
    '\u{00c3}', '\u{00e3}', '\u{1ea0}', '\u{1ea1}', // a
    '\u{00c2}', '\u{00e2}', '\u{1ea4}', '\u{1ea5}', '\u{1ea6}', '\u{1ea7}', '\u{1ea8}', '\u{1ea9}',
    '\u{1eaa}', '\u{1eab}', '\u{1eac}', '\u{1ead}', // a^
    '\u{0102}', '\u{0103}', '\u{1eae}', '\u{1eaf}', '\u{1eb0}', '\u{1eb1}', '\u{1eb2}', '\u{1eb3}',
    '\u{1eb4}', '\u{1eb5}', '\u{1eb6}', '\u{1eb7}', // a(
    'B', 'b', 'C', 'c', 'D', 'd', '\u{0110}', '\u{0111}', // B b C c D d DD dd
    '\u{0045}', '\u{0065}', '\u{00c9}', '\u{00e9}', '\u{00c8}', '\u{00e8}', '\u{1eba}', '\u{1ebb}',
    '\u{1ebc}', '\u{1ebd}', '\u{1eb8}', '\u{1eb9}', // e
    '\u{00ca}', '\u{00ea}', '\u{1ebe}', '\u{1ebf}', '\u{1ec0}', '\u{1ec1}', '\u{1ec2}', '\u{1ec3}',
    '\u{1ec4}', '\u{1ec5}', '\u{1ec6}', '\u{1ec7}', // e^
    'F', 'f', 'G', 'g', 'H', 'h', '\u{0049}', '\u{0069}', '\u{00cd}', '\u{00ed}', '\u{00cc}',
    '\u{00ec}', '\u{1ec8}', '\u{1ec9}', '\u{0128}', '\u{0129}', '\u{1eca}', '\u{1ecb}', // i
    'J', 'j', 'K', 'k', 'L', 'l', 'M', 'm', 'N', 'n', '\u{004f}', '\u{006f}', '\u{00d3}',
    '\u{00f3}', '\u{00d2}', '\u{00f2}', '\u{1ece}', '\u{1ecf}', '\u{00d5}', '\u{00f5}', '\u{1ecc}',
    '\u{1ecd}', // o
    '\u{00d4}', '\u{00f4}', '\u{1ed0}', '\u{1ed1}', '\u{1ed2}', '\u{1ed3}', '\u{1ed4}', '\u{1ed5}',
    '\u{1ed6}', '\u{1ed7}', '\u{1ed8}', '\u{1ed9}', // o^
    '\u{01a0}', '\u{01a1}', '\u{1eda}', '\u{1edb}', '\u{1edc}', '\u{1edd}', '\u{1ede}', '\u{1edf}',
    '\u{1ee0}', '\u{1ee1}', '\u{1ee2}', '\u{1ee3}', // o+
    'P', 'p', 'Q', 'q', 'R', 'r', 'S', 's', 'T', 't', '\u{0055}', '\u{0075}', '\u{00da}',
    '\u{00fa}', '\u{00d9}', '\u{00f9}', '\u{1ee6}', '\u{1ee7}', '\u{0168}', '\u{0169}', '\u{1ee4}',
    '\u{1ee5}', // u
    '\u{01af}', '\u{01b0}', '\u{1ee8}', '\u{1ee9}', '\u{1eea}', '\u{1eeb}', '\u{1eec}', '\u{1eed}',
    '\u{1eee}', '\u{1eef}', '\u{1ef0}', '\u{1ef1}', // u+
    'V', 'v', 'W', 'w', 'X', 'x', '\u{0059}', '\u{0079}', '\u{00dd}', '\u{00fd}', '\u{1ef2}',
    '\u{1ef3}', '\u{1ef6}', '\u{1ef7}', '\u{1ef8}', '\u{1ef9}', '\u{1ef4}', '\u{1ef5}', // y
    'Z', 'z',
];

pub const UNICODE_NFD_TABLE: [&str; 186] = [
    "A",
    "a",
    "A\u{0301}",
    "a\u{0301}",
    "A\u{0300}",
    "a\u{0300}",
    "A\u{0309}",
    "a\u{0309}",
    "A\u{0303}",
    "a\u{0303}",
    "A\u{0323}",
    "a\u{0323}",
    "\u{00c2}",
    "\u{00e2}",
    "\u{00c2}\u{0301}",
    "\u{00e2}\u{0301}",
    "\u{00c2}\u{0300}",
    "\u{00e2}\u{0300}",
    "\u{00c2}\u{0309}",
    "\u{00e2}\u{0309}",
    "\u{00c2}\u{0303}",
    "\u{00e2}\u{0303}",
    "\u{00c2}\u{0323}",
    "\u{00e2}\u{0323}",
    "\u{0102}",
    "\u{0103}",
    "\u{0102}\u{0301}",
    "\u{0103}\u{0301}",
    "\u{0102}\u{0300}",
    "\u{0103}\u{0300}",
    "\u{0102}\u{0309}",
    "\u{0103}\u{0309}",
    "\u{0102}\u{0303}",
    "\u{0103}\u{0303}",
    "\u{0102}\u{0323}",
    "\u{0103}\u{0323}",
    "B",
    "b",
    "C",
    "c",
    "D",
    "d",
    "\u{0110}",
    "\u{0111}",
    "E",
    "e",
    "E\u{0301}",
    "e\u{0301}",
    "E\u{0300}",
    "e\u{0300}",
    "E\u{0309}",
    "e\u{0309}",
    "E\u{0303}",
    "e\u{0303}",
    "E\u{0323}",
    "e\u{0323}",
    "\u{00ca}",
    "\u{00ea}",
    "\u{00ca}\u{0301}",
    "\u{00ea}\u{0301}",
    "\u{00ca}\u{0300}",
    "\u{00ea}\u{0300}",
    "\u{00ca}\u{0309}",
    "\u{00ea}\u{0309}",
    "\u{00ca}\u{0303}",
    "\u{00ea}\u{0303}",
    "\u{00ca}\u{0323}",
    "\u{00ea}\u{0323}",
    "F",
    "f",
    "G",
    "g",
    "H",
    "h",
    "I",
    "i",
    "I\u{0301}",
    "i\u{0301}",
    "I\u{0300}",
    "i\u{0300}",
    "I\u{0309}",
    "i\u{0309}",
    "I\u{0303}",
    "i\u{0303}",
    "I\u{0323}",
    "i\u{0323}",
    "J",
    "j",
    "K",
    "k",
    "L",
    "l",
    "M",
    "m",
    "N",
    "n",
    "O",
    "o",
    "O\u{0301}",
    "o\u{0301}",
    "O\u{0300}",
    "o\u{0300}",
    "O\u{0309}",
    "o\u{0309}",
    "O\u{0303}",
    "o\u{0303}",
    "O\u{0323}",
    "o\u{0323}",
    "\u{00d4}",
    "\u{00f4}",
    "\u{00d4}\u{0301}",
    "\u{00f4}\u{0301}",
    "\u{00d4}\u{0300}",
    "\u{00f4}\u{0300}",
    "\u{00d4}\u{0309}",
    "\u{00f4}\u{0309}",
    "\u{00d4}\u{0303}",
    "\u{00f4}\u{0303}",
    "\u{00d4}\u{0323}",
    "\u{00f4}\u{0323}",
    "\u{01a0}",
    "\u{01a1}",
    "\u{01a0}\u{0301}",
    "\u{01a1}\u{0301}",
    "\u{01a0}\u{0300}",
    "\u{01a1}\u{0300}",
    "\u{01a0}\u{0309}",
    "\u{01a1}\u{0309}",
    "\u{01a0}\u{0303}",
    "\u{01a1}\u{0303}",
    "\u{01a0}\u{0323}",
    "\u{01a1}\u{0323}",
    "P",
    "p",
    "Q",
    "q",
    "R",
    "r",
    "S",
    "s",
    "T",
    "t",
    "U",
    "u",
    "U\u{0301}",
    "u\u{0301}",
    "U\u{0300}",
    "u\u{0300}",
    "U\u{0309}",
    "u\u{0309}",
    "U\u{0303}",
    "u\u{0303}",
    "U\u{0323}",
    "u\u{0323}",
    "\u{01af}",
    "\u{01b0}",
    "\u{01af}\u{0301}",
    "\u{01b0}\u{0301}",
    "\u{01af}\u{0300}",
    "\u{01b0}\u{0300}",
    "\u{01af}\u{0309}",
    "\u{01b0}\u{0309}",
    "\u{01af}\u{0303}",
    "\u{01b0}\u{0303}",
    "\u{01af}\u{0323}",
    "\u{01b0}\u{0323}",
    "V",
    "v",
    "W",
    "w",
    "X",
    "x",
    "Y",
    "y",
    "Y\u{0301}",
    "y\u{0301}",
    "Y\u{0300}",
    "y\u{0300}",
    "Y\u{0309}",
    "y\u{0309}",
    "Y\u{0303}",
    "y\u{0303}",
    "Y\u{0323}",
    "y\u{0323}",
    "Z",
    "z",
];

pub const ISO_VN_LEXI_MAP: [Option<VnLexiName>; 256] = {
    let mut m: [Option<VnLexiName>; 256] = [None; 256];
    let mut i = 0;
    while i < 26 {
        m[(b'a' + i as u8) as usize] = Some(AZ_LOWER[i]);
        m[(b'A' + i as u8) as usize] = Some(AZ_UPPER[i]);
        i += 1;
    }
    // Western ISO-8859-1 Vietnamese subset (including 0xC3 -> A4 fix over inputproc.cpp:54)
    m[0xC0] = Some(VnLexiName::A2);
    m[0xC1] = Some(VnLexiName::A1);
    m[0xC2] = Some(VnLexiName::Ar);
    m[0xC3] = Some(VnLexiName::A4);
    m[0xC8] = Some(VnLexiName::E2);
    m[0xC9] = Some(VnLexiName::E1);
    m[0xCA] = Some(VnLexiName::Er);
    m[0xCC] = Some(VnLexiName::I2);
    m[0xCD] = Some(VnLexiName::I1);
    m[0xD2] = Some(VnLexiName::O2);
    m[0xD3] = Some(VnLexiName::O1);
    m[0xD4] = Some(VnLexiName::Or);
    m[0xD5] = Some(VnLexiName::O4);
    m[0xD9] = Some(VnLexiName::U2);
    m[0xDA] = Some(VnLexiName::U1);
    m[0xDD] = Some(VnLexiName::Y1);
    m[0xE0] = Some(VnLexiName::a2);
    m[0xE1] = Some(VnLexiName::a1);
    m[0xE2] = Some(VnLexiName::ar);
    m[0xE3] = Some(VnLexiName::a4);
    m[0xE8] = Some(VnLexiName::e2);
    m[0xE9] = Some(VnLexiName::e1);
    m[0xEA] = Some(VnLexiName::er);
    m[0xEC] = Some(VnLexiName::i2);
    m[0xED] = Some(VnLexiName::i1);
    m[0xF2] = Some(VnLexiName::o2);
    m[0xF3] = Some(VnLexiName::o1);
    m[0xF4] = Some(VnLexiName::or);
    m[0xF5] = Some(VnLexiName::o4);
    m[0xF9] = Some(VnLexiName::u2);
    m[0xFA] = Some(VnLexiName::u1);
    m[0xFD] = Some(VnLexiName::y1);
    m
};
