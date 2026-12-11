// SenKey - Modern Vietnamese Input Method
// Derived in part from UVConverter 1.1.3b (Copyright (C) 1998-2002 Pham Kim Long).
// SPDX-License-Identifier: GPL-3.0-or-later

//! Stateful charset decoders and encoders matching UVConverter `vnconv` semantics.

use std::collections::BTreeMap;

use crate::tables::{
    DOUBLE_BYTE_TABLES, INVALID_STD_CHAR, SINGLE_BYTE_TABLES, STD_ELLIPSIS, STD_END_QUOTE,
    STD_START_QUOTE, STD_VN_NO_TONE, TOTAL_ALPHA_VNCHARS, TOTAL_VNCHARS, UNICODE_COMPOSITE,
    UNICODE_TABLE, VIQR_TABLE, VN_STD_CHAR_OFFSET, WINCP1258_PRE_TABLE, WINCP1258_TABLE,
};
use crate::{Charset, ConvertOptions};

const PAD_CHAR: u8 = b'#';
const PAD_START_QUOTE: u8 = b'"';
const PAD_END_QUOTE: u8 = b'"';
const PAD_ELLIPSIS: u8 = b'.';

#[derive(Debug, Clone, Copy)]
pub struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    pub fn eos(&self) -> bool {
        self.pos >= self.data.len()
    }

    pub fn next_u8(&mut self) -> Option<u8> {
        let b = *self.data.get(self.pos)?;
        self.pos += 1;
        Some(b)
    }

    pub fn peek_u8(&self) -> Option<u8> {
        self.data.get(self.pos).copied()
    }

    pub fn next_u16_le(&mut self) -> Option<u16> {
        let lo = *self.data.get(self.pos)?;
        let hi = *self.data.get(self.pos + 1)?;
        self.pos += 2;
        Some(u16::from_le_bytes([lo, hi]))
    }

    pub fn peek_u16_le(&self) -> Option<u16> {
        let lo = *self.data.get(self.pos)?;
        let hi = *self.data.get(self.pos + 1)?;
        Some(u16::from_le_bytes([lo, hi]))
    }
}

pub fn std_to_upper(ch: u32) -> u32 {
    if ch >= VN_STD_CHAR_OFFSET
        && ch < VN_STD_CHAR_OFFSET + TOTAL_ALPHA_VNCHARS as u32
        && (ch & 1) != 0
    {
        ch - 1
    } else {
        ch
    }
}

pub fn std_to_lower(ch: u32) -> u32 {
    if ch >= VN_STD_CHAR_OFFSET
        && ch < VN_STD_CHAR_OFFSET + TOTAL_ALPHA_VNCHARS as u32
        && (ch & 1) == 0
    {
        ch + 1
    } else {
        ch
    }
}

pub fn std_remove_tone(ch: u32) -> u32 {
    if ch >= VN_STD_CHAR_OFFSET && ch < VN_STD_CHAR_OFFSET + TOTAL_VNCHARS as u32 {
        VN_STD_CHAR_OFFSET + u32::from(STD_VN_NO_TONE[(ch - VN_STD_CHAR_OFFSET) as usize])
    } else {
        ch
    }
}

fn is_ascii_vowel(ch: u8) -> bool {
    matches!(ch.to_ascii_lowercase(), b'a' | b'e' | b'i' | b'o' | b'u' | b'y')
}

#[derive(Debug, Clone)]
struct PatternState {
    pattern: &'static [u8],
    border: Vec<isize>,
    pos: isize,
}

impl PatternState {
    fn new(pattern: &'static [u8]) -> Self {
        let mut border = vec![0isize; pattern.len() + 1];
        let mut i = 0usize;
        let mut j = -1isize;
        border[0] = j;
        while i < pattern.len() {
            while j >= 0 && pattern[i] != pattern[j as usize] {
                j = border[j as usize];
            }
            i += 1;
            j += 1;
            border[i] = j;
        }
        Self {
            pattern,
            border,
            pos: 0,
        }
    }

    fn reset(&mut self) {
        self.pos = 0;
    }

    fn feed(&mut self, ch: u8) -> bool {
        while self.pos >= 0 && ch != self.pattern[self.pos as usize] {
            self.pos = self.border[self.pos as usize];
        }
        self.pos += 1;
        if self.pos as usize == self.pattern.len() {
            self.pos = self.border[self.pos as usize];
            true
        } else {
            false
        }
    }
}

#[derive(Debug, Clone)]
struct PatternList {
    states: Vec<PatternState>,
}

impl PatternList {
    fn viqr_escapes() -> Self {
        const PATTERNS: [&[u8]; 7] = [
            b"/",
            b"@",
            b"mailto:",
            b"email:",
            b"news:",
            b"www",
            b"ftp",
        ];
        Self {
            states: PATTERNS.into_iter().map(PatternState::new).collect(),
        }
    }

    fn reset(&mut self) {
        for s in &mut self.states {
            s.reset();
        }
    }

    fn feed(&mut self, ch: u8) -> bool {
        let mut found = false;
        for s in &mut self.states {
            if s.feed(ch) {
                found = true;
            }
        }
        found
    }
}

#[derive(Debug)]
pub enum Codec {
    SingleByte(SingleByteCodec),
    DoubleByte(DoubleByteCodec),
    UnicodeUtf16Le(UnicodeUtf16LeCodec),
    UnicodeUtf8(UnicodeUtf8Codec),
    UnicodeDecomposed(UnicodeCompCodec),
    NcrDec(NcrCodec),
    NcrHex(NcrCodec),
    UnicodeCString(UnicodeCStringCodec),
    WinCp1258(WinCp1258Codec),
    Viqr(Box<ViqrCodec>),
    Utf8Viqr(Box<Utf8ViqrCodec>),
}

impl Codec {
    pub fn for_charset(charset: Charset) -> Self {
        match charset {
            Charset::Tcvn3 => Self::SingleByte(SingleByteCodec::new(&SINGLE_BYTE_TABLES[0])),
            Charset::Vps => Self::SingleByte(SingleByteCodec::new(&SINGLE_BYTE_TABLES[1])),
            Charset::Viscii => Self::SingleByte(SingleByteCodec::new(&SINGLE_BYTE_TABLES[2])),
            Charset::BkHcm1 => Self::SingleByte(SingleByteCodec::new(&SINGLE_BYTE_TABLES[3])),
            Charset::VietwareF => Self::SingleByte(SingleByteCodec::new(&SINGLE_BYTE_TABLES[4])),
            Charset::Isc => Self::SingleByte(SingleByteCodec::new(&SINGLE_BYTE_TABLES[5])),
            Charset::VniWin => Self::DoubleByte(DoubleByteCodec::new(&DOUBLE_BYTE_TABLES[0])),
            Charset::BkHcm2 => Self::DoubleByte(DoubleByteCodec::new(&DOUBLE_BYTE_TABLES[1])),
            Charset::VietwareX => Self::DoubleByte(DoubleByteCodec::new(&DOUBLE_BYTE_TABLES[2])),
            Charset::VniMac => Self::DoubleByte(DoubleByteCodec::new(&DOUBLE_BYTE_TABLES[3])),
            Charset::UnicodeUtf16Le => Self::UnicodeUtf16Le(UnicodeUtf16LeCodec::new()),
            Charset::Utf8 => Self::UnicodeUtf8(UnicodeUtf8Codec::new()),
            Charset::UnicodeDecomposed => Self::UnicodeDecomposed(UnicodeCompCodec::new()),
            Charset::NcrDec => Self::NcrDec(NcrCodec::new(false)),
            Charset::NcrHex => Self::NcrHex(NcrCodec::new(true)),
            Charset::UnicodeCString => Self::UnicodeCString(UnicodeCStringCodec::new()),
            Charset::WinCp1258 => Self::WinCp1258(WinCp1258Codec::new()),
            Charset::Viqr => Self::Viqr(Box::new(ViqrCodec::new())),
            Charset::Utf8Viqr => Self::Utf8Viqr(Box::new(Utf8ViqrCodec::new())),
        }
    }

    pub fn next_input(&mut self, r: &mut Reader<'_>, opts: &ConvertOptions) -> Option<u32> {
        match self {
            Self::SingleByte(c) => c.next_input(r),
            Self::DoubleByte(c) => c.next_input(r),
            Self::UnicodeUtf16Le(c) => c.next_input(r),
            Self::UnicodeUtf8(c) => c.next_input(r),
            Self::UnicodeDecomposed(c) => c.next_input(r),
            Self::NcrDec(c) | Self::NcrHex(c) => c.next_input(r),
            Self::UnicodeCString(c) => c.next_input(r),
            Self::WinCp1258(c) => c.next_input(r),
            Self::Viqr(c) => c.next_input(r, opts),
            Self::Utf8Viqr(c) => c.next_input(r, opts),
        }
    }

    pub fn put_char(&mut self, out: &mut Vec<u8>, std_char: u32, opts: &ConvertOptions) {
        match self {
            Self::SingleByte(c) => c.put_char(out, std_char),
            Self::DoubleByte(c) => c.put_char(out, std_char),
            Self::UnicodeUtf16Le(_) => UnicodeUtf16LeCodec::put_char(out, std_char),
            Self::UnicodeUtf8(_) => UnicodeUtf8Codec::put_char(out, std_char),
            Self::UnicodeDecomposed(_) => UnicodeCompCodec::put_char(out, std_char),
            Self::NcrDec(c) | Self::NcrHex(c) => c.put_char(out, std_char),
            Self::UnicodeCString(c) => c.put_char(out, std_char),
            Self::WinCp1258(c) => c.put_char(out, std_char),
            Self::Viqr(c) => c.put_char(out, std_char, opts),
            Self::Utf8Viqr(c) => c.put_char(out, std_char, opts),
        }
    }
}

#[derive(Debug)]
pub struct SingleByteCodec {
    std_map: [u16; 256],
    vn_chars: &'static [u8; TOTAL_VNCHARS],
}

impl SingleByteCodec {
    fn new(vn_chars: &'static [u8; TOTAL_VNCHARS]) -> Self {
        let mut std_map = [0u16; 256];
        for (i, &b) in vn_chars.iter().enumerate() {
            if b != 0 && (i == vn_chars.len() - 1 || b != vn_chars[i + 1]) {
                std_map[b as usize] = (i as u16) + 1;
            }
        }
        Self { std_map, vn_chars }
    }

    fn next_input(&self, r: &mut Reader<'_>) -> Option<u32> {
        let ch = r.next_u8()?;
        let mapped = self.std_map[ch as usize];
        if mapped != 0 {
            Some(VN_STD_CHAR_OFFSET + u32::from(mapped - 1))
        } else {
            Some(u32::from(ch))
        }
    }

    fn put_char(&self, out: &mut Vec<u8>, std_char: u32) {
        if std_char >= VN_STD_CHAR_OFFSET {
            let mut ch = self.vn_chars[(std_char - VN_STD_CHAR_OFFSET) as usize];
            if ch == 0 {
                ch = if std_char == STD_START_QUOTE {
                    PAD_START_QUOTE
                } else if std_char == STD_END_QUOTE {
                    PAD_END_QUOTE
                } else if std_char == STD_ELLIPSIS {
                    PAD_ELLIPSIS
                } else {
                    PAD_CHAR
                };
            }
            out.push(ch);
        } else if std_char > 255 || self.std_map[std_char as usize] != 0 {
            out.push(PAD_CHAR);
        } else {
            out.push(std_char as u8);
        }
    }
}

#[derive(Debug)]
pub struct DoubleByteCodec {
    std_map: [u16; 256],
    to_double: &'static [u16; TOTAL_VNCHARS],
    lookup: BTreeMap<u16, u16>,
}

impl DoubleByteCodec {
    fn new(vn_chars: &'static [u16; TOTAL_VNCHARS]) -> Self {
        let mut std_map = [0u16; 256];
        let mut lookup = BTreeMap::new();
        for (i, &w) in vn_chars.iter().enumerate() {
            let hi = w >> 8;
            if hi != 0 {
                std_map[hi as usize] = 0xFFFF;
            } else if std_map[w as usize] == 0 {
                std_map[w as usize] = (i as u16) + 1;
            }
            lookup.entry(w).or_insert(i as u16);
        }
        Self {
            std_map,
            to_double: vn_chars,
            lookup,
        }
    }

    fn next_input(&self, r: &mut Reader<'_>) -> Option<u32> {
        let ch = r.next_u8()?;
        let mut std_char = u32::from(self.std_map[ch as usize]);
        if std_char == 0 {
            std_char = u32::from(ch);
        } else if std_char == 0xFFFF {
            std_char = INVALID_STD_CHAR;
        } else {
            std_char += VN_STD_CHAR_OFFSET - 1;
            if let Some(hi) = r.peek_u8() {
                if hi > 0 {
                    let key = u16::from(ch) | (u16::from(hi) << 8);
                    if let Some(&idx) = self.lookup.get(&key) {
                        std_char = VN_STD_CHAR_OFFSET + u32::from(idx);
                        r.next_u8();
                    }
                }
            }
        }
        Some(std_char)
    }

    fn put_char(&self, out: &mut Vec<u8>, std_char: u32) {
        if std_char >= VN_STD_CHAR_OFFSET {
            let w = self.to_double[(std_char - VN_STD_CHAR_OFFSET) as usize];
            if (w & 0xFF00) != 0 {
                out.push((w & 0x00FF) as u8);
                out.push((w >> 8) as u8);
            } else {
                let mut b = w as u8;
                if self.std_map[b as usize] == 0xFFFF {
                    b = PAD_CHAR;
                }
                out.push(b);
            }
        } else if std_char > 255 || self.std_map[std_char as usize] != 0 {
            out.push(PAD_CHAR);
        } else {
            out.push(std_char as u8);
        }
    }
}

#[derive(Debug)]
pub struct WinCp1258Codec {
    std_map: [u16; 256],
    lookup: BTreeMap<u16, u16>,
}

impl WinCp1258Codec {
    fn new() -> Self {
        let mut std_map = [0u16; 256];
        let mut lookup = BTreeMap::new();
        for (i, &w) in WINCP1258_TABLE.iter().enumerate() {
            let hi = w >> 8;
            if hi != 0 {
                std_map[hi as usize] = 0xFFFF;
            } else if std_map[w as usize] == 0 {
                std_map[w as usize] = (i as u16) + 1;
            }
            lookup.entry(w).or_insert(i as u16);
        }
        for (k, &w) in WINCP1258_PRE_TABLE.iter().enumerate() {
            if w != WINCP1258_TABLE[k] {
                let hi = w >> 8;
                if hi != 0 {
                    std_map[hi as usize] = 0xFFFF;
                } else if std_map[w as usize] == 0 {
                    std_map[w as usize] = (k as u16) + 1;
                }
                lookup.entry(w).or_insert(k as u16);
            }
        }
        Self { std_map, lookup }
    }

    fn next_input(&self, r: &mut Reader<'_>) -> Option<u32> {
        let ch = r.next_u8()?;
        let mut std_char = u32::from(self.std_map[ch as usize]);
        if std_char == 0 {
            std_char = u32::from(ch);
        } else if std_char == 0xFFFF {
            std_char = INVALID_STD_CHAR;
        } else {
            std_char += VN_STD_CHAR_OFFSET - 1;
            if let Some(hi) = r.peek_u8() {
                if hi > 0 {
                    let key = u16::from(ch) | (u16::from(hi) << 8);
                    if let Some(&idx) = self.lookup.get(&key) {
                        std_char = VN_STD_CHAR_OFFSET + u32::from(idx);
                        r.next_u8();
                    }
                }
            }
        }
        Some(std_char)
    }

    fn put_char(&self, out: &mut Vec<u8>, std_char: u32) {
        if std_char >= VN_STD_CHAR_OFFSET {
            let w = WINCP1258_TABLE[(std_char - VN_STD_CHAR_OFFSET) as usize];
            if (w & 0xFF00) != 0 {
                out.push((w & 0x00FF) as u8);
                out.push((w >> 8) as u8);
            } else {
                let mut b = w as u8;
                if self.std_map[b as usize] == 0xFFFF {
                    b = PAD_CHAR;
                }
                out.push(b);
            }
        } else if std_char > 255 || self.std_map[std_char as usize] != 0 {
            out.push(PAD_CHAR);
        } else {
            out.push(std_char as u8);
        }
    }
}

fn build_unicode_map() -> BTreeMap<u16, u16> {
    let mut m = BTreeMap::new();
    for (i, &u) in UNICODE_TABLE.iter().enumerate() {
        m.entry(u).or_insert(i as u16);
    }
    m
}

#[derive(Debug)]
pub struct UnicodeUtf16LeCodec {
    map: BTreeMap<u16, u16>,
}

impl UnicodeUtf16LeCodec {
    fn new() -> Self {
        Self {
            map: build_unicode_map(),
        }
    }

    fn next_input(&self, r: &mut Reader<'_>) -> Option<u32> {
        let u = r.next_u16_le()?;
        Some(
            self.map
                .get(&u)
                .map_or_else(|| u32::from(u), |&idx| VN_STD_CHAR_OFFSET + u32::from(idx)),
        )
    }

    fn put_char(out: &mut Vec<u8>, std_char: u32) {
        let u = if std_char >= VN_STD_CHAR_OFFSET {
            UNICODE_TABLE[(std_char - VN_STD_CHAR_OFFSET) as usize]
        } else {
            std_char as u16
        };
        out.extend_from_slice(&u.to_le_bytes());
    }
}

#[derive(Debug)]
pub struct UnicodeUtf8Codec {
    map: BTreeMap<u16, u16>,
}

impl UnicodeUtf8Codec {
    fn new() -> Self {
        Self {
            map: build_unicode_map(),
        }
    }

    fn next_input(&self, r: &mut Reader<'_>) -> Option<u32> {
        let first = r.next_u8()?;
        let uni_ch: u16 = if first < 0x80 {
            u16::from(first)
        } else if (first & 0xE0) == 0xC0 {
            let second = r.peek_u8()?;
            if (second & 0xC0) != 0x80 {
                return Some(INVALID_STD_CHAR);
            }
            r.next_u8();
            (u16::from(first & 0x1F) << 6) | u16::from(second & 0x3F)
        } else if (first & 0xF0) == 0xE0 {
            let second = r.peek_u8()?;
            if (second & 0xC0) != 0x80 {
                return Some(INVALID_STD_CHAR);
            }
            r.next_u8();
            let third = r.peek_u8()?;
            if (third & 0xC0) != 0x80 {
                return Some(INVALID_STD_CHAR);
            }
            r.next_u8();
            (u16::from(first & 0x0F) << 12)
                | (u16::from(second & 0x3F) << 6)
                | u16::from(third & 0x3F)
        } else {
            return Some(INVALID_STD_CHAR);
        };

        Some(
            self.map
                .get(&uni_ch)
                .map_or_else(|| u32::from(uni_ch), |&idx| VN_STD_CHAR_OFFSET + u32::from(idx)),
        )
    }

    fn put_char(out: &mut Vec<u8>, std_char: u32) {
        let u = if std_char >= VN_STD_CHAR_OFFSET {
            UNICODE_TABLE[(std_char - VN_STD_CHAR_OFFSET) as usize]
        } else {
            std_char as u16
        };
        if u < 0x0080 {
            out.push(u as u8);
        } else if u < 0x0800 {
            out.push(0xC0 | ((u >> 6) as u8));
            out.push(0x80 | ((u & 0x003F) as u8));
        } else {
            out.push(0xE0 | ((u >> 12) as u8));
            out.push(0x80 | (((u >> 6) & 0x003F) as u8));
            out.push(0x80 | ((u & 0x003F) as u8));
        }
    }
}

#[derive(Debug)]
pub struct UnicodeCompCodec {
    map: BTreeMap<u32, u16>,
}

impl UnicodeCompCodec {
    fn new() -> Self {
        let mut map = BTreeMap::new();
        for (i, &c) in UNICODE_COMPOSITE.iter().enumerate() {
            map.entry(c).or_insert(i as u16);
        }
        for (i, &u) in UNICODE_TABLE.iter().enumerate() {
            let uc = u32::from(u);
            if uc != UNICODE_COMPOSITE[i] {
                map.entry(uc).or_insert(i as u16);
            }
        }
        Self { map }
    }

    fn next_input(&self, r: &mut Reader<'_>) -> Option<u32> {
        let w = r.next_u16_le()?;
        let mut comp = u32::from(w);
        let Some(&idx0) = self.map.get(&comp) else {
            return Some(comp);
        };
        let mut std_char = VN_STD_CHAR_OFFSET + u32::from(idx0);
        if let Some(hi) = r.peek_u16_le() {
            if hi > 0 {
                comp += u32::from(hi) << 16;
                if let Some(&idx1) = self.map.get(&comp) {
                    std_char = VN_STD_CHAR_OFFSET + u32::from(idx1);
                    r.next_u16_le();
                }
            }
        }
        Some(std_char)
    }

    fn put_char(out: &mut Vec<u8>, std_char: u32) {
        if std_char >= VN_STD_CHAR_OFFSET {
            let c = UNICODE_COMPOSITE[(std_char - VN_STD_CHAR_OFFSET) as usize];
            let lo = (c & 0xFFFF) as u16;
            let hi = (c >> 16) as u16;
            out.extend_from_slice(&lo.to_le_bytes());
            if hi > 0 {
                out.extend_from_slice(&hi.to_le_bytes());
            }
        } else {
            out.extend_from_slice(&(std_char as u16).to_le_bytes());
        }
    }
}

#[derive(Debug)]
pub struct NcrCodec {
    hex: bool,
    map: BTreeMap<u16, u16>,
}

impl NcrCodec {
    fn new(hex: bool) -> Self {
        Self {
            hex,
            map: build_unicode_map(),
        }
    }

    fn next_input(&self, r: &mut Reader<'_>) -> Option<u32> {
        let ch = r.next_u8()?;
        let mut uni_ch = u16::from(ch);
        if ch == b'&' && r.peek_u8() == Some(b'#') {
            r.next_u8();
            if let Some(kind) = r.peek_u8() {
                if kind != b'x' && kind != b'X' {
                    let mut code: u16 = 0;
                    let mut digits = 0;
                    while let Some(d) = r.peek_u8() {
                        if !d.is_ascii_digit() || digits >= 5 {
                            break;
                        }
                        r.next_u8();
                        code = code.wrapping_mul(10).wrapping_add(u16::from(d - b'0'));
                        digits += 1;
                    }
                    if r.peek_u8() == Some(b';') {
                        r.next_u8();
                        uni_ch = code;
                    }
                } else {
                    r.next_u8();
                    let mut code: u16 = 0;
                    let mut digits = 0;
                    while let Some(d) = r.peek_u8() {
                        if !d.is_ascii_hexdigit() || digits >= 4 {
                            break;
                        }
                        r.next_u8();
                        code = (code << 4) + hex_val(d);
                        digits += 1;
                    }
                    if r.peek_u8() == Some(b';') {
                        r.next_u8();
                        uni_ch = code;
                    }
                }
            }
        }
        Some(
            self.map
                .get(&uni_ch)
                .map_or_else(|| u32::from(uni_ch), |&idx| VN_STD_CHAR_OFFSET + u32::from(idx)),
        )
    }

    fn put_char(&self, out: &mut Vec<u8>, std_char: u32) {
        let u = if std_char >= VN_STD_CHAR_OFFSET {
            UNICODE_TABLE[(std_char - VN_STD_CHAR_OFFSET) as usize]
        } else {
            std_char as u16
        };
        if self.hex {
            if u < 256 {
                out.push(u as u8);
            } else {
                out.extend_from_slice(format!("&#x{u:X};").as_bytes());
            }
        } else if u < 128 {
            out.push(u as u8);
        } else {
            out.extend_from_slice(format!("&#{u};").as_bytes());
        }
    }
}

#[derive(Debug)]
pub struct UnicodeCStringCodec {
    map: BTreeMap<u16, u16>,
    prev_is_hex: bool,
}

impl UnicodeCStringCodec {
    fn new() -> Self {
        Self {
            map: build_unicode_map(),
            prev_is_hex: false,
        }
    }

    fn next_input(&self, r: &mut Reader<'_>) -> Option<u32> {
        let ch = r.next_u8()?;
        let mut uni_ch = u16::from(ch);
        if ch == b'\\' && matches!(r.peek_u8(), Some(b'x' | b'X')) {
            r.next_u8();
            let mut code: u16 = 0;
            let mut digits = 0;
            while let Some(d) = r.peek_u8() {
                if !d.is_ascii_hexdigit() || digits >= 4 {
                    break;
                }
                r.next_u8();
                code = (code << 4) + hex_val(d);
                digits += 1;
            }
            uni_ch = code;
        }
        Some(
            self.map
                .get(&uni_ch)
                .map_or_else(|| u32::from(uni_ch), |&idx| VN_STD_CHAR_OFFSET + u32::from(idx)),
        )
    }

    fn put_char(&mut self, out: &mut Vec<u8>, std_char: u32) {
        let u = if std_char >= VN_STD_CHAR_OFFSET {
            UNICODE_TABLE[(std_char - VN_STD_CHAR_OFFSET) as usize]
        } else {
            std_char as u16
        };
        let is_hex_digit = u8::try_from(u).is_ok_and(|b| b.is_ascii_hexdigit());
        if u < 256 && (!is_hex_digit || !self.prev_is_hex) {
            out.push(u as u8);
        } else {
            out.extend_from_slice(format!("\\x{u:X}").as_bytes());
            self.prev_is_hex = true;
        }
    }
}

#[derive(Debug)]
pub struct ViqrCodec {
    std_map: [u16; 256],
    at_word_beginning: bool,
    escape_bowl: bool,
    escape_roof: bool,
    escape_hook: bool,
    escape_tone: bool,
    got_tone: bool,
    esc_all: bool,
    no_out_esc: bool,
    pub suspicious: bool,
    in_esc_patterns: PatternList,
    out_esc_patterns: PatternList,
}

impl ViqrCodec {
    fn new() -> Self {
        let mut std_map = [0u16; 256];
        for (i, &dw) in VIQR_TABLE.iter().enumerate() {
            if (dw & 0xFFFF_FF00) == 0 {
                std_map[dw as usize] = (i as u16) + 256;
            }
        }
        std_map[b'\'' as usize] = 2;
        std_map[b'`' as usize] = 4;
        std_map[b'?' as usize] = 6;
        std_map[b'~' as usize] = 8;
        std_map[b'.' as usize] = 10;
        std_map[b'^' as usize] = 12;
        std_map[b'(' as usize] = 24;
        std_map[b'+' as usize] = 26;
        std_map[b'*' as usize] = 26;

        Self {
            std_map,
            at_word_beginning: true,
            escape_bowl: false,
            escape_roof: false,
            escape_hook: false,
            escape_tone: false,
            got_tone: false,
            esc_all: false,
            no_out_esc: false,
            suspicious: false,
            in_esc_patterns: PatternList::viqr_escapes(),
            out_esc_patterns: PatternList::viqr_escapes(),
        }
    }

    fn start_input(&mut self, opts: &ConvertOptions) {
        self.suspicious = false;
        self.at_word_beginning = true;
        self.got_tone = false;
        self.esc_all = false;
        if opts.viqr_escape {
            self.in_esc_patterns.reset();
        }
    }

    fn next_input(&mut self, r: &mut Reader<'_>, opts: &ConvertOptions) -> Option<u32> {
        let mut ch1 = r.next_u8()?;
        let mut std_char = u32::from(self.std_map[ch1 as usize]);

        if opts.viqr_escape && self.in_esc_patterns.feed(ch1) {
            self.esc_all = true;
        }
        if self.esc_all && matches!(ch1, b' ' | b'\t' | b'\r' | b'\n') {
            self.esc_all = false;
        }

        if ch1 == b'\\' {
            if let Some(next) = r.next_u8() {
                ch1 = next;
                std_char = u32::from(ch1);
            }
        }

        if std_char < 256 {
            std_char = u32::from(ch1);
        } else if !self.esc_all && !r.eos() {
            if let Some(ch2) = r.peek_u8() {
                let upper = ch1.to_ascii_uppercase();
                if self.at_word_beginning && upper == b'D' && matches!(ch2, b'd' | b'D') {
                    r.next_u8();
                    std_char += 2;
                } else {
                    let index = self.std_map[ch2 as usize];
                    let cond = if self.suspicious {
                        is_ascii_vowel(ch1)
                            && (index == 2
                                || index == 4
                                || index == 8
                                || (index == 12 && matches!(upper, b'A' | b'E' | b'O'))
                                || (index == 24 && upper == b'A')
                                || (index == 26 && matches!(upper, b'O' | b'U')))
                    } else {
                        is_ascii_vowel(ch1)
                            && ((index > 0
                                && index <= 10
                                && (!self.got_tone || (index != 6 && index != 10)))
                                || (index == 12 && matches!(upper, b'A' | b'E' | b'O'))
                                || (index == 24 && upper == b'A')
                                || (index == 26 && matches!(upper, b'O' | b'U')))
                    };
                    if cond {
                        if self.suspicious {
                            self.suspicious = false;
                        }
                        if index > 0 {
                            self.got_tone = true;
                        }
                        r.next_u8();
                        let mut offset = self.std_map[ch2 as usize];
                        if offset == 26 {
                            offset = 24;
                        }
                        if offset == 24 && matches!(ch1, b'u' | b'U') {
                            offset = 12;
                        }
                        std_char += u32::from(offset);

                        if let Some(ch3) = r.peek_u8() {
                            if index > 10 && self.std_map[ch3 as usize] > 0 && self.std_map[ch3 as usize] <= 10
                            {
                                r.next_u8();
                                std_char += u32::from(self.std_map[ch3 as usize]);
                            }
                        }
                    }
                }
            }
        }

        self.at_word_beginning = std_char < 256;
        if std_char < 256 {
            self.got_tone = false;
        }
        if std_char >= 256 {
            std_char += VN_STD_CHAR_OFFSET - 256;
        }
        Some(std_char)
    }

    fn put_char(&mut self, out: &mut Vec<u8>, std_char: u32, opts: &ConvertOptions) {
        if std_char >= VN_STD_CHAR_OFFSET {
            let dw = VIQR_TABLE[(std_char - VN_STD_CHAR_OFFSET) as usize];
            let first = (dw & 0xFF) as u8;
            let first_upper = first.to_ascii_uppercase();
            out.push(first);
            if self.out_esc_patterns.feed(first) {
                self.no_out_esc = true;
            }
            if self.no_out_esc && matches!(first, b' ' | b'\t' | b'\r' | b'\n') {
                self.no_out_esc = false;
            }

            if (dw & 0x0000_FF00) != 0 {
                let second = ((dw >> 8) & 0xFF) as u8;
                out.push(second);
                if (dw & 0x00FF_0000) != 0 {
                    out.push(((dw >> 16) & 0xFF) as u8);
                    self.escape_tone = false;
                } else {
                    let index = self.std_map[second as usize];
                    self.escape_tone = matches!(index, 12 | 24 | 26);
                }
                self.out_esc_patterns.reset();
                self.escape_bowl = false;
                self.escape_hook = false;
                self.escape_roof = false;
            } else {
                self.escape_tone = is_ascii_vowel(first);
                self.escape_bowl = first_upper == b'A';
                self.escape_hook = matches!(first_upper, b'U' | b'O');
                self.escape_roof = matches!(first_upper, b'A' | b'E' | b'O');
            }
        } else {
            if std_char > 255 {
                out.push(PAD_CHAR);
                if self.out_esc_patterns.feed(PAD_CHAR) {
                    self.no_out_esc = true;
                }
            } else {
                let b = std_char as u8;
                let index = self.std_map[b as usize];
                if !opts.viqr_mixed
                    && !self.no_out_esc
                    && (b == b'\\'
                        || (index > 0 && index <= 10 && self.escape_tone)
                        || (index == 12 && self.escape_roof)
                        || (index == 24 && self.escape_bowl)
                        || (index == 26 && self.escape_hook))
                {
                    out.push(b'\\');
                    if self.out_esc_patterns.feed(b'\\') {
                        self.no_out_esc = true;
                    }
                }
                out.push(b);
                if self.out_esc_patterns.feed(b) {
                    self.no_out_esc = true;
                }
                if self.no_out_esc && matches!(b, b' ' | b'\t' | b'\r' | b'\n') {
                    self.no_out_esc = false;
                }
            }
            self.escape_bowl = false;
            self.escape_roof = false;
            self.escape_hook = false;
            self.escape_tone = false;
        }
    }
}

#[derive(Debug)]
pub struct Utf8ViqrCodec {
    utf8: UnicodeUtf8Codec,
    viqr: ViqrCodec,
}

impl Utf8ViqrCodec {
    fn new() -> Self {
        Self {
            utf8: UnicodeUtf8Codec::new(),
            viqr: ViqrCodec::new(),
        }
    }

    fn next_input(&mut self, r: &mut Reader<'_>, opts: &ConvertOptions) -> Option<u32> {
        let ch = r.peek_u8()?;
        if ch > 0xBF && ch < 0xFE {
            self.viqr.start_input(opts);
            self.viqr.suspicious = true;
            self.utf8.next_input(r)
        } else {
            self.viqr.next_input(r, opts)
        }
    }

    fn put_char(&mut self, out: &mut Vec<u8>, std_char: u32, opts: &ConvertOptions) {
        self.viqr.put_char(out, std_char, opts);
    }
}

fn hex_val(b: u8) -> u16 {
    match b {
        b'0'..=b'9' => u16::from(b - b'0'),
        b'a'..=b'f' => u16::from(b - b'a' + 10),
        b'A'..=b'F' => u16::from(b - b'A' + 10),
        _ => 0,
    }
}
