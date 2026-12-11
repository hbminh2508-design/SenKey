// SenKey - Modern Vietnamese Input Method
// Derived in part from X-UniKey 1.0.4 (Copyright (C) 2000-2005 Pham Kim Long).
// SPDX-License-Identifier: GPL-3.0-or-later

//! Core Vietnamese input engine state machine (`SenKeyEngine`), faithfully preserving
//! X-UniKey 1.0.4 rules while eliminating static globals, fixed macro limits, and unsafe pointer math.

use crate::keymap::{CharType, CustomKeyMap, InputMethod, InputProcessor, KeyAction, KeyEvent};
use crate::lexi::VnLexiName;
use crate::macro_table::MacroTable;
use crate::tables::{
    is_valid_cv, is_valid_cvc, lookup_cseq, lookup_vseq, ConSeq, VowelSeq, CSEQ_LIST, VSEQ_LIST,
};

const MAX_ENGINE_BUF: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OutputEncoding {
    /// Precomposed Unicode (NFC / Unicode dựng sẵn — TCVN 6909:2001).
    UnicodeNfc,
    /// Decomposed Unicode (NFD / Unicode tổ hợp compatible with UniKey `UniCompCharset`).
    UnicodeNfd,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputKind {
    CharOutput,
    KeyOutput,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineOptions {
    pub free_marking: bool,
    pub modern_style: bool,
    pub macro_enabled: bool,
    pub always_macro: bool,
    pub strict_spell_check: bool,
    pub spell_check_enabled: bool,
    pub auto_restore_english: bool,
    pub auto_capitalize_sentence: bool,
    pub output_encoding: OutputEncoding,
}

impl Default for EngineOptions {
    fn default() -> Self {
        Self {
            free_marking: true,
            modern_style: false,
            macro_enabled: false,
            always_macro: false,
            strict_spell_check: false,
            spell_check_enabled: true,
            auto_restore_english: false,
            auto_capitalize_sentence: false,
            output_encoding: OutputEncoding::UnicodeNfc,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineOutput {
    /// True if the engine transformed or modified text vs raw pass-through.
    pub changed: bool,
    /// Number of UTF-16 code units before the cursor to replace (for legacy/differential harnesses).
    pub backspaces: usize,
    /// Replacement text emitted starting at `m_changePos` (empty if `changed == false`).
    pub text: String,
    /// Complete active composition word (from word start to cursor), for TSF `ITfComposition`.
    pub composition: String,
    /// True if a word boundary/reset occurred and any active TSF composition should be committed.
    pub committed: bool,
    /// Output classification (`CharOutput` vs `KeyOutput`).
    pub output_kind: OutputKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WordForm {
    NonVn,
    Empty,
    C,
    V,
    Cv,
    Vc,
    Cvc,
}

#[derive(Debug, Clone, Copy)]
struct WordInfo {
    form: WordForm,
    c1_offset: isize,
    v_offset: isize,
    c2_offset: isize,
    vseq: Option<VowelSeq>,
    cseq: Option<ConSeq>,
    caps: bool,
    tone: u8,
    vn_sym: Option<VnLexiName>,
    key_code: u32,
}

impl Default for WordInfo {
    fn default() -> Self {
        Self {
            form: WordForm::Empty,
            c1_offset: -1,
            v_offset: -1,
            c2_offset: -1,
            vseq: None,
            cseq: None,
            caps: false,
            tone: 0,
            vn_sym: None,
            key_code: 0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct KeyBufEntry {
    ev: KeyEvent,
    converted: bool,
}

#[derive(Debug, Clone)]
pub struct SenKeyEngine {
    pub viet_key: bool,
    pub options: EngineOptions,
    pub input: InputProcessor,
    pub macros: MacroTable,

    caps_lock_on: bool,
    shift_pressed: bool,

    buffer: Vec<WordInfo>,
    key_strokes: Vec<KeyBufEntry>,
    single_mode: bool,
    to_escape: bool,
    /// Instance-local flag (fixes `static bool usedAsMapChar` bug in `ukengine.cpp:1176`).
    used_as_map_char: bool,

    // Per-call transient state
    change_pos: usize,
    backs: usize,
    output_written: bool,
    written_text: String,
    reverted: bool,
    key_restored: bool,
    key_restoring: bool,
    out_kind: OutputKind,
    sentence_end_pending: bool,
}

impl Default for SenKeyEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl SenKeyEngine {
    pub fn new() -> Self {
        Self {
            viet_key: true,
            options: EngineOptions::default(),
            input: InputProcessor::new(InputMethod::Telex),
            macros: MacroTable::new(),
            caps_lock_on: false,
            shift_pressed: false,
            buffer: Vec::with_capacity(MAX_ENGINE_BUF),
            key_strokes: Vec::with_capacity(MAX_ENGINE_BUF),
            single_mode: false,
            to_escape: false,
            used_as_map_char: false,
            change_pos: 0,
            backs: 0,
            output_written: false,
            written_text: String::new(),
            reverted: false,
            key_restored: false,
            key_restoring: false,
            out_kind: OutputKind::CharOutput,
            sentence_end_pending: false,
        }
    }

    pub fn set_input_method(&mut self, im: InputMethod) {
        self.input.set_im(im);
        self.reset();
    }

    pub fn set_custom_keymap(&mut self, map: &CustomKeyMap) {
        self.input.set_custom_map(map);
        self.reset();
    }

    pub fn set_caps_state(&mut self, shift_pressed: bool, caps_lock_on: bool) {
        self.shift_pressed = shift_pressed;
        self.caps_lock_on = caps_lock_on;
    }

    pub fn set_single_mode(&mut self) {
        self.single_mode = true;
    }

    pub fn at_word_beginning(&self) -> bool {
        self.buffer.last().is_none_or(|e| e.form == WordForm::Empty)
    }

    pub fn reset(&mut self) {
        self.buffer.clear();
        self.key_strokes.clear();
        self.single_mode = false;
        self.to_escape = false;
        self.used_as_map_char = false;
    }

    /// Processes a character / key code and returns both delta replacement output
    /// and the full active composition string for TSF.
    pub fn process_key(&mut self, mut key_code: u32) -> EngineOutput {
        self.prepare_buffer();
        self.backs = 0;
        self.change_pos = self.buffer.len();
        self.output_written = false;
        self.written_text.clear();
        self.reverted = false;
        self.key_restored = false;
        self.key_restoring = false;
        self.out_kind = OutputKind::CharOutput;

        if self.options.auto_capitalize_sentence && self.sentence_end_pending {
            if let Some(ch) = char::from_u32(key_code) {
                if ch.is_ascii_lowercase() {
                    key_code = (ch.to_ascii_uppercase()) as u32;
                    self.sentence_end_pending = false;
                } else if !ch.is_whitespace() {
                    self.sentence_end_pending = false;
                }
            }
        }

        // If `viet_key` is off, handle `always_macro` cleanly before falling through
        if !self.viet_key && self.options.macro_enabled && self.options.always_macro {
            let ev = self.input.key_code_to_event(key_code);
            if (matches!(ev.char_type, CharType::WordBreak)
                || (ev.char_type == CharType::Reset && ev.key_code == 13))
                && self.macro_match(ev)
            {
                let comp = self.current_composition();
                return EngineOutput {
                    changed: true,
                    backspaces: self.backs,
                    text: self.written_text.clone(),
                    composition: comp,
                    committed: true,
                    output_kind: self.out_kind,
                };
            }
        }

        let mut ev = self.input.key_code_to_event(key_code);
        let was_empty = self.buffer.is_empty();

        let mut ret = if !self.to_escape {
            self.dispatch_action(&mut ev)
        } else {
            self.to_escape = false;
            if self.buffer.is_empty() || matches!(ev.action, KeyAction::Normal | KeyAction::EscChar)
            {
                self.process_append(&ev)
            } else {
                self.buffer.pop();
                self.process_append(&ev);
                if !self.buffer.is_empty() {
                    self.mark_change(self.buffer.len() - 1);
                }
                true
            }
        };

        if self.viet_key
            && !self.buffer.is_empty()
            && self
                .buffer
                .last()
                .is_some_and(|e| e.form == WordForm::NonVn)
            && ev.char_type == CharType::Vn
            && (!self.options.spell_check_enabled || self.single_mode)
        {
            ret = self.process_no_spell_check(&ev);
        }

        if !self.buffer.is_empty() {
            ev.char_type = self.input.char_type(ev.key_code);
            self.key_strokes.push(KeyBufEntry {
                ev,
                converted: ret && !self.key_restored,
            });
        }

        // Track sentence terminator for optional auto-capitalization (#777)
        if self.options.auto_capitalize_sentence {
            if matches!(ev.key_code, 46 | 33 | 63) {
                // '.', '!', '?'
                self.sentence_end_pending = true;
            } else if ev.char_type == CharType::Vn {
                self.sentence_end_pending = false;
            }
        }

        let committed = (!was_empty && self.buffer.is_empty())
            || ev.char_type == CharType::WordBreak
            || ev.char_type == CharType::Reset;

        if !ret {
            return EngineOutput {
                changed: false,
                backspaces: 0,
                text: String::new(),
                composition: self.current_composition(),
                committed,
                output_kind: self.out_kind,
            };
        }

        let text = if self.output_written {
            self.written_text.clone()
        } else {
            self.format_buffer_range(self.change_pos, self.buffer.len())
        };

        EngineOutput {
            changed: true,
            backspaces: self.backs,
            text,
            composition: self.current_composition(),
            committed,
            output_kind: self.out_kind,
        }
    }

    /// Passes a character into the buffer without Vietnamese transformation.
    pub fn pass(&mut self, key_code: u32) {
        let ev = self.input.key_code_to_event(key_code);
        self.process_append(&ev);
    }

    /// Processes a Backspace keypress on the active buffer.
    pub fn process_backspace(&mut self) -> EngineOutput {
        self.out_kind = OutputKind::CharOutput;
        if !self.viet_key || self.buffer.is_empty() {
            return EngineOutput {
                changed: false,
                backspaces: 0,
                text: String::new(),
                composition: self.current_composition(),
                committed: false,
                output_kind: OutputKind::CharOutput,
            };
        }

        self.backs = 0;
        self.change_pos = self.buffer.len();
        let last_idx = self.buffer.len() - 1;
        self.mark_change(last_idx);

        let cur = self.buffer[last_idx];
        let prev_is_c_or_coda = last_idx > 0
            && matches!(
                self.buffer[last_idx - 1].form,
                WordForm::C | WordForm::Cvc | WordForm::Vc
            );

        if last_idx == 0
            || matches!(cur.form, WordForm::Empty | WordForm::NonVn | WordForm::C)
            || prev_is_c_or_coda
        {
            self.buffer.pop();
            self.synch_key_stroke_buffer();
            return EngineOutput {
                changed: self.backs > 1,
                backspaces: self.backs,
                text: String::new(),
                composition: self.current_composition(),
                committed: false,
                output_kind: OutputKind::CharOutput,
            };
        }

        let v_end = last_idx.saturating_sub(cur.v_offset.max(0) as usize);
        let Some(vs) = self.buffer.get(v_end).and_then(|w| w.vseq) else {
            self.buffer.pop();
            self.synch_key_stroke_buffer();
            return EngineOutput {
                changed: self.backs > 1,
                backspaces: self.backs,
                text: String::new(),
                composition: self.current_composition(),
                committed: false,
                output_kind: OutputKind::CharOutput,
            };
        };

        let v_start = v_end + 1 - VSEQ_LIST[vs as usize].len;
        let new_vs_opt = self.buffer[last_idx - 1].vseq;
        let cur_tone_pos = v_start + self.get_tone_position(vs, v_end == last_idx);
        let tone = self.buffer[cur_tone_pos].tone;

        let Some(new_vs) = new_vs_opt else {
            self.buffer.pop();
            self.synch_key_stroke_buffer();
            return EngineOutput {
                changed: self.backs > 1,
                backspaces: self.backs,
                text: String::new(),
                composition: self.current_composition(),
                committed: false,
                output_kind: OutputKind::CharOutput,
            };
        };
        let new_tone_pos = v_start + self.get_tone_position(new_vs, true);

        if tone == 0 || cur_tone_pos == new_tone_pos || (cur_tone_pos == last_idx && cur.tone != 0)
        {
            self.buffer.pop();
            self.synch_key_stroke_buffer();
            return EngineOutput {
                changed: self.backs > 1,
                backspaces: self.backs,
                text: String::new(),
                composition: self.current_composition(),
                committed: false,
                output_kind: OutputKind::CharOutput,
            };
        }

        self.mark_change(new_tone_pos);
        self.buffer[new_tone_pos].tone = tone;
        self.mark_change(cur_tone_pos);
        self.buffer[cur_tone_pos].tone = 0;
        self.buffer.pop();
        self.synch_key_stroke_buffer();

        let text = self.format_buffer_range(self.change_pos, self.buffer.len());
        EngineOutput {
            changed: true,
            backspaces: self.backs,
            text,
            composition: self.current_composition(),
            committed: false,
            output_kind: OutputKind::CharOutput,
        }
    }

    /// Manually reverts the current word back to its raw ASCII keystrokes.
    pub fn restore_key_strokes(&mut self) -> EngineOutput {
        self.out_kind = OutputKind::KeyOutput;
        if !self.last_word_has_vn_mark() {
            return EngineOutput {
                changed: false,
                backspaces: 0,
                text: String::new(),
                composition: self.current_composition(),
                committed: false,
                output_kind: OutputKind::KeyOutput,
            };
        }

        self.backs = 0;
        self.change_pos = self.buffer.len();

        let Some((restored_backs, restored_text)) = self.restore_key_strokes_internal() else {
            return EngineOutput {
                changed: false,
                backspaces: 0,
                text: String::new(),
                composition: self.current_composition(),
                committed: false,
                output_kind: OutputKind::KeyOutput,
            };
        };

        EngineOutput {
            changed: true,
            backspaces: restored_backs,
            text: restored_text,
            composition: self.current_composition(),
            committed: false,
            output_kind: OutputKind::KeyOutput,
        }
    }

    /// Returns the active syllable (all characters since the last word break).
    pub fn current_composition(&self) -> String {
        let start = self
            .buffer
            .iter()
            .rposition(|e| e.form == WordForm::Empty)
            .map_or(0, |idx| idx + 1);
        self.format_buffer_range(start, self.buffer.len())
    }

    fn dispatch_action(&mut self, ev: &mut KeyEvent) -> bool {
        match ev.action {
            KeyAction::RoofAll | KeyAction::RoofA | KeyAction::RoofE | KeyAction::RoofO => {
                self.process_roof(ev)
            }
            KeyAction::HookAll
            | KeyAction::HookUo
            | KeyAction::HookU
            | KeyAction::HookO
            | KeyAction::Bowl => self.process_hook(ev),
            KeyAction::Dd => self.process_dd(ev),
            KeyAction::Tone(_) => self.process_tone(ev),
            KeyAction::TelexW => self.process_telex_w(ev),
            KeyAction::MapChar(_) => self.process_map_char(ev),
            KeyAction::EscChar => self.process_esc_char(ev),
            KeyAction::Normal => self.process_append(ev),
        }
    }

    fn process_roof(&mut self, ev: &KeyEvent) -> bool {
        if !self.viet_key || self.buffer.is_empty() {
            return self.process_append(ev);
        }
        let m_current = self.buffer.len() - 1;
        if self.buffer[m_current].v_offset < 0 {
            return self.process_append(ev);
        }

        let target = match ev.action {
            KeyAction::RoofA => Some(VnLexiName::ar),
            KeyAction::RoofE => Some(VnLexiName::er),
            KeyAction::RoofO => Some(VnLexiName::or),
            _ => None,
        };

        let v_end = m_current - self.buffer[m_current].v_offset as usize;
        let Some(vs) = self.buffer[v_end].vseq else {
            return self.process_append(ev);
        };
        let v_start = v_end + 1 - VSEQ_LIST[vs as usize].len;
        let cur_tone_pos = v_start + self.get_tone_position(vs, v_end == m_current);
        let tone = self.buffer[cur_tone_pos].tone;

        let mut double_change_uo = false;
        let new_vs_opt = if matches!(
            vs,
            VowelSeq::VsUho | VowelSeq::VsUhoh | VowelSeq::VsUhoi | VowelSeq::VsUhohi
        ) {
            double_change_uo = true;
            lookup_vseq(
                Some(VnLexiName::u),
                Some(VnLexiName::or),
                VSEQ_LIST[vs as usize].v[2],
            )
        } else {
            VSEQ_LIST[vs as usize].with_roof
        };

        let mut roof_removed = false;
        let new_vs: VowelSeq;

        if let Some(cand_vs) = new_vs_opt {
            let p_info = &VSEQ_LIST[cand_vs as usize];
            if let (Some(target_sym), Some(rp)) = (target, p_info.roof_pos) {
                if p_info.v[rp] != Some(target_sym) {
                    return self.process_append(ev);
                }
            }

            let c1 = self.get_c1_at(m_current);
            let c2 = self.get_c2_at(m_current);
            if !is_valid_cvc(c1, Some(cand_vs), c2) {
                return self.process_append(ev);
            }

            let change_pos = if double_change_uo {
                v_start
            } else {
                v_start + p_info.roof_pos.unwrap_or(0)
            };

            if !self.options.free_marking && change_pos != m_current {
                return self.process_append(ev);
            }
            self.mark_change(change_pos);
            if double_change_uo {
                self.buffer[v_start].vn_sym = Some(VnLexiName::u);
                self.buffer[v_start + 1].vn_sym = Some(VnLexiName::or);
            } else if let Some(rp) = p_info.roof_pos {
                self.buffer[change_pos].vn_sym = p_info.v[rp];
            }
            new_vs = cand_vs;
        } else {
            let Some(rp) = VSEQ_LIST[vs as usize].roof_pos else {
                return self.process_append(ev);
            };
            let cur_ch = self.buffer[v_start + rp].vn_sym;
            if let Some(target_sym) = target {
                if cur_ch != Some(target_sym) {
                    return self.process_append(ev);
                }
            }
            let new_ch = match cur_ch {
                Some(VnLexiName::ar) => Some(VnLexiName::a),
                Some(VnLexiName::er) => Some(VnLexiName::e),
                _ => Some(VnLexiName::o),
            };
            let change_pos = v_start + rp;
            if !self.options.free_marking && change_pos != m_current {
                return self.process_append(ev);
            }
            self.mark_change(change_pos);
            self.buffer[change_pos].vn_sym = new_ch;

            let looked = match VSEQ_LIST[vs as usize].len {
                3 => lookup_vseq(
                    self.buffer[v_start].vn_sym,
                    self.buffer[v_start + 1].vn_sym,
                    self.buffer[v_start + 2].vn_sym,
                ),
                2 => lookup_vseq(
                    self.buffer[v_start].vn_sym,
                    self.buffer[v_start + 1].vn_sym,
                    None,
                ),
                _ => lookup_vseq(self.buffer[v_start].vn_sym, None, None),
            };
            new_vs = looked.unwrap_or(vs);
            roof_removed = true;
        }

        let p_info = &VSEQ_LIST[new_vs as usize];
        for i in 0..p_info.len {
            self.buffer[v_start + i].vseq = p_info.sub[i];
        }

        let new_tone_pos = v_start + self.get_tone_position(new_vs, v_end == m_current);
        if cur_tone_pos != new_tone_pos && tone != 0 {
            self.mark_change(new_tone_pos);
            self.buffer[new_tone_pos].tone = tone;
            self.mark_change(cur_tone_pos);
            self.buffer[cur_tone_pos].tone = 0;
        }

        if roof_removed {
            self.single_mode = false;
            self.process_append(ev);
            self.reverted = true;
        }
        true
    }

    fn process_hook_with_uo(&mut self, ev: &KeyEvent) -> bool {
        let m_current = self.buffer.len() - 1;
        if !self.options.free_marking && self.buffer[m_current].v_offset != 0 {
            return self.process_append(ev);
        }

        let v_end = m_current - self.buffer[m_current].v_offset as usize;
        let vs = match self.buffer[v_end].vseq {
            Some(vs) => vs,
            None => return self.process_append(ev),
        };
        let v_start = v_end + 1 - VSEQ_LIST[vs as usize].len;
        let v = VSEQ_LIST[vs as usize].v;
        let cur_tone_pos = v_start + self.get_tone_position(vs, v_end == m_current);
        let tone = self.buffer[cur_tone_pos].tone;

        let mut hook_removed = false;
        let new_vs: VowelSeq;

        match ev.action {
            KeyAction::HookU => {
                if v[0] == Some(VnLexiName::u) {
                    new_vs = VSEQ_LIST[vs as usize].with_hook.unwrap_or(vs);
                    self.mark_change(v_start);
                    self.buffer[v_start].vn_sym = Some(VnLexiName::uh);
                } else {
                    new_vs =
                        lookup_vseq(Some(VnLexiName::u), Some(VnLexiName::o), v[2]).unwrap_or(vs);
                    self.mark_change(v_start);
                    self.buffer[v_start].vn_sym = Some(VnLexiName::u);
                    self.buffer[v_start + 1].vn_sym = Some(VnLexiName::o);
                    hook_removed = true;
                }
            }
            KeyAction::HookO => {
                if v[1] == Some(VnLexiName::o) || v[1] == Some(VnLexiName::or) {
                    if v_end == m_current
                        && VSEQ_LIST[vs as usize].len == 2
                        && self.buffer[m_current].form == WordForm::Cv
                        && m_current >= 2
                        && self.buffer[m_current - 2].cseq == Some(ConSeq::CsTh)
                    {
                        new_vs = VSEQ_LIST[vs as usize].with_hook.unwrap_or(vs);
                        self.mark_change(v_start + 1);
                        self.buffer[v_start + 1].vn_sym = Some(VnLexiName::oh);
                    } else {
                        new_vs = lookup_vseq(Some(VnLexiName::uh), Some(VnLexiName::oh), v[2])
                            .unwrap_or(vs);
                        if v[0] == Some(VnLexiName::u) {
                            self.mark_change(v_start);
                            self.buffer[v_start].vn_sym = Some(VnLexiName::uh);
                            self.buffer[v_start + 1].vn_sym = Some(VnLexiName::oh);
                        } else {
                            self.mark_change(v_start + 1);
                            self.buffer[v_start + 1].vn_sym = Some(VnLexiName::oh);
                        }
                    }
                } else {
                    new_vs =
                        lookup_vseq(Some(VnLexiName::u), Some(VnLexiName::o), v[2]).unwrap_or(vs);
                    if v[0] == Some(VnLexiName::uh) {
                        self.mark_change(v_start);
                        self.buffer[v_start].vn_sym = Some(VnLexiName::u);
                        self.buffer[v_start + 1].vn_sym = Some(VnLexiName::o);
                    } else {
                        self.mark_change(v_start + 1);
                        self.buffer[v_start + 1].vn_sym = Some(VnLexiName::o);
                    }
                    hook_removed = true;
                }
            }
            _ => {
                // HookAll, HookUo
                if v[0] == Some(VnLexiName::u) {
                    if v[1] == Some(VnLexiName::o) || v[1] == Some(VnLexiName::or) {
                        if matches!(vs, VowelSeq::VsUo | VowelSeq::VsUor)
                            && v_end == m_current
                            && self.buffer[m_current].form == WordForm::Cv
                            && m_current >= 2
                            && self.buffer[m_current - 2].cseq == Some(ConSeq::CsTh)
                        {
                            new_vs = VowelSeq::VsUoh;
                            self.mark_change(v_start + 1);
                            self.buffer[v_start + 1].vn_sym = Some(VnLexiName::oh);
                        } else {
                            let step1 = VSEQ_LIST[vs as usize].with_hook.unwrap_or(vs);
                            self.mark_change(v_start);
                            self.buffer[v_start].vn_sym = Some(VnLexiName::uh);
                            new_vs = VSEQ_LIST[step1 as usize].with_hook.unwrap_or(step1);
                            self.buffer[v_start + 1].vn_sym = Some(VnLexiName::oh);
                        }
                    } else {
                        new_vs = VSEQ_LIST[vs as usize].with_hook.unwrap_or(vs);
                        self.mark_change(v_start);
                        self.buffer[v_start].vn_sym = Some(VnLexiName::uh);
                    }
                } else if v[1] == Some(VnLexiName::o) {
                    new_vs = VSEQ_LIST[vs as usize].with_hook.unwrap_or(vs);
                    self.mark_change(v_start + 1);
                    self.buffer[v_start + 1].vn_sym = Some(VnLexiName::oh);
                } else {
                    new_vs =
                        lookup_vseq(Some(VnLexiName::u), Some(VnLexiName::o), v[2]).unwrap_or(vs);
                    self.mark_change(v_start);
                    self.buffer[v_start].vn_sym = Some(VnLexiName::u);
                    self.buffer[v_start + 1].vn_sym = Some(VnLexiName::o);
                    hook_removed = true;
                }
            }
        }

        let p = &VSEQ_LIST[new_vs as usize];
        for i in 0..p.len {
            self.buffer[v_start + i].vseq = p.sub[i];
        }

        let new_tone_pos = v_start + self.get_tone_position(new_vs, v_end == m_current);
        if cur_tone_pos != new_tone_pos && tone != 0 {
            self.mark_change(new_tone_pos);
            self.buffer[new_tone_pos].tone = tone;
            self.mark_change(cur_tone_pos);
            self.buffer[cur_tone_pos].tone = 0;
        }

        if hook_removed {
            self.single_mode = false;
            self.process_append(ev);
            self.reverted = true;
        }
        true
    }

    fn process_hook(&mut self, ev: &KeyEvent) -> bool {
        if !self.viet_key || self.buffer.is_empty() {
            return self.process_append(ev);
        }
        let m_current = self.buffer.len() - 1;
        if self.buffer[m_current].v_offset < 0 {
            return self.process_append(ev);
        }

        let v_end = m_current - self.buffer[m_current].v_offset as usize;
        let Some(vs) = self.buffer[v_end].vseq else {
            return self.process_append(ev);
        };
        let v = VSEQ_LIST[vs as usize].v;

        if VSEQ_LIST[vs as usize].len > 1
            && ev.action != KeyAction::Bowl
            && matches!(v[0], Some(VnLexiName::u) | Some(VnLexiName::uh))
            && matches!(
                v[1],
                Some(VnLexiName::o) | Some(VnLexiName::oh) | Some(VnLexiName::or)
            )
        {
            return self.process_hook_with_uo(ev);
        }

        let v_start = v_end + 1 - VSEQ_LIST[vs as usize].len;
        let cur_tone_pos = v_start + self.get_tone_position(vs, v_end == m_current);
        let tone = self.buffer[cur_tone_pos].tone;

        let mut hook_removed = false;
        let new_vs: VowelSeq;

        if let Some(cand_vs) = VSEQ_LIST[vs as usize].with_hook {
            let p_info = &VSEQ_LIST[cand_vs as usize];
            let hp = p_info.hook_pos.unwrap_or(0);
            let target_sym = p_info.v[hp];
            match ev.action {
                KeyAction::HookU if target_sym != Some(VnLexiName::uh) => {
                    return self.process_append(ev)
                }
                KeyAction::HookO if target_sym != Some(VnLexiName::oh) => {
                    return self.process_append(ev)
                }
                KeyAction::Bowl if target_sym != Some(VnLexiName::ab) => {
                    return self.process_append(ev)
                }
                KeyAction::HookUo if target_sym == Some(VnLexiName::ab) => {
                    return self.process_append(ev)
                }
                _ => {}
            }

            let c1 = self.get_c1_at(m_current);
            let c2 = self.get_c2_at(m_current);
            if !is_valid_cvc(c1, Some(cand_vs), c2) {
                return self.process_append(ev);
            }

            let change_pos = v_start + hp;
            if !self.options.free_marking && change_pos != m_current {
                return self.process_append(ev);
            }
            self.mark_change(change_pos);
            self.buffer[change_pos].vn_sym = target_sym;
            new_vs = cand_vs;
        } else {
            let Some(hp) = VSEQ_LIST[vs as usize].hook_pos else {
                return self.process_append(ev);
            };
            let cur_ch = self.buffer[v_start + hp].vn_sym;
            let new_ch = match cur_ch {
                Some(VnLexiName::ab) => Some(VnLexiName::a),
                Some(VnLexiName::uh) => Some(VnLexiName::u),
                _ => Some(VnLexiName::o),
            };
            let change_pos = v_start + hp;
            if !self.options.free_marking && change_pos != m_current {
                return self.process_append(ev);
            }

            match ev.action {
                KeyAction::HookU if cur_ch != Some(VnLexiName::uh) => {
                    return self.process_append(ev)
                }
                KeyAction::HookO if cur_ch != Some(VnLexiName::oh) => {
                    return self.process_append(ev)
                }
                KeyAction::Bowl if cur_ch != Some(VnLexiName::ab) => {
                    return self.process_append(ev)
                }
                KeyAction::HookUo if cur_ch == Some(VnLexiName::ab) => {
                    return self.process_append(ev)
                }
                _ => {}
            }

            self.mark_change(change_pos);
            self.buffer[change_pos].vn_sym = new_ch;

            let looked = match VSEQ_LIST[vs as usize].len {
                3 => lookup_vseq(
                    self.buffer[v_start].vn_sym,
                    self.buffer[v_start + 1].vn_sym,
                    self.buffer[v_start + 2].vn_sym,
                ),
                2 => lookup_vseq(
                    self.buffer[v_start].vn_sym,
                    self.buffer[v_start + 1].vn_sym,
                    None,
                ),
                _ => lookup_vseq(self.buffer[v_start].vn_sym, None, None),
            };
            new_vs = looked.unwrap_or(vs);
            hook_removed = true;
        }

        let p_info = &VSEQ_LIST[new_vs as usize];
        for i in 0..p_info.len {
            self.buffer[v_start + i].vseq = p_info.sub[i];
        }

        let new_tone_pos = v_start + self.get_tone_position(new_vs, v_end == m_current);
        if cur_tone_pos != new_tone_pos && tone != 0 {
            self.mark_change(new_tone_pos);
            self.buffer[new_tone_pos].tone = tone;
            self.mark_change(cur_tone_pos);
            self.buffer[cur_tone_pos].tone = 0;
        }

        if hook_removed {
            self.single_mode = false;
            self.process_append(ev);
            self.reverted = true;
        }
        true
    }

    fn get_tone_position(&self, vs: VowelSeq, terminated: bool) -> usize {
        let info = &VSEQ_LIST[vs as usize];
        if info.len == 1 {
            return 0;
        }
        if let Some(rp) = info.roof_pos {
            return rp;
        }
        if let Some(hp) = info.hook_pos {
            if matches!(vs, VowelSeq::VsUhoh | VowelSeq::VsUhohi | VowelSeq::VsUhohu) {
                return 1;
            }
            return hp;
        }
        if info.len == 3 {
            return 1;
        }
        if self.options.modern_style
            && matches!(vs, VowelSeq::VsOa | VowelSeq::VsOe | VowelSeq::VsUy)
        {
            return 1;
        }
        if terminated {
            0
        } else {
            1
        }
    }

    fn process_tone(&mut self, ev: &KeyEvent) -> bool {
        if self.buffer.is_empty() || !self.viet_key {
            return self.process_append(ev);
        }
        let m_current = self.buffer.len() - 1;

        if self.buffer[m_current].form == WordForm::C
            && matches!(
                self.buffer[m_current].cseq,
                Some(ConSeq::CsGi | ConSeq::CsGin)
            )
        {
            let p = if self.buffer[m_current].cseq == Some(ConSeq::CsGi) {
                m_current
            } else {
                m_current.saturating_sub(1)
            };
            if self.buffer[p].tone == 0 && ev.tone == 0 {
                return self.process_append(ev);
            }
            self.mark_change(p);
            if self.buffer[p].tone == ev.tone {
                self.buffer[p].tone = 0;
                self.single_mode = false;
                self.process_append(ev);
                self.reverted = true;
                return true;
            }
            self.buffer[p].tone = ev.tone;
            return true;
        }

        if self.buffer[m_current].v_offset < 0 {
            return self.process_append(ev);
        }

        let v_end = m_current - self.buffer[m_current].v_offset as usize;
        let Some(vs) = self.buffer[v_end].vseq else {
            return self.process_append(ev);
        };
        let info = &VSEQ_LIST[vs as usize];
        if self.options.spell_check_enabled && !self.options.free_marking && !info.complete {
            return self.process_append(ev);
        }

        if matches!(self.buffer[m_current].form, WordForm::Vc | WordForm::Cvc) {
            if let Some(cs) = self.buffer[m_current].cseq {
                if matches!(cs, ConSeq::CsC | ConSeq::CsCh | ConSeq::CsP | ConSeq::CsT)
                    && matches!(ev.tone, 2..=4)
                {
                    return self.process_append(ev);
                }
            }
        }

        let tone_offset = self.get_tone_position(vs, v_end == m_current);
        let tone_pos = v_end + 1 - info.len + tone_offset;
        if self.buffer[tone_pos].tone == 0 && ev.tone == 0 {
            return self.process_append(ev);
        }

        if self.buffer[tone_pos].tone == ev.tone {
            self.mark_change(tone_pos);
            self.buffer[tone_pos].tone = 0;
            self.single_mode = false;
            self.process_append(ev);
            self.reverted = true;
            return true;
        }

        self.mark_change(tone_pos);
        self.buffer[tone_pos].tone = ev.tone;
        true
    }

    fn process_dd(&mut self, ev: &KeyEvent) -> bool {
        if !self.viet_key || self.buffer.is_empty() {
            return self.process_append(ev);
        }
        let m_current = self.buffer.len() - 1;

        // Safe bounds check over `m_current == 0` (fixes C++ OOB `m_buffer[-1]` read)
        let prev_not_vowel = if m_current == 0 {
            true
        } else {
            self.buffer[m_current - 1]
                .vn_sym
                .is_none_or(|sym| !sym.is_vowel())
        };

        if self.buffer[m_current].form == WordForm::NonVn
            && self.buffer[m_current].vn_sym == Some(VnLexiName::d)
            && prev_not_vowel
        {
            self.single_mode = true;
            self.mark_change(m_current);
            let entry = &mut self.buffer[m_current];
            entry.cseq = Some(ConSeq::CsDd);
            entry.vn_sym = Some(VnLexiName::dd);
            entry.form = WordForm::C;
            entry.c1_offset = 0;
            entry.c2_offset = -1;
            entry.v_offset = -1;
            return true;
        }

        if self.buffer[m_current].c1_offset < 0 {
            return self.process_append(ev);
        }

        let pos = m_current - self.buffer[m_current].c1_offset as usize;
        if !self.options.free_marking && pos != m_current {
            return self.process_append(ev);
        }

        if self.buffer[pos].cseq == Some(ConSeq::CsD) {
            self.mark_change(pos);
            self.buffer[pos].cseq = Some(ConSeq::CsDd);
            self.buffer[pos].vn_sym = Some(VnLexiName::dd);
            return true;
        }

        if self.buffer[pos].cseq == Some(ConSeq::CsDd) {
            self.mark_change(pos);
            self.buffer[pos].cseq = Some(ConSeq::CsD);
            self.buffer[pos].vn_sym = Some(VnLexiName::d);
            self.single_mode = false;
            self.process_append(ev);
            self.reverted = true;
            return true;
        }

        self.process_append(ev)
    }

    fn process_map_char(&mut self, ev: &KeyEvent) -> bool {
        let mut sym = ev.vn_sym;
        if self.caps_lock_on {
            sym = sym.map(VnLexiName::change_case);
        }
        let mut local_ev = *ev;
        local_ev.vn_sym = sym;

        let ret = self.process_append(&local_ev);
        if !self.viet_key {
            return ret;
        }

        if let Some(last) = self.buffer.last() {
            if !matches!(last.form, WordForm::Empty | WordForm::NonVn) {
                return true;
            }
        }
        if self.buffer.is_empty() {
            return false;
        }

        self.buffer.pop();
        let mut undo = false;
        if !self.buffer.is_empty() {
            let cur_idx = self.buffer.len() - 1;
            let entry = self.buffer[cur_idx];
            if !matches!(entry.form, WordForm::Empty | WordForm::NonVn) {
                let mut prev_sym = entry.vn_sym;
                if entry.caps {
                    prev_sym = prev_sym.map(VnLexiName::to_upper);
                }
                if prev_sym == local_ev.vn_sym {
                    if entry.form != WordForm::C {
                        let v_end = cur_idx.saturating_sub(entry.v_offset.max(0) as usize);
                        if let Some(vs) = self.buffer[v_end].vseq {
                            let v_start = v_end + 1 - VSEQ_LIST[vs as usize].len;
                            let cur_tone_pos =
                                v_start + self.get_tone_position(vs, v_end == cur_idx);
                            let tone = self.buffer[cur_tone_pos].tone;
                            self.mark_change(cur_idx);
                            self.buffer.pop();

                            if tone != 0 && !self.buffer.is_empty() {
                                let last_entry = self.buffer[self.buffer.len() - 1];
                                if matches!(last_entry.form, WordForm::V | WordForm::Cv) {
                                    if let Some(new_vs) = last_entry.vseq {
                                        let new_tone_pos =
                                            v_start + self.get_tone_position(new_vs, true);
                                        if new_tone_pos != cur_tone_pos {
                                            self.mark_change(new_tone_pos);
                                            self.buffer[new_tone_pos].tone = tone;
                                            self.mark_change(cur_tone_pos);
                                            self.buffer[cur_tone_pos].tone = 0;
                                        }
                                    }
                                }
                            }
                        } else {
                            self.mark_change(cur_idx);
                            self.buffer.pop();
                        }
                    } else {
                        self.mark_change(cur_idx);
                        self.buffer.pop();
                    }
                    undo = true;
                }
            }
        }

        let normal_ev = KeyEvent {
            action: KeyAction::Normal,
            char_type: self.input.char_type(local_ev.key_code),
            vn_sym: VnLexiName::from_iso_code(local_ev.key_code),
            key_code: local_ev.key_code,
            tone: 0,
        };
        let r = self.process_append(&normal_ev);
        if undo {
            self.single_mode = false;
            self.reverted = true;
            return true;
        }
        r
    }

    fn process_telex_w(&mut self, ev: &KeyEvent) -> bool {
        if !self.viet_key {
            return self.process_append(ev);
        }

        let is_upper_key = char::from_u32(ev.key_code).is_some_and(|c| c.is_ascii_uppercase());
        let make_map_ev = |caps_lock: bool| -> KeyEvent {
            let mut sym = if is_upper_key {
                VnLexiName::Uh
            } else {
                VnLexiName::uh
            };
            if caps_lock {
                sym = sym.change_case();
            }
            KeyEvent {
                action: KeyAction::MapChar(sym),
                char_type: CharType::Vn,
                vn_sym: Some(sym),
                key_code: ev.key_code,
                tone: 0,
            }
        };

        if self.used_as_map_char {
            let map_ev = make_map_ev(self.caps_lock_on);
            let ret = self.process_map_char(&map_ev);
            if !ret {
                self.buffer.pop();
                self.used_as_map_char = false;
                let mut hook_ev = self.input.key_code_to_event(ev.key_code);
                hook_ev.action = KeyAction::HookAll;
                return self.process_hook(&hook_ev);
            }
            return ret;
        }

        let mut hook_ev = *ev;
        hook_ev.action = KeyAction::HookAll;
        self.used_as_map_char = false;
        let ret = self.process_hook(&hook_ev);
        if !ret {
            self.buffer.pop();
            let map_ev = make_map_ev(self.caps_lock_on);
            self.used_as_map_char = true;
            return self.process_map_char(&map_ev);
        }
        ret
    }

    fn process_esc_char(&mut self, ev: &KeyEvent) -> bool {
        if self.viet_key
            && self
                .buffer
                .last()
                .is_some_and(|e| !matches!(e.form, WordForm::Empty | WordForm::NonVn))
        {
            self.to_escape = true;
        }
        self.process_append(ev)
    }

    fn process_append(&mut self, ev: &KeyEvent) -> bool {
        match ev.char_type {
            CharType::Reset => {
                if ev.key_code == 13 && self.options.macro_enabled && self.macro_match(*ev) {
                    return true;
                }
                self.reset();
                false
            }
            CharType::WordBreak => {
                self.single_mode = false;
                self.process_word_end(*ev)
            }
            CharType::NonVn => {
                let vn_sym = ev.vn_sym.map(VnLexiName::to_lower);
                let caps = vn_sym != ev.vn_sym;
                self.buffer.push(WordInfo {
                    form: WordForm::NonVn,
                    c1_offset: -1,
                    v_offset: -1,
                    c2_offset: -1,
                    vseq: None,
                    cseq: None,
                    caps,
                    tone: 0,
                    vn_sym,
                    key_code: ev.key_code,
                });
                false
            }
            CharType::Vn => {
                if let Some(sym) = ev.vn_sym {
                    if sym.is_vowel() {
                        let vowel_root = sym.to_lower().no_tone();
                        if let Some(last) = self.buffer.last() {
                            if last.form == WordForm::C
                                && ((last.cseq == Some(ConSeq::CsQ) && vowel_root == VnLexiName::u)
                                    || (last.cseq == Some(ConSeq::CsG)
                                        && vowel_root == VnLexiName::i))
                            {
                                return self.append_consonant(ev);
                            }
                        }
                        return self.append_vowel(ev);
                    }
                }
                self.append_consonant(ev)
            }
        }
    }

    fn append_vowel(&mut self, ev: &KeyEvent) -> bool {
        let lower_sym = ev.vn_sym.map(VnLexiName::to_lower);
        let can_sym = lower_sym.map(VnLexiName::no_tone);
        let caps = lower_sym != ev.vn_sym;
        let tone = match (lower_sym, can_sym) {
            (Some(low), Some(canon)) => ((low as u8) - (canon as u8)) / 2,
            _ => 0,
        };

        let m_current = self.buffer.len();
        if m_current == 0 || !self.viet_key {
            let vseq = lookup_vseq(can_sym, None, None);
            let entry = WordInfo {
                form: WordForm::V,
                c1_offset: -1,
                c2_offset: -1,
                v_offset: 0,
                vseq,
                cseq: None,
                caps,
                tone,
                vn_sym: can_sym,
                key_code: ev.key_code,
            };
            self.buffer.push(entry);
            let is_ascii_alpha =
                char::from_u32(ev.key_code).is_some_and(|c| c.is_ascii_alphabetic());
            if !self.viet_key || is_ascii_alpha {
                return false;
            }
            self.mark_change(m_current);
            return true;
        }

        let prev = self.buffer[m_current - 1];
        let mut entry = WordInfo {
            vn_sym: can_sym,
            caps,
            tone,
            key_code: ev.key_code,
            ..Default::default()
        };

        match prev.form {
            WordForm::Empty => {
                entry.form = WordForm::V;
                entry.v_offset = 0;
                entry.vseq = lookup_vseq(can_sym, None, None);
            }
            WordForm::NonVn | WordForm::Cvc | WordForm::Vc => {
                entry.form = WordForm::NonVn;
            }
            WordForm::V | WordForm::Cv => {
                let Some(vs) = prev.vseq else {
                    entry.form = WordForm::NonVn;
                    self.buffer.push(entry);
                    return false;
                };
                let vs_len = VSEQ_LIST[vs as usize].len;
                let prev_tone_pos = (m_current - 1) + 1 - vs_len + self.get_tone_position(vs, true);
                let mut cur_tone = self.buffer[prev_tone_pos].tone;

                let mut new_vs = if (lower_sym != can_sym && cur_tone != 0) || vs_len == 3 {
                    None
                } else if vs_len == 2 {
                    lookup_vseq(
                        VSEQ_LIST[vs as usize].v[0],
                        VSEQ_LIST[vs as usize].v[1],
                        can_sym,
                    )
                } else {
                    lookup_vseq(VSEQ_LIST[vs as usize].v[0], can_sym, None)
                };

                if let Some(nvs) = new_vs {
                    if prev.form == WordForm::Cv {
                        let cs = self.buffer[m_current - 1 - prev.c1_offset as usize].cseq;
                        if !is_valid_cv(cs, Some(nvs)) {
                            new_vs = None;
                        }
                    }
                }

                let Some(nvs) = new_vs else {
                    entry.form = WordForm::NonVn;
                    self.buffer.push(entry);
                    return false;
                };

                entry.form = prev.form;
                entry.c1_offset = if prev.form == WordForm::Cv {
                    prev.c1_offset + 1
                } else {
                    -1
                };
                entry.c2_offset = -1;
                entry.v_offset = 0;
                entry.vseq = Some(nvs);
                entry.tone = 0;

                let new_tone = tone;
                self.buffer.push(entry);

                let v_start = (m_current - 1) + 1 - vs_len;
                let new_tone_pos = v_start + self.get_tone_position(nvs, true);

                if cur_tone == 0 {
                    if new_tone != 0 {
                        self.mark_change(new_tone_pos);
                        self.buffer[new_tone_pos].tone = new_tone;
                        return true;
                    }
                } else {
                    if new_tone_pos != prev_tone_pos {
                        self.mark_change(prev_tone_pos);
                        self.buffer[prev_tone_pos].tone = 0;
                        self.mark_change(new_tone_pos);
                        if new_tone != 0 {
                            cur_tone = new_tone;
                        }
                        self.buffer[new_tone_pos].tone = cur_tone;
                        return true;
                    }
                    if new_tone != 0 && new_tone != cur_tone {
                        self.mark_change(prev_tone_pos);
                        self.buffer[prev_tone_pos].tone = new_tone;
                        return true;
                    }
                }

                let is_alpha = char::from_u32(ev.key_code).is_some_and(|c| c.is_ascii_alphabetic());
                if is_alpha {
                    return false;
                }
                self.mark_change(m_current);
                return true;
            }
            WordForm::C => {
                let new_vs = lookup_vseq(can_sym, None, None);
                let cs = prev.cseq;
                if !is_valid_cv(cs, new_vs) {
                    entry.form = WordForm::NonVn;
                } else {
                    entry.form = WordForm::Cv;
                    entry.c1_offset = 1;
                    entry.c2_offset = -1;
                    entry.v_offset = 0;
                    entry.vseq = new_vs;

                    if cs == Some(ConSeq::CsGi) && prev.tone != 0 {
                        if entry.tone == 0 {
                            entry.tone = prev.tone;
                        }
                        self.buffer.push(entry);
                        self.mark_change(m_current - 1);
                        self.buffer[m_current - 1].tone = 0;
                        return true;
                    }
                }
            }
        }

        let is_alpha = char::from_u32(ev.key_code).is_some_and(|c| c.is_ascii_alphabetic());
        self.buffer.push(entry);
        if is_alpha {
            return false;
        }
        self.mark_change(m_current);
        true
    }

    fn append_consonant(&mut self, ev: &KeyEvent) -> bool {
        let lower_sym = ev.vn_sym.map(VnLexiName::to_lower);
        let caps = lower_sym != ev.vn_sym;
        let m_current = self.buffer.len();

        let mut entry = WordInfo {
            vn_sym: lower_sym,
            caps,
            key_code: ev.key_code,
            tone: 0,
            ..Default::default()
        };

        if m_current == 0 || !self.viet_key {
            entry.form = WordForm::C;
            entry.c1_offset = 0;
            entry.cseq = lookup_cseq(lower_sym, None, None);
            self.buffer.push(entry);
            return false;
        }

        let prev = self.buffer[m_current - 1];
        match prev.form {
            WordForm::NonVn => {
                entry.form = WordForm::NonVn;
                self.buffer.push(entry);
                false
            }
            WordForm::Empty => {
                entry.form = WordForm::C;
                entry.c1_offset = 0;
                entry.cseq = lookup_cseq(lower_sym, None, None);
                self.buffer.push(entry);
                false
            }
            WordForm::V | WordForm::Cv => {
                let mut complex_event = false;
                let Some(vs) = prev.vseq else {
                    entry.form = WordForm::NonVn;
                    self.buffer.push(entry);
                    return false;
                };
                let new_vs = if matches!(vs, VowelSeq::VsUoh | VowelSeq::VsUho) {
                    VowelSeq::VsUhoh
                } else {
                    vs
                };
                let c1 = if prev.c1_offset != -1 {
                    self.buffer[m_current - 1 - prev.c1_offset as usize].cseq
                } else {
                    None
                };
                let new_cs = lookup_cseq(lower_sym, None, None);
                let is_valid = is_valid_cvc(c1, Some(new_vs), new_cs);

                if is_valid {
                    if vs == VowelSeq::VsUho {
                        self.mark_change(m_current - 1);
                        self.buffer[m_current - 1].vn_sym = Some(VnLexiName::oh);
                        self.buffer[m_current - 1].vseq = Some(VowelSeq::VsUhoh);
                        complex_event = true;
                    } else if vs == VowelSeq::VsUoh {
                        self.mark_change(m_current - 2);
                        self.buffer[m_current - 2].vn_sym = Some(VnLexiName::uh);
                        self.buffer[m_current - 2].vseq = Some(VowelSeq::VsUh);
                        self.buffer[m_current - 1].vseq = Some(VowelSeq::VsUhoh);
                        complex_event = true;
                    }

                    if prev.form == WordForm::V {
                        entry.form = WordForm::Vc;
                        entry.c1_offset = -1;
                    } else {
                        entry.form = WordForm::Cvc;
                        entry.c1_offset = prev.c1_offset + 1;
                    }
                    entry.c2_offset = 0;
                    entry.v_offset = 1;
                    entry.cseq = new_cs;
                    self.buffer.push(entry);

                    let old_idx = (m_current - 1) + 1 - VSEQ_LIST[vs as usize].len
                        + self.get_tone_position(vs, true);
                    let old_tone = self.buffer[old_idx].tone;
                    if old_tone != 0 {
                        let new_idx = (m_current - 1) + 1 - VSEQ_LIST[new_vs as usize].len
                            + self.get_tone_position(new_vs, false);
                        if new_idx != old_idx {
                            self.mark_change(new_idx);
                            self.buffer[new_idx].tone = old_tone;
                            self.mark_change(old_idx);
                            self.buffer[old_idx].tone = 0;
                            return true;
                        }
                    }
                } else {
                    entry.form = WordForm::NonVn;
                    self.buffer.push(entry);
                }
                complex_event
            }
            WordForm::C | WordForm::Vc | WordForm::Cvc => {
                let cs = prev.cseq;
                let mut new_cs = cs.and_then(|c| {
                    let info = &CSEQ_LIST[c as usize];
                    match info.len {
                        3 => None,
                        2 => lookup_cseq(info.c[0], info.c[1], lower_sym),
                        _ => lookup_cseq(info.c[0], lower_sym, None),
                    }
                });

                if new_cs.is_some() && matches!(prev.form, WordForm::Vc | WordForm::Cvc) {
                    let c1 = if prev.c1_offset != -1 {
                        self.buffer[m_current - 1 - prev.c1_offset as usize].cseq
                    } else {
                        None
                    };
                    let v_idx = (m_current - 1) - prev.v_offset as usize;
                    let vs = self.buffer[v_idx].vseq;
                    if !is_valid_cvc(c1, vs, new_cs) {
                        new_cs = None;
                    }
                }

                if new_cs.is_none() {
                    entry.form = WordForm::NonVn;
                } else {
                    match prev.form {
                        WordForm::C => {
                            entry.form = WordForm::C;
                            entry.c1_offset = 0;
                            entry.c2_offset = -1;
                            entry.v_offset = -1;
                        }
                        WordForm::Vc => {
                            entry.form = WordForm::Vc;
                            entry.c1_offset = -1;
                            entry.c2_offset = 0;
                            entry.v_offset = prev.v_offset + 1;
                        }
                        _ => {
                            entry.form = WordForm::Cvc;
                            entry.c1_offset = prev.c1_offset + 1;
                            entry.c2_offset = 0;
                            entry.v_offset = prev.v_offset + 1;
                        }
                    }
                    entry.cseq = new_cs;
                }
                self.buffer.push(entry);
                false
            }
        }
    }

    fn process_no_spell_check(&mut self, ev: &KeyEvent) -> bool {
        let Some(entry) = self.buffer.last_mut() else {
            return false;
        };
        if let Some(sym) = entry.vn_sym {
            if sym.is_vowel() {
                entry.form = WordForm::V;
                entry.v_offset = 0;
                entry.vseq = lookup_vseq(Some(sym), None, None);
                entry.c1_offset = -1;
                entry.c2_offset = -1;
            } else {
                entry.form = WordForm::C;
                entry.c1_offset = 0;
                entry.c2_offset = -1;
                entry.v_offset = -1;
                entry.cseq = lookup_cseq(Some(sym), None, None);
            }
        }
        let key_code = entry.key_code;
        if ev.action == KeyAction::Normal
            && char::from_u32(key_code).is_some_and(|c| c.is_ascii_alphabetic())
        {
            return false;
        }
        let idx = self.buffer.len() - 1;
        self.mark_change(idx);
        true
    }

    fn process_word_end(&mut self, ev: KeyEvent) -> bool {
        if self.options.macro_enabled && self.macro_match(ev) {
            return true;
        }

        if !self.options.spell_check_enabled
            || self.single_mode
            || self.buffer.is_empty()
            || self.key_restoring
        {
            let vn_sym = ev.vn_sym.map(VnLexiName::to_lower);
            self.buffer.push(WordInfo {
                form: WordForm::Empty,
                c1_offset: -1,
                c2_offset: -1,
                v_offset: -1,
                vseq: None,
                cseq: None,
                caps: vn_sym != ev.vn_sym,
                tone: 0,
                vn_sym,
                key_code: ev.key_code,
            });
            return false;
        }

        if self.options.auto_restore_english && self.last_word_is_non_vn() {
            self.out_kind = OutputKind::KeyOutput;
            if let Some((restored_backs, mut restored_text)) = self.restore_key_strokes_internal() {
                self.key_restored = true;
                self.output_written = true;
                self.backs = restored_backs;
                if let Some(ch) = char::from_u32(ev.key_code) {
                    restored_text.push(ch);
                }
                self.written_text = restored_text;
            }
        }

        let vn_sym = ev.vn_sym.map(VnLexiName::to_lower);
        self.buffer.push(WordInfo {
            form: WordForm::Empty,
            c1_offset: -1,
            c2_offset: -1,
            v_offset: -1,
            vseq: None,
            cseq: None,
            caps: vn_sym != ev.vn_sym,
            tone: 0,
            vn_sym,
            key_code: ev.key_code,
        });

        self.key_restored
    }

    fn restore_key_strokes_internal(&mut self) -> Option<(usize, String)> {
        if !self.last_word_has_vn_mark() {
            return None;
        }
        let key_start = self
            .key_strokes
            .iter()
            .rposition(|k| k.ev.char_type == CharType::WordBreak)
            .map_or(0, |idx| idx + 1);

        let converted = self.key_strokes[key_start..].iter().any(|k| k.converted);
        if !converted {
            return None;
        }

        let word_start = self
            .buffer
            .iter()
            .rposition(|e| e.form == WordForm::Empty)
            .map_or(0, |idx| idx + 1);

        let backs = self.seq_steps(word_start, self.buffer.len());
        self.buffer.truncate(word_start);
        self.change_pos = word_start;
        self.backs = backs;

        let mut restored_text = String::new();
        self.key_restoring = true;
        for idx in key_start..self.key_strokes.len() {
            let code = self.key_strokes[idx].ev.key_code;
            if let Some(ch) = char::from_u32(code) {
                restored_text.push(ch);
            }
            self.key_strokes[idx].converted = false;
            let sym_ev = self.input.key_code_to_symbol(code);
            self.process_append(&sym_ev);
        }
        self.key_restoring = false;
        self.out_kind = OutputKind::KeyOutput;

        Some((backs, restored_text))
    }

    fn last_word_is_non_vn(&self) -> bool {
        let Some(last) = self.buffer.last() else {
            return false;
        };
        match last.form {
            WordForm::NonVn => true,
            WordForm::Empty | WordForm::C => false,
            WordForm::V | WordForm::Cv => {
                last.vseq.is_some_and(|vs| !VSEQ_LIST[vs as usize].complete)
            }
            WordForm::Vc | WordForm::Cvc => {
                let m_current = self.buffer.len() - 1;
                let v_idx = m_current.saturating_sub(last.v_offset.max(0) as usize);
                let Some(vs) = self.buffer[v_idx].vseq else {
                    return true;
                };
                if !VSEQ_LIST[vs as usize].complete {
                    return true;
                }
                let cs = last.cseq;
                let c1 = if last.c1_offset != -1 {
                    self.buffer[m_current - last.c1_offset as usize].cseq
                } else {
                    None
                };
                if !is_valid_cvc(c1, Some(vs), cs) {
                    return true;
                }
                let tone_pos =
                    (v_idx + 1 - VSEQ_LIST[vs as usize].len) + self.get_tone_position(vs, false);
                let tone = self.buffer[tone_pos].tone;
                matches!(
                    cs,
                    Some(ConSeq::CsC | ConSeq::CsCh | ConSeq::CsP | ConSeq::CsT)
                ) && matches!(tone, 2..=4)
            }
        }
    }

    fn last_word_has_vn_mark(&self) -> bool {
        for entry in self.buffer.iter().rev() {
            if entry.form == WordForm::Empty {
                break;
            }
            if let Some(sym) = entry.vn_sym {
                if sym.is_vowel() && entry.tone != 0 {
                    return true;
                }
                if sym != sym.root_char() {
                    return true;
                }
            }
        }
        false
    }

    fn macro_match(&mut self, ev: KeyEvent) -> bool {
        if self.macros.is_empty() || self.buffer.is_empty() {
            return false;
        }
        if self.shift_pressed && matches!(ev.key_code, 32 | 13) {
            return false;
        }

        let m_current = self.buffer.len() - 1;
        let mut i: isize = m_current as isize;
        let mut matched: Option<(usize, String)> = None;

        while i >= 0 && (m_current as isize - i + 1) < 64 {
            while i >= 0
                && self.buffer[i as usize].form != WordForm::Empty
                && (m_current as isize - i + 1) < 64
            {
                i -= 1;
            }
            if i >= 0 && self.buffer[i as usize].form != WordForm::Empty {
                return false;
            }

            let word_start = (i + 1) as usize;
            let key_no_delim = self.format_buffer_range(word_start, m_current + 1);
            if let Some(exp) = self.macros.lookup(&key_no_delim) {
                matched = Some((word_start, exp));
                break;
            }
            if i >= 0 {
                let key_with_delim = self.format_buffer_range(i as usize, m_current + 1);
                if let Some(exp) = self.macros.lookup(&key_with_delim) {
                    matched = Some((i as usize, exp));
                    break;
                }
            }
            i -= 1;
        }

        let Some((change_idx, mut expansion)) = matched else {
            return false;
        };

        self.mark_change(change_idx);
        let backs = self.backs;
        if let Some(sym) = ev.vn_sym {
            match self.options.output_encoding {
                OutputEncoding::UnicodeNfc => expansion.push(sym.to_unicode_nfc()),
                OutputEncoding::UnicodeNfd => expansion.push_str(sym.to_unicode_nfd()),
            }
        } else if let Some(ch) = char::from_u32(ev.key_code) {
            expansion.push(ch);
        }

        self.reset();
        self.output_written = true;
        self.written_text = expansion;
        self.backs = backs;
        true
    }

    fn mark_change(&mut self, pos: usize) {
        if pos < self.change_pos {
            self.backs += self.seq_steps(pos, self.change_pos);
            self.change_pos = pos;
        }
    }

    fn seq_steps(&self, start: usize, end_exclusive: usize) -> usize {
        if end_exclusive <= start {
            return 0;
        }
        match self.options.output_encoding {
            OutputEncoding::UnicodeNfc => end_exclusive - start,
            OutputEncoding::UnicodeNfd => self
                .format_buffer_range(start, end_exclusive)
                .encode_utf16()
                .count(),
        }
    }

    fn format_buffer_range(&self, start: usize, end_exclusive: usize) -> String {
        let mut out = String::new();
        for entry in &self.buffer[start..end_exclusive] {
            if let Some(sym) = entry.vn_sym {
                let final_sym = sym.with_case_and_tone(entry.caps, entry.tone);
                match self.options.output_encoding {
                    OutputEncoding::UnicodeNfc => out.push(final_sym.to_unicode_nfc()),
                    OutputEncoding::UnicodeNfd => out.push_str(final_sym.to_unicode_nfd()),
                }
            } else if let Some(ch) = char::from_u32(entry.key_code) {
                out.push(ch);
            }
        }
        out
    }

    fn synch_key_stroke_buffer(&mut self) {
        self.key_strokes.pop();
        if self
            .buffer
            .last()
            .is_some_and(|e| e.form == WordForm::Empty)
        {
            while self
                .key_strokes
                .last()
                .is_some_and(|k| k.ev.char_type != CharType::WordBreak)
            {
                self.key_strokes.pop();
            }
        }
    }

    fn prepare_buffer(&mut self) {
        if !self.buffer.is_empty() && self.buffer.len() + 10 >= MAX_ENGINE_BUF {
            let half = (self.buffer.len() - 1) / 2;
            let mut rid = half;
            while rid < self.buffer.len() - 1 && self.buffer[rid].form != WordForm::Empty {
                rid += 1;
            }
            if rid >= self.buffer.len() - 1 {
                self.buffer.clear();
            } else {
                self.buffer.drain(..=rid);
            }
        }
        if !self.key_strokes.is_empty() && self.key_strokes.len() + 1 >= MAX_ENGINE_BUF {
            let rid = (self.key_strokes.len() - 1) / 2;
            self.key_strokes.drain(..rid);
        }
    }

    #[inline]
    fn get_c1_at(&self, pos: usize) -> Option<ConSeq> {
        let off = self.buffer[pos].c1_offset;
        if off >= 0 {
            self.buffer
                .get(pos.checked_sub(off as usize)?)
                .and_then(|e| e.cseq)
        } else {
            None
        }
    }

    #[inline]
    fn get_c2_at(&self, pos: usize) -> Option<ConSeq> {
        let off = self.buffer[pos].c2_offset;
        if off >= 0 {
            self.buffer
                .get(pos.checked_sub(off as usize)?)
                .and_then(|e| e.cseq)
        } else {
            None
        }
    }
}
