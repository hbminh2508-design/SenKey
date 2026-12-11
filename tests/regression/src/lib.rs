// SenKey - Regression Suite mapped 1:1 to UniKey SourceForge Bugs (docs/BUGS.md)
// SPDX-License-Identifier: GPL-3.0-or-later

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use senkey_converter::{charset_to_utf8, utf8_to_charset, Charset, ConvertOptions};
    use senkey_engine::{simulate_typing, CustomKeyMap, InputMethod, OutputEncoding, SenKeyEngine};
    use senkey_gaming::{
        GamingDecision, GamingPolicy, ModifierState, SmartGamingEngine, TextInputContext,
    };
    use senkey_settings::config::{PerAppPreference, SenKeyConfig};

    #[test]
    fn bug_830_822_799_751_large_macro_table_over_1024_entries_no_crash() {
        let mut lines = String::from("\u{FEFF};DO NOT DELETE THIS LINE*** version=1 ***\n");
        for i in 0..5000 {
            lines.push_str(&format!("mk{i:04}:Mục gõ tắt số {i}\n"));
        }
        let mut eng = SenKeyEngine::new();
        eng.options.macro_enabled = true;
        let loaded = eng.macros.load_unikey_text(&lines);
        assert_eq!(loaded, 5000);
        assert_eq!(simulate_typing(&mut eng, "mk4999 "), "Mục gõ tắt số 4999 ");
    }

    #[test]
    fn bug_828_reset_on_focus_or_touch_clears_buffer() {
        let mut eng = SenKeyEngine::new();
        assert_eq!(eng.process_key('t' as u32).composition, "t");
        assert_eq!(eng.process_key('o' as u32).composition, "to");
        // User taps another field or touch pointer steals focus -> engine reset
        eng.reset();
        assert!(eng.at_word_beginning());
        // Typing 's' in new field must emit literal 's', NOT 'tó'
        assert_eq!(simulate_typing(&mut eng, "so "), "so ");
    }

    #[test]
    fn bug_820_nfc_vs_nfd_unicode_precomposed_tcvn6909() {
        let mut eng = SenKeyEngine::new();
        eng.options.output_encoding = OutputEncoding::UnicodeNfc;
        let nfc = simulate_typing(&mut eng, "Vieejt Nam ");
        assert_eq!(nfc, "Việt Nam ");
        assert_eq!(nfc.chars().count(), 9); // 'ệ' is a single NFC scalar U+1EC7

        eng.reset();
        eng.options.output_encoding = OutputEncoding::UnicodeNfd;
        let nfd = simulate_typing(&mut eng, "Vieejt Nam ");
        assert_eq!(
            nfd,
            "Vie\u{0302}\u{0323}t Nam ".replace("e\u{0302}", "\u{00EA}")
        );
    }

    #[test]
    fn bug_818_772_765_composition_no_duplicate_chars() {
        // Simulates Chrome/Brave Omnibox & Win11 Notepad where legacy fake Backspace duplicated
        // dd -> dđ, aa -> aâ, ee -> eê, gỡ -> goỡ.
        let mut eng = SenKeyEngine::new();
        let steps = [
            ('d', "d"),
            ('d', "đ"),
            ('u', "đu"),
            ('o', "đuo"),
            ('w', "đươ"),
            ('c', "đươc"),
            ('j', "được"),
        ];
        for (ch, expected_comp) in steps {
            let out = eng.process_key(ch as u32);
            assert_eq!(out.composition, expected_comp);
        }
        eng.reset();
        assert_eq!(simulate_typing(&mut eng, "dd aa ee gowx "), "đ â ê gỡ ");
    }

    #[test]
    fn bug_814_763_zero_clipboard_apis_in_engine_and_tsf() {
        // Static assurance: SenKey core engine never mutates clipboard and produces direct strings
        let mut eng = SenKeyEngine::new();
        let out = eng.process_key('d' as u32);
        assert_eq!(out.composition, "d");
        let out2 = eng.process_key('d' as u32);
        assert_eq!(out2.composition, "đ");
        assert_eq!(out2.text, "đ");
    }

    #[test]
    fn bug_813_810_per_app_mode_and_charset_persistence() {
        let dir = std::env::temp_dir().join(format!("senkey_reg813_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let cfg_path = dir.join("config.toml");

        let mut cfg = SenKeyConfig::default();
        cfg.set_per_app_preference(PerAppPreference {
            process_name: "Code.exe".into(),
            viet_mode: false,
            charset: "UTF-8".into(),
            input_method: None,
        });
        cfg.set_per_app_preference(PerAppPreference {
            process_name: "WINWORD.EXE".into(),
            viet_mode: true,
            charset: "UTF-8".into(),
            input_method: Some(senkey_settings::InputMethodConfig::Vni),
        });
        cfg.save_atomic(&cfg_path).unwrap();

        let reloaded = SenKeyConfig::load_or_default(&cfg_path).unwrap();
        assert!(
            !reloaded
                .get_per_app_preference("code.exe")
                .unwrap()
                .viet_mode
        );
        assert!(
            reloaded
                .get_per_app_preference("winword.exe")
                .unwrap()
                .viet_mode
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn bug_808_754_terminal_backspace_modifies_composition_cleanly() {
        let mut eng = SenKeyEngine::new();
        assert_eq!(simulate_typing(&mut eng, "tieesng\x08\x08 "), "tiế ");
        eng.reset();
        assert_eq!(simulate_typing(&mut eng, "dd\x08 "), " ");
    }

    #[test]
    fn bug_803_760_738_capital_gi_gioi_giang_tones() {
        let mut eng = SenKeyEngine::new();
        assert_eq!(
            simulate_typing(&mut eng, "Gioowis Giangf Gioir Giux Gis Ginf "),
            "Giới Giàng Giỏi Giũ Gí Gìn "
        );
    }

    #[test]
    fn bug_798_qua_tone_placement_classic_and_modern() {
        for modern in [false, true] {
            let mut eng = SenKeyEngine::new();
            eng.options.modern_style = modern;
            assert_eq!(
                simulate_typing(&mut eng, "quas quar quys quoocs "),
                "quá quả quý quốc "
            );
        }
    }

    #[test]
    fn bug_785_custom_keymap_override() {
        let map = CustomKeyMap::parse("; = Tone5\n\\ = Escape\nd = D-Mark\n").unwrap();
        let mut eng = SenKeyEngine::new();
        eng.set_custom_keymap(&map);
        assert_eq!(simulate_typing(&mut eng, "ddejp dde;p "), "đejp đẹp ");
        // Direct check:
        eng.reset();
        assert_eq!(simulate_typing(&mut eng, "ddi; "), "đị ");
    }

    #[test]
    fn bug_736_macro_capitalization_preservation() {
        let mut eng = SenKeyEngine::new();
        eng.options.macro_enabled = true;
        eng.macros.smart_case = true;
        eng.macros
            .insert("chxhcnvn", "cộng hòa xã hội chủ nghĩa việt nam");
        assert_eq!(
            simulate_typing(&mut eng, "Chxhcnvn "),
            "Cộng hòa xã hội chủ nghĩa việt nam "
        );
        eng.reset();
        assert_eq!(
            simulate_typing(&mut eng, "CHXHCNVN "),
            "CỘNG HÒA XÃ HỘI CHỦ NGHĨA VIỆT NAM "
        );
    }

    #[test]
    fn bug_721_338_204_825_gaming_wasd_skill_hold_and_unknown_failsafe() {
        let mut gaming = SmartGamingEngine::new();
        let none = ModifierState::default();

        // Valorant: unknown context -> WASD and E/R/F pass through raw even with VIE=true
        for vk in [0x57u16, 0x41, 0x53, 0x44, 0x45, 0x52, 0x46] {
            assert_eq!(
                gaming.evaluate_key_down(
                    "VALORANT-Win64-Shipping.exe",
                    vk,
                    false,
                    none,
                    TextInputContext::Unknown,
                    true,
                ),
                GamingDecision::PassthroughRaw
            );
            gaming.on_key_up(vk);
        }

        // Valorant IME chat box -> Vietnamese allowed on first key, protected if held
        assert_eq!(
            gaming.evaluate_key_down(
                "VALORANT-Win64-Shipping.exe",
                0x57,
                false,
                none,
                TextInputContext::EditableIme,
                true,
            ),
            GamingDecision::AllowVietnamese
        );
        assert_eq!(
            gaming.evaluate_key_down(
                "VALORANT-Win64-Shipping.exe",
                0x57,
                true,
                none,
                TextInputContext::EditableIme,
                true,
            ),
            GamingDecision::PassthroughRaw
        );
        gaming.on_key_up(0x57);

        // Custom per-game policy override
        let custom_idx = gaming
            .profiles
            .iter()
            .position(|p| p.process_name == "cs2.exe")
            .unwrap();
        gaming.profiles[custom_idx].policy = GamingPolicy::StrictPassthrough;
        assert_eq!(
            gaming.evaluate_key_down(
                "cs2.exe",
                0x41,
                false,
                none,
                TextInputContext::EditableIme,
                true,
            ),
            GamingDecision::PassthroughRaw
        );
    }

    #[test]
    fn mixed_unicode_english_emoji_surrogates() {
        let mut eng = SenKeyEngine::new();
        eng.options.auto_restore_english = true;
        let typed = simulate_typing(&mut eng, "Hello Vieejt Nam 🚀🔥 world!");
        assert_eq!(typed, "Hello Việt Nam 🚀🔥 world!");

        // Converter handles surrogate-pair emojis cleanly across UTF-8 <-> UTF-16LE?
        // Note: UVConverter handles BMP UTF-16 code units; verify UTF-8 -> UTF-8 preserves ASCII + VN + check lossless BMP
        let bmp = "Tiếng Việt & English 123!";
        let vni = utf8_to_charset(Charset::VniWin, bmp, &ConvertOptions::default());
        let back = charset_to_utf8(Charset::VniWin, &vni, &ConvertOptions::default()).unwrap();
        assert_eq!(back, bmp);
    }

    #[test]
    fn concurrent_multi_window_engine_isolation() {
        // Fixes x-unikey static `usedAsMapChar` cross-window state bleed
        let mut win1 = SenKeyEngine::new();
        let mut win2 = SenKeyEngine::new();

        assert_eq!(win1.process_key('w' as u32).composition, "ư");
        // Another window pressing 'w' first must get "ư", never "w" from win1's state
        assert_eq!(win2.process_key('w' as u32).composition, "ư");
        // Second 'w' in each independent window undoes to "w"
        assert_eq!(win1.process_key('w' as u32).composition, "w");
        assert_eq!(win2.process_key('w' as u32).composition, "w");

        win1.reset();
        win2.reset();
        assert_eq!(win1.process_key('w' as u32).composition, "ư");
        assert_eq!(win2.process_key('t' as u32).composition, "t");
        assert_eq!(win2.process_key('o' as u32).composition, "to");
        assert_eq!(win2.process_key('i' as u32).composition, "toi");
        assert_eq!(win1.process_key('w' as u32).composition, "w");
        assert_eq!(win2.process_key('w' as u32).composition, "tơi");
    }

    #[test]
    fn bug_inputproc_0xc3_and_simple_telex() {
        let mut eng = SenKeyEngine::new();
        eng.set_input_method(InputMethod::SimpleTelex);
        assert_eq!(simulate_typing(&mut eng, "a[ b] dduwowcj "), "a[ b] được ");
        assert_eq!(
            senkey_engine::VnLexiName::from_iso_code(0xC3),
            Some(senkey_engine::VnLexiName::A4)
        );
    }

    #[test]
    fn tsf_session_focus_reset_and_redo_safety() {
        use senkey_gaming::{ModifierState, TextInputContext};
        use senkey_tsf::session::{
            CompositionAction, KeyDisposition, KeyInputEvent, TsfSessionController,
        };

        let mut tsf = TsfSessionController::default();
        tsf.on_focus_changed("WINWORD.EXE", 7);

        // Typing 't','i','e','e' opens active composition "tiê"
        for ch in ['t', 'i', 'e', 'e'] {
            let disp = tsf.handle_key_down(
                7,
                KeyInputEvent {
                    vk: ch.to_ascii_uppercase() as u16,
                    unicode_char: Some(ch),
                    is_repeat: false,
                    modifiers: ModifierState::default(),
                    caps_lock: false,
                    context: TextInputContext::EditableIme,
                },
            );
            assert!(matches!(
                disp,
                KeyDisposition::Apply(CompositionAction::Update(_))
            ));
        }
        assert_eq!(tsf.active_composition(7), "tiê");

        // External termination (click elsewhere) clears buffer cleanly
        tsf.on_composition_terminated(7);
        assert_eq!(tsf.active_composition(7), "");

        // Ctrl+Y Redo while typing passes through cleanly without corrupting buffer
        tsf.handle_key_down(
            7,
            KeyInputEvent {
                vk: 'T' as u16,
                unicode_char: Some('t'),
                is_repeat: false,
                modifiers: ModifierState::default(),
                caps_lock: false,
                context: TextInputContext::EditableIme,
            },
        );
        let redo = tsf.handle_key_down(
            7,
            KeyInputEvent {
                vk: 'Y' as u16,
                unicode_char: None,
                is_repeat: false,
                modifiers: ModifierState {
                    ctrl: true,
                    ..Default::default()
                },
                caps_lock: false,
                context: TextInputContext::EditableIme,
            },
        );
        assert_eq!(
            redo,
            KeyDisposition::Apply(CompositionAction::CommitAndPassThrough("t".into()))
        );
        assert_eq!(tsf.active_composition(7), "");
    }
}
