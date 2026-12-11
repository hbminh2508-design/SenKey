// SenKey - Differential Test Suite (Rust vs unmodified C++ X-UniKey & UVConverter)
// SPDX-License-Identifier: GPL-3.0-or-later

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use senkey_converter::{convert_bytes, Charset, ConvertOptions};
    use senkey_cpp_ref::{
        cpp_uvconv_convert, CppInputMethod, CppUkEngine, CppVnConvOptions, CHARSET_UNIDECOMPOSED,
        CHARSET_XUTF8,
    };
    use senkey_engine::{simulate_typing, InputMethod, OutputEncoding, OutputKind, SenKeyEngine};

    fn assert_engine_step_parity(rust: &mut SenKeyEngine, cpp: &mut CppUkEngine, seq: &str) {
        let mut r_utf16 = Vec::<u16>::new();
        let mut c_utf16 = Vec::<u16>::new();

        for (step_idx, ch) in seq.chars().enumerate() {
            if ch == '\x08' {
                let r_out = rust.process_backspace();
                let c_out = cpp.process_backspace();
                assert_eq!(
                    r_out.changed, c_out.changed,
                    "backspace changed mismatch at step {step_idx} in {seq:?}"
                );
                assert_eq!(
                    r_out.backspaces, c_out.backs,
                    "backspace backs mismatch at step {step_idx} in {seq:?}"
                );
                assert_eq!(
                    r_out.text.as_bytes(),
                    c_out.bytes.as_slice(),
                    "backspace text mismatch at step {step_idx} in {seq:?}"
                );

                if r_out.changed {
                    r_utf16.truncate(r_utf16.len().saturating_sub(r_out.backspaces));
                    r_utf16.extend(r_out.text.encode_utf16());
                } else {
                    r_utf16.truncate(r_utf16.len().saturating_sub(r_out.backspaces.max(1)));
                }
                if c_out.changed {
                    c_utf16.truncate(c_utf16.len().saturating_sub(c_out.backs));
                    c_utf16.extend(String::from_utf8_lossy(&c_out.bytes).encode_utf16());
                } else {
                    c_utf16.truncate(c_utf16.len().saturating_sub(c_out.backs.max(1)));
                }
            } else {
                let r_out = rust.process_key(ch as u32);
                let c_out = cpp.process_key(ch as u32);
                assert_eq!(
                    r_out.changed, c_out.changed,
                    "changed mismatch on char {ch:?} (step {step_idx}) in {seq:?}"
                );
                assert_eq!(
                    r_out.backspaces, c_out.backs,
                    "backspaces mismatch on char {ch:?} (step {step_idx}) in {seq:?}"
                );
                if rust.options.output_encoding == OutputEncoding::UnicodeNfc {
                    assert_eq!(
                        r_out.text.as_bytes(),
                        c_out.bytes.as_slice(),
                        "text mismatch on char {ch:?} (step {step_idx}) in {seq:?}"
                    );
                } else {
                    // C++ UniDecomposed emits UTF-16LE bytes; convert to UTF-8 for comparison
                    let utf16_units: Vec<u16> = c_out
                        .bytes
                        .chunks_exact(2)
                        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
                        .collect();
                    let cpp_str = String::from_utf16(&utf16_units).unwrap();
                    assert_eq!(
                        r_out.text, cpp_str,
                        "NFD text mismatch on char {ch:?} (step {step_idx}) in {seq:?}"
                    );
                }
                let expected_kind = if c_out.out_type == 0 {
                    OutputKind::CharOutput
                } else {
                    OutputKind::KeyOutput
                };
                assert_eq!(r_out.output_kind, expected_kind);

                if r_out.changed {
                    r_utf16.truncate(r_utf16.len().saturating_sub(r_out.backspaces));
                    r_utf16.extend(r_out.text.encode_utf16());
                } else {
                    let mut buf = [0u16; 2];
                    r_utf16.extend_from_slice(ch.encode_utf16(&mut buf));
                }
                if c_out.changed {
                    c_utf16.truncate(c_utf16.len().saturating_sub(c_out.backs));
                    if rust.options.output_encoding == OutputEncoding::UnicodeNfc {
                        c_utf16.extend(String::from_utf8_lossy(&c_out.bytes).encode_utf16());
                    } else {
                        c_utf16.extend(
                            c_out
                                .bytes
                                .chunks_exact(2)
                                .map(|pair| u16::from_le_bytes([pair[0], pair[1]])),
                        );
                    }
                } else {
                    let mut buf = [0u16; 2];
                    c_utf16.extend_from_slice(ch.encode_utf16(&mut buf));
                }
            }
            assert_eq!(r_utf16, c_utf16);
        }
    }

    static CPP_UK_MUTEX: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn differential_telex_corpus_vs_cpp_unikey() {
        let _cpp_guard = CPP_UK_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
        let corpus = [
            "Tieesng Vieejt ",
            "Xin chaof thees gioowis ",
            "Traiwf nafy maf ddi chowi thif tuyeejt vowif ",
            "dduwowcj khuyeesn khisch nguwowif ddocj ",
            "Gioowis thieeuj veef bbooj gox SenKey ",
            "Giangf giuwx giinff giuworngf ",
            "quas quar quaf quys quooocs ",
            "thuoowrng thuowrng thuoowr ",
            "hoaf thuyr tuyf ngoaf ",
            "hieesu kieenr nguyeeenx huyeenf ",
            "ddangw dduwowfng ddi \x08\x08\x08nguwowif ",
            "toaf\x08",
            "t\x08Tieesng ",
            "khuyenh quyenh giengs giieesng ",
            "aaf eef oof awf uwf owf ",
            "a[s o]s ",
            "www ",
            "window software development ",
            "khong\x08\x08ngon ",
        ];

        for &(modern_style, auto_restore) in
            &[(false, false), (true, false), (false, true), (true, true)]
        {
            let mut rust = SenKeyEngine::new();
            rust.options.modern_style = modern_style;
            rust.options.auto_restore_english = auto_restore;

            let mut cpp = CppUkEngine::new();
            cpp.set_options(true, modern_style, false, true, auto_restore);

            for sample in corpus {
                rust.reset();
                cpp.reset();
                assert_engine_step_parity(&mut rust, &mut cpp, sample);
            }
        }
    }

    #[test]
    fn differential_vni_and_viqr_and_nfd_vs_cpp_unikey() {
        let _cpp_guard = CPP_UK_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
        let vni_cases = [
            "Tie6ng1 Vie6t5 ",
            "d9u7o7c5 thu7o7ng3 hoa2 thuy3 ",
            "Gio7i1 Giang2 qua1 quy1 ",
            "thuo7ng3\x08\x08o7ng ",
            "window2 test5 ",
        ];
        let mut rust = SenKeyEngine::new();
        rust.set_input_method(InputMethod::Vni);
        rust.options.auto_restore_english = true;

        let mut cpp = CppUkEngine::new();
        cpp.set_input_method(CppInputMethod::Vni);
        cpp.set_options(true, false, false, true, true);

        for s in vni_cases {
            rust.reset();
            cpp.reset();
            assert_engine_step_parity(&mut rust, &mut cpp, s);
        }

        // VIQR
        rust.set_input_method(InputMethod::Viqr);
        rust.options.auto_restore_english = false;
        cpp.set_input_method(CppInputMethod::Viqr);
        cpp.set_options(true, false, false, true, false);
        for s in ["Tie^'ng Vie^.t ", "Ddu+o+.c ", "Ho`a Thu?y "] {
            rust.reset();
            cpp.reset();
            assert_engine_step_parity(&mut rust, &mut cpp, s);
        }

        // NFD / Unicode Decomposed parity
        rust.set_input_method(InputMethod::Telex);
        rust.options.output_encoding = OutputEncoding::UnicodeNfd;
        cpp.set_input_method(CppInputMethod::Telex);
        cpp.set_charset(CHARSET_UNIDECOMPOSED);
        for s in ["Tieesng Vieejt ", "as\x08af ", "dduwowcj "] {
            rust.reset();
            cpp.reset();
            assert_engine_step_parity(&mut rust, &mut cpp, s);
        }
        let _ = CHARSET_XUTF8;
    }

    #[test]
    fn differential_macros_vs_cpp_unikey() {
        let _cpp_guard = CPP_UK_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
        let mut rust = SenKeyEngine::new();
        rust.options.macro_enabled = true;
        rust.macros.insert("vn", "Việt Nam");
        rust.macros.insert("hn", "Hà Nội");

        let mut cpp = CppUkEngine::new();
        cpp.set_options(true, false, true, true, false);
        assert!(cpp.add_macro("hn", "Hà Nội"));
        assert!(cpp.add_macro("vn", "Việt Nam"));

        for s in ["vn ", "Tooi owr hn ", "vn, hn! "] {
            rust.reset();
            cpp.reset();
            assert_engine_step_parity(&mut rust, &mut cpp, s);
        }
    }

    #[test]
    fn document_intentional_xunikey_bug_fixes() {
        // 1. SimpleTelex in X-UniKey 1.0.4 inputproc.cpp:276 fell through to Telex (`[` -> `ơ`),
        //    whereas SenKey properly wires `InputMethod::SimpleTelex` to SimpleTelexMethodMapping.
        let mut rust = SenKeyEngine::new();
        rust.set_input_method(InputMethod::SimpleTelex);
        assert_eq!(simulate_typing(&mut rust, "a[ "), "a[ ");

        // 2. Latin-1 0xC3 ('Ã') was duplicated as 0xC2 in inputproc.cpp:54; SenKey maps 0xC3 -> A4.
        assert_eq!(
            senkey_engine::VnLexiName::from_iso_code(0xC3),
            Some(senkey_engine::VnLexiName::A4)
        );
    }

    #[test]
    fn differential_converter_all_19_charsets_vs_cpp_uvconv() {
        let texts = [
            "Tiếng Việt Nam chuẩn mực: Ă Â Đ Ê Ô Ơ Ư ă â đ ê ô ơ ư.",
            "AaÁáÀàẢảÃãẠạÂâẤấẦầẨẩẪẫẬậĂăẮắẰằẲẳẴẵẶặĐđEeÉéÈèẺẻẼẽẸẹÊêẾếỀềỂểỄễỆệIiÍíÌìỈỉĨĩỊịOoÓóÒòỎỏÕõỌọÔôỐốỒồỔổỖỗỘộƠơỚớỜờỞởỠỡỢợUuÚúÙùỦủŨũỤụƯưỨứỪừỬửỮữỰựYyÝýỲỳỶỷỸỹỴỵ",
            "Mixed ASCII, numbers 1234567890, URLs https://senkey.dev/docs?q=test&lang=vi and mailto:hi@senkey.dev.",
            "Dấu câu đặc biệt: “trích dẫn” — dài… € ™",
        ];

        for text in texts {
            for charset in Charset::ALL {
                let r_opts = ConvertOptions::default();
                let c_opts = CppVnConvOptions {
                    viqr_mixed: false,
                    viqr_esc: true,
                    to_upper: false,
                    to_lower: false,
                    remove_tone: false,
                };

                let rust_bytes = convert_bytes(Charset::Utf8, charset, text.as_bytes(), &r_opts);
                let cpp_bytes = cpp_uvconv_convert(
                    Charset::Utf8.to_uvconv_id(),
                    charset.to_uvconv_id(),
                    text.as_bytes(),
                    c_opts,
                )
                .unwrap();

                assert_eq!(
                    rust_bytes, cpp_bytes,
                    "UTF-8 -> {:?} byte mismatch on {text:?}",
                    charset
                );

                // Also verify Target -> UTF-8 byte parity
                let rust_back = convert_bytes(charset, Charset::Utf8, &rust_bytes, &r_opts);
                let cpp_back = cpp_uvconv_convert(
                    charset.to_uvconv_id(),
                    Charset::Utf8.to_uvconv_id(),
                    &cpp_bytes,
                    c_opts,
                )
                .unwrap();
                assert_eq!(
                    rust_back, cpp_back,
                    "{:?} -> UTF-8 byte mismatch on {text:?}",
                    charset
                );
            }
        }
    }

    #[test]
    fn differential_converter_options_vs_cpp_uvconv() {
        let text = "Tiếng Việt Có Dấu & URL https://example.com/a?x=1";
        for (to_upper, to_lower, remove_tone, viqr_mixed) in [
            (true, false, false, false),
            (false, true, false, false),
            (false, false, true, false),
            (false, false, false, true),
        ] {
            let r_opts = ConvertOptions {
                viqr_mixed,
                viqr_escape: true,
                to_upper,
                to_lower,
                remove_tone,
            };
            let c_opts = CppVnConvOptions {
                viqr_mixed,
                viqr_esc: true,
                to_upper,
                to_lower,
                remove_tone,
            };
            for charset in [
                Charset::Utf8,
                Charset::Viqr,
                Charset::VniWin,
                Charset::Tcvn3,
            ] {
                let rb = convert_bytes(Charset::Utf8, charset, text.as_bytes(), &r_opts);
                let cb = cpp_uvconv_convert(
                    Charset::Utf8.to_uvconv_id(),
                    charset.to_uvconv_id(),
                    text.as_bytes(),
                    c_opts,
                )
                .unwrap();
                assert_eq!(
                    rb, cb,
                    "Options mismatch on {:?} ({to_upper}, {to_lower}, {remove_tone}, {viqr_mixed})",
                    charset
                );
            }
        }
    }
}
