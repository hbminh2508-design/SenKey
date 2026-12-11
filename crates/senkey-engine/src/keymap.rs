// SenKey - Modern Vietnamese Input Method
// Derived in part from X-UniKey 1.0.4 (Copyright (C) 2000-2005 Pham Kim Long).
// SPDX-License-Identifier: GPL-3.0-or-later

//! Input method mappings (Telex, Simple Telex, VNI, VIQR, MsVi, Custom)
//! and keystroke classification matching `inputproc.cpp` / `usrkeymap.cpp`.

use crate::lexi::VnLexiName;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InputMethod {
    Telex,
    SimpleTelex,
    Vni,
    Viqr,
    MsVi,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyAction {
    RoofAll,
    RoofA,
    RoofE,
    RoofO,
    HookAll,
    HookUo,
    HookU,
    HookO,
    Bowl,
    Dd,
    Tone(u8),
    TelexW,
    MapChar(VnLexiName),
    EscChar,
    Normal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CharType {
    Vn,
    WordBreak,
    NonVn,
    Reset,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyEvent {
    pub action: KeyAction,
    pub char_type: CharType,
    pub vn_sym: Option<VnLexiName>,
    pub key_code: u32,
    pub tone: u8,
}

const WORD_BREAK_SYMS: &[u8] = b",;:.\"'!? <>=+-*/\\_@#$%&(){}[]|";

const UKC_MAP: [CharType; 256] = {
    let mut m = [CharType::NonVn; 256];
    let mut c = 0usize;
    while c <= 32 {
        m[c] = CharType::Reset;
        c += 1;
    }
    let mut ch = b'a';
    while ch <= b'z' {
        m[ch as usize] = CharType::Vn;
        ch += 1;
    }
    let mut ch_u = b'A';
    while ch_u <= b'Z' {
        m[ch_u as usize] = CharType::Vn;
        ch_u += 1;
    }
    let asc_vn: [usize; 32] = [
        0xC0, 0xC1, 0xC2, 0xC3, 0xC8, 0xC9, 0xCA, 0xCC, 0xCD, 0xD2, 0xD3, 0xD4, 0xD5, 0xD9, 0xDA,
        0xDD, 0xE0, 0xE1, 0xE2, 0xE3, 0xE8, 0xE9, 0xEA, 0xEC, 0xED, 0xF2, 0xF3, 0xF4, 0xF5, 0xF9,
        0xFA, 0xFD,
    ];
    let mut i = 0;
    while i < asc_vn.len() {
        m[asc_vn[i]] = CharType::Vn;
        i += 1;
    }
    m[b'j' as usize] = CharType::NonVn;
    m[b'J' as usize] = CharType::NonVn;
    m[b'f' as usize] = CharType::NonVn;
    m[b'F' as usize] = CharType::NonVn;
    m[b'w' as usize] = CharType::NonVn;
    m[b'W' as usize] = CharType::NonVn;

    let mut w = 0;
    while w < WORD_BREAK_SYMS.len() {
        m[WORD_BREAK_SYMS[w] as usize] = CharType::WordBreak;
        w += 1;
    }
    m
};

const TELEX_MAPPING: &[(u8, KeyAction)] = &[
    (b'Z', KeyAction::Tone(0)),
    (b'S', KeyAction::Tone(1)),
    (b'F', KeyAction::Tone(2)),
    (b'R', KeyAction::Tone(3)),
    (b'X', KeyAction::Tone(4)),
    (b'J', KeyAction::Tone(5)),
    (b'W', KeyAction::TelexW),
    (b'A', KeyAction::RoofA),
    (b'E', KeyAction::RoofE),
    (b'O', KeyAction::RoofO),
    (b'D', KeyAction::Dd),
    (b'[', KeyAction::MapChar(VnLexiName::oh)),
    (b']', KeyAction::MapChar(VnLexiName::uh)),
    (b'{', KeyAction::MapChar(VnLexiName::Oh)),
    (b'}', KeyAction::MapChar(VnLexiName::Uh)),
];

const SIMPLE_TELEX_MAPPING: &[(u8, KeyAction)] = &[
    (b'Z', KeyAction::Tone(0)),
    (b'S', KeyAction::Tone(1)),
    (b'F', KeyAction::Tone(2)),
    (b'R', KeyAction::Tone(3)),
    (b'X', KeyAction::Tone(4)),
    (b'J', KeyAction::Tone(5)),
    (b'W', KeyAction::HookAll),
    (b'A', KeyAction::RoofA),
    (b'E', KeyAction::RoofE),
    (b'O', KeyAction::RoofO),
    (b'D', KeyAction::Dd),
];

const VNI_MAPPING: &[(u8, KeyAction)] = &[
    (b'0', KeyAction::Tone(0)),
    (b'1', KeyAction::Tone(1)),
    (b'2', KeyAction::Tone(2)),
    (b'3', KeyAction::Tone(3)),
    (b'4', KeyAction::Tone(4)),
    (b'5', KeyAction::Tone(5)),
    (b'6', KeyAction::RoofAll),
    (b'7', KeyAction::HookUo),
    (b'8', KeyAction::Bowl),
    (b'9', KeyAction::Dd),
];

const VIQR_MAPPING: &[(u8, KeyAction)] = &[
    (b'0', KeyAction::Tone(0)),
    (b'\'', KeyAction::Tone(1)),
    (b'`', KeyAction::Tone(2)),
    (b'?', KeyAction::Tone(3)),
    (b'~', KeyAction::Tone(4)),
    (b'.', KeyAction::Tone(5)),
    (b'^', KeyAction::RoofAll),
    (b'+', KeyAction::HookUo),
    (b'*', KeyAction::HookUo),
    (b'(', KeyAction::Bowl),
    (b'D', KeyAction::Dd),
    (b'\\', KeyAction::EscChar),
];

const MSVI_MAPPING: &[(u8, KeyAction)] = &[
    (b'5', KeyAction::Tone(2)),
    (b'%', KeyAction::Tone(2)),
    (b'6', KeyAction::Tone(3)),
    (b'^', KeyAction::Tone(3)),
    (b'7', KeyAction::Tone(4)),
    (b'&', KeyAction::Tone(4)),
    (b'8', KeyAction::Tone(1)),
    (b'*', KeyAction::Tone(1)),
    (b'9', KeyAction::Tone(5)),
    (b'(', KeyAction::Tone(5)),
    (b'1', KeyAction::MapChar(VnLexiName::ab)),
    (b'!', KeyAction::MapChar(VnLexiName::Ab)),
    (b'2', KeyAction::MapChar(VnLexiName::ar)),
    (b'@', KeyAction::MapChar(VnLexiName::Ar)),
    (b'3', KeyAction::MapChar(VnLexiName::er)),
    (b'#', KeyAction::MapChar(VnLexiName::Er)),
    (b'4', KeyAction::MapChar(VnLexiName::or)),
    (b'$', KeyAction::MapChar(VnLexiName::Or)),
    (b'0', KeyAction::MapChar(VnLexiName::dd)),
    (b')', KeyAction::MapChar(VnLexiName::DD)),
    (b'[', KeyAction::MapChar(VnLexiName::uh)),
    (b']', KeyAction::MapChar(VnLexiName::oh)),
    (b'{', KeyAction::MapChar(VnLexiName::Uh)),
    (b'}', KeyAction::MapChar(VnLexiName::Oh)),
];

const ACTION_LABELS: &[(&str, KeyAction)] = &[
    ("Tone0", KeyAction::Tone(0)),
    ("Tone1", KeyAction::Tone(1)),
    ("Tone2", KeyAction::Tone(2)),
    ("Tone3", KeyAction::Tone(3)),
    ("Tone4", KeyAction::Tone(4)),
    ("Tone5", KeyAction::Tone(5)),
    ("Roof-All", KeyAction::RoofAll),
    ("Roof-A", KeyAction::RoofA),
    ("Roof-E", KeyAction::RoofE),
    ("Roof-O", KeyAction::RoofO),
    ("Hook-Bowl", KeyAction::HookAll),
    ("Hook-UO", KeyAction::HookUo),
    ("Hook-U", KeyAction::HookU),
    ("Hook-O", KeyAction::HookO),
    ("Bowl", KeyAction::Bowl),
    ("D-Mark", KeyAction::Dd),
    ("Telex-W", KeyAction::TelexW),
    ("Escape", KeyAction::EscChar),
    ("DD", KeyAction::MapChar(VnLexiName::DD)),
    ("dd", KeyAction::MapChar(VnLexiName::dd)),
    ("A^", KeyAction::MapChar(VnLexiName::Ar)),
    ("a^", KeyAction::MapChar(VnLexiName::ar)),
    ("A(", KeyAction::MapChar(VnLexiName::Ab)),
    ("a(", KeyAction::MapChar(VnLexiName::ab)),
    ("E^", KeyAction::MapChar(VnLexiName::Er)),
    ("e^", KeyAction::MapChar(VnLexiName::er)),
    ("O^", KeyAction::MapChar(VnLexiName::Or)),
    ("o^", KeyAction::MapChar(VnLexiName::or)),
    ("O+", KeyAction::MapChar(VnLexiName::Oh)),
    ("o+", KeyAction::MapChar(VnLexiName::oh)),
    ("U+", KeyAction::MapChar(VnLexiName::Uh)),
    ("u+", KeyAction::MapChar(VnLexiName::uh)),
];

#[derive(Debug, Clone)]
pub struct CustomKeyMap {
    pub pairs: Vec<(u8, KeyAction)>,
}

impl CustomKeyMap {
    /// Parses a UniKey user keymap text (compatible with `UkLoadKeyOrderMap`).
    /// Fixes ticket #785 by allowing any printable ASCII trigger key (including `;` when quoted or single key before `=`).
    pub fn parse(content: &str) -> Result<Self, String> {
        let mut pairs = Vec::new();
        let mut seen = [false; 256];

        for (line_idx, raw_line) in content.lines().enumerate() {
            let trimmed = raw_line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Some(after_semi) = trimmed.strip_prefix(';') {
                if !after_semi.trim_start().starts_with('=') {
                    continue;
                }
            }
            // Allow `key = Action` where `;` comments start after `=` or at start of line
            let Some(eq_pos) = raw_line.find('=') else {
                continue;
            };
            let lhs = raw_line[..eq_pos].trim();
            let rhs_raw = &raw_line[eq_pos + 1..];
            let rhs = rhs_raw.split(';').next().unwrap_or("").trim();

            let key_byte = if lhs.len() == 1 && lhs.is_ascii() {
                lhs.as_bytes()[0]
            } else {
                return Err(format!(
                    "Line {}: key must be single ASCII char, got '{lhs}'",
                    line_idx + 1
                ));
            };

            let action = ACTION_LABELS
                .iter()
                .find(|(label, _)| *label == rhs)
                .map(|(_, act)| *act)
                .ok_or_else(|| format!("Line {}: unknown action '{rhs}'", line_idx + 1))?;

            if seen[key_byte as usize] {
                continue;
            }
            seen[key_byte as usize] = true;

            let stored_key =
                if !matches!(action, KeyAction::MapChar(_)) && key_byte.is_ascii_lowercase() {
                    key_byte.to_ascii_uppercase()
                } else {
                    key_byte
                };
            pairs.push((stored_key, action));
        }
        Ok(Self { pairs })
    }

    pub fn format_unikey(&self) -> String {
        let mut out = String::from("; SenKey / UniKey user-defined key mapping\n\n");
        for &(key, action) in &self.pairs {
            if let Some((label, _)) = ACTION_LABELS.iter().find(|(_, act)| *act == action) {
                out.push(key as char);
                out.push_str(" = ");
                out.push_str(label);
                out.push('\n');
            }
        }
        out
    }
}

#[derive(Debug, Clone)]
pub struct InputProcessor {
    im: InputMethod,
    key_map: [KeyAction; 256],
}

impl Default for InputProcessor {
    fn default() -> Self {
        Self::new(InputMethod::Telex)
    }
}

impl InputProcessor {
    pub fn new(im: InputMethod) -> Self {
        let mut proc = Self {
            im,
            key_map: [KeyAction::Normal; 256],
        };
        proc.set_im(im);
        proc
    }

    pub fn input_method(&self) -> InputMethod {
        self.im
    }

    pub fn set_im(&mut self, im: InputMethod) {
        self.im = im;
        match im {
            InputMethod::Telex => self.apply_table(TELEX_MAPPING),
            InputMethod::SimpleTelex => self.apply_table(SIMPLE_TELEX_MAPPING),
            InputMethod::Vni => self.apply_table(VNI_MAPPING),
            InputMethod::Viqr => self.apply_table(VIQR_MAPPING),
            InputMethod::MsVi => self.apply_table(MSVI_MAPPING),
            InputMethod::Custom => {}
        }
    }

    pub fn set_custom_map(&mut self, custom: &CustomKeyMap) {
        self.im = InputMethod::Custom;
        self.apply_table(&custom.pairs);
    }

    fn apply_table(&mut self, table: &[(u8, KeyAction)]) {
        self.key_map = [KeyAction::Normal; 256];
        for &(key, action) in table {
            self.key_map[key as usize] = action;
            if !matches!(action, KeyAction::MapChar(_)) {
                if key.is_ascii_lowercase() {
                    self.key_map[key.to_ascii_uppercase() as usize] = action;
                } else if key.is_ascii_uppercase() {
                    self.key_map[key.to_ascii_lowercase() as usize] = action;
                }
            }
        }
    }

    #[inline]
    pub fn char_type(&self, key_code: u32) -> CharType {
        if key_code > 255 {
            if VnLexiName::from_iso_code(key_code).is_some() {
                CharType::Vn
            } else {
                CharType::NonVn
            }
        } else {
            UKC_MAP[key_code as usize]
        }
    }

    pub fn key_code_to_event(&self, key_code: u32) -> KeyEvent {
        if key_code > 255 {
            let vn_sym = VnLexiName::from_iso_code(key_code);
            return KeyEvent {
                action: KeyAction::Normal,
                char_type: if vn_sym.is_some() {
                    CharType::Vn
                } else {
                    CharType::NonVn
                },
                vn_sym,
                key_code,
                tone: 0,
            };
        }

        let action = self.key_map[key_code as usize];
        let tone = match action {
            KeyAction::Tone(t) => t,
            _ => 0,
        };
        if let KeyAction::MapChar(sym) = action {
            KeyEvent {
                action,
                char_type: CharType::Vn,
                vn_sym: Some(sym),
                key_code,
                tone,
            }
        } else {
            KeyEvent {
                action,
                char_type: UKC_MAP[key_code as usize],
                vn_sym: VnLexiName::from_iso_code(key_code),
                key_code,
                tone,
            }
        }
    }

    pub fn key_code_to_symbol(&self, key_code: u32) -> KeyEvent {
        let vn_sym = VnLexiName::from_iso_code(key_code);
        let char_type = if key_code > 255 {
            if vn_sym.is_some() {
                CharType::Vn
            } else {
                CharType::NonVn
            }
        } else {
            UKC_MAP[key_code as usize]
        };
        KeyEvent {
            action: KeyAction::Normal,
            char_type,
            vn_sym,
            key_code,
            tone: 0,
        }
    }
}
