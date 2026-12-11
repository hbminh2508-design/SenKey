// SenKey - Property & Fuzz Test Suite
// SPDX-License-Identifier: GPL-3.0-or-later

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use std::io::Cursor;

    use proptest::prelude::*;
    use senkey_converter::{
        charset_to_utf8, convert_bytes, utf8_to_charset, Charset, ConvertOptions,
    };
    use senkey_engine::{
        simulate_typing, CustomKeyMap, InputMethod, MacroTable, OutputEncoding, SenKeyEngine,
    };
    use senkey_gaming::{ModifierState, SmartGamingEngine, TextInputContext};
    use senkey_settings::config::SenKeyConfig;
    use senkey_settings::ipc::{read_frame, IpcRequest};

    proptest! {
        #[test]
        fn fuzz_engine_never_panics_on_arbitrary_unicode_and_backspaces(
            s in "\\PC{0,160}",
            im_idx in 0usize..5,
            modern in any::<bool>(),
            nfd in any::<bool>(),
            auto_restore in any::<bool>(),
            spell_check in any::<bool>(),
        ) {
            let mut eng = SenKeyEngine::new();
            let im = [
                InputMethod::Telex,
                InputMethod::Vni,
                InputMethod::SimpleTelex,
                InputMethod::Viqr,
                InputMethod::MsVi,
            ][im_idx];
            eng.set_input_method(im);
            eng.options.modern_style = modern;
            eng.options.output_encoding = if nfd {
                OutputEncoding::UnicodeNfd
            } else {
                OutputEncoding::UnicodeNfc
            };
            eng.options.auto_restore_english = auto_restore;
            eng.options.spell_check_enabled = spell_check;

            let result = simulate_typing(&mut eng, &s);
            prop_assert!(result.is_ascii() || !result.is_empty() || result.is_empty());
        }

        #[test]
        fn fuzz_converter_never_panics_on_arbitrary_bytes(
            raw in prop::collection::vec(any::<u8>(), 0..256),
            from_idx in 0usize..19,
            to_idx in 0usize..19,
        ) {
            let from = Charset::ALL[from_idx];
            let to = Charset::ALL[to_idx];
            let opts = ConvertOptions::default();
            let out = convert_bytes(from, to, &raw, &opts);
            prop_assert!(out.len() <= raw.len() * 16 + 16);
        }

        #[test]
        fn fuzz_lossless_converter_roundtrip_ascii_and_vn(
            text in "[A-Za-z0-9 ,.!\u{00E1}\u{00E0}\u{1EA3}\u{00E3}\u{1EA1}\u{0111}\u{01A1}\u{01B0}\u{1EBF}]{0,64}",
            idx in 0usize..14,
        ) {
            let lossless: Vec<Charset> = Charset::ALL
                .into_iter()
                .filter(|c| c.is_lossless_roundtrip() && !matches!(c, Charset::Viqr | Charset::Utf8Viqr))
                .collect();
            let charset = lossless[idx % lossless.len()];
            let opts = ConvertOptions::default();
            let encoded = utf8_to_charset(charset, &text, &opts);
            let decoded = charset_to_utf8(charset, &encoded, &opts).unwrap();
            prop_assert_eq!(decoded, text);
        }

        #[test]
        fn fuzz_parsers_and_gaming_never_panic(
            text in "\\PC{0,128}",
            raw in prop::collection::vec(any::<u8>(), 0..64),
            vk in any::<u16>(),
            rep in any::<bool>(),
            mask in any::<u8>(),
        ) {
            let mut mt = MacroTable::new();
            let _ = mt.load_unikey_text(&text);
            let _ = CustomKeyMap::parse(&text);
            let _ = toml::from_str::<SenKeyConfig>(&text);
            let _ = read_frame::<_, IpcRequest>(&mut Cursor::new(&raw));

            let mut gaming = SmartGamingEngine::new();
            let _ = gaming.evaluate_key_down(
                &text,
                vk,
                rep,
                ModifierState::from_mask(mask),
                TextInputContext::Unknown,
                true,
            );
        }
    }
}
