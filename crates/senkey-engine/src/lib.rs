// SenKey - Modern Vietnamese Input Method
// Derived in part from X-UniKey 1.0.4 (Copyright (C) 2000-2005 Pham Kim Long).
// SPDX-License-Identifier: GPL-3.0-or-later

#![forbid(unsafe_code)]

//! Safe Rust Vietnamese keyboard processing engine derived from X-UniKey 1.0.4.

pub mod engine;
pub mod keymap;
pub mod lexi;
pub mod macro_table;
pub mod tables;

pub use engine::{EngineOptions, EngineOutput, OutputEncoding, OutputKind, SenKeyEngine};
pub use keymap::{CharType, CustomKeyMap, InputMethod, InputProcessor, KeyAction, KeyEvent};
pub use lexi::VnLexiName;
pub use macro_table::{MacroEntry, MacroTable};

/// Convenience helper for applying engine backspaces and outputs to a UTF-16 buffer,
/// matching the delta-replacement semantics of Windows applications & legacy harnesses.
pub fn simulate_typing(engine: &mut SenKeyEngine, sequence: &str) -> String {
    let mut utf16: Vec<u16> = Vec::new();
    for ch in sequence.chars() {
        if ch == '\x08' {
            let out = engine.process_backspace();
            if out.changed {
                let new_len = utf16.len().saturating_sub(out.backspaces);
                utf16.truncate(new_len);
                utf16.extend(out.text.encode_utf16());
            } else {
                let step = out.backspaces.max(1);
                let new_len = utf16.len().saturating_sub(step);
                utf16.truncate(new_len);
            }
        } else {
            let out = engine.process_key(ch as u32);
            if out.changed {
                let new_len = utf16.len().saturating_sub(out.backspaces);
                utf16.truncate(new_len);
                utf16.extend(out.text.encode_utf16());
            } else {
                let mut buf = [0u16; 2];
                utf16.extend_from_slice(ch.encode_utf16(&mut buf));
            }
        }
    }
    String::from_utf16_lossy(&utf16)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn telex_basic_vietnamese_words() {
        let mut eng = SenKeyEngine::new();
        assert_eq!(simulate_typing(&mut eng, "Tieesng Vieejt "), "Tiếng Việt ");
        eng.reset();
        assert_eq!(simulate_typing(&mut eng, "dduwowcj "), "được ");
        eng.reset();
        assert_eq!(simulate_typing(&mut eng, "Gioowis "), "Giới ");
        eng.reset();
        assert_eq!(simulate_typing(&mut eng, "Giangf "), "Giàng ");
        eng.reset();
        assert_eq!(simulate_typing(&mut eng, "quas "), "quá ");
    }

    #[test]
    fn vni_and_simple_telex_and_viqr() {
        let mut eng = SenKeyEngine::new();
        eng.set_input_method(InputMethod::Vni);
        assert_eq!(simulate_typing(&mut eng, "Tie6ng1 Vie6t5 "), "Tiếng Việt ");

        eng.set_input_method(InputMethod::SimpleTelex);
        assert_eq!(simulate_typing(&mut eng, "dduwowcj [ "), "được [ ");

        eng.set_input_method(InputMethod::Viqr);
        assert_eq!(simulate_typing(&mut eng, "Tie^'ng Vie^.t "), "Tiếng Việt ");
    }

    #[test]
    fn modern_vs_classic_tone_style() {
        let mut eng = SenKeyEngine::new();
        eng.options.modern_style = false;
        assert_eq!(simulate_typing(&mut eng, "hoaf thuyr "), "hòa thủy ");

        eng.reset();
        eng.options.modern_style = true;
        assert_eq!(simulate_typing(&mut eng, "hoaf thuyr "), "hoà thuỷ ");
    }

    #[test]
    fn auto_restore_english_words() {
        let mut eng = SenKeyEngine::new();
        eng.options.auto_restore_english = true;
        assert_eq!(
            simulate_typing(&mut eng, "window program software "),
            "window program software "
        );
    }

    #[test]
    fn nfd_and_nfc_output_modes() {
        let mut eng = SenKeyEngine::new();
        eng.options.output_encoding = OutputEncoding::UnicodeNfd;
        let out = simulate_typing(&mut eng, "as ");
        assert_eq!(out, "a\u{0301} ");

        eng.reset();
        eng.options.output_encoding = OutputEncoding::UnicodeNfc;
        let out_nfc = simulate_typing(&mut eng, "as ");
        assert_eq!(out_nfc, "á ");
    }

    #[test]
    fn composition_mode_updates_cleanly_with_backspace() {
        let mut eng = SenKeyEngine::new();
        let seq = ['t', 'i', 'e', 'e', 'n', 'g', 's'];
        let expected_comps = ["t", "ti", "tie", "tiê", "tiên", "tiêng", "tiếng"];
        for (ch, exp) in seq.into_iter().zip(expected_comps) {
            let out = eng.process_key(ch as u32);
            assert_eq!(out.composition, exp);
            assert!(!out.committed);
        }
        let bs = eng.process_backspace();
        assert_eq!(bs.composition, "tiến");
        let space = eng.process_key(' ' as u32);
        assert!(space.committed);
        assert_eq!(space.composition, "");
    }

    #[test]
    fn macro_expansion_and_smart_case() {
        let mut eng = SenKeyEngine::new();
        eng.options.macro_enabled = true;
        eng.macros.smart_case = true;
        eng.macros.insert("vn", "việt nam");
        assert_eq!(simulate_typing(&mut eng, "vn "), "việt nam ");
        eng.reset();
        assert_eq!(simulate_typing(&mut eng, "Vn "), "Việt nam ");
        eng.reset();
        assert_eq!(simulate_typing(&mut eng, "VN "), "VIỆT NAM ");
    }

    #[test]
    fn custom_keymap_supports_semicolon_heavy_tone() {
        let map = CustomKeyMap::parse("; = Tone5\nd = D-Mark\n").expect("valid map");
        let mut eng = SenKeyEngine::new();
        eng.set_custom_keymap(&map);
        assert_eq!(simulate_typing(&mut eng, "ddi; "), "đị ");
    }
}
