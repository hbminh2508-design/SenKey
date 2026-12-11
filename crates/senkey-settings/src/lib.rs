// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Configuration persistence, backup/restore, conflict checks, autostart,
//! GitHub Releases SHA-256 verification, Named Pipe IPC, and panic-safe C ABI.

pub mod autostart;
pub mod backup;
pub mod config;
pub mod conflict;
pub mod ffi;
pub mod ipc;
pub mod updater;

pub use config::{
    AppearanceConfig, HotkeysConfig, InputConfig, InputMethodConfig, MacroRule,
    OutputEncodingConfig, PerAppPreference, SenKeyConfig, SystemConfig, ThemeMode, ToneStyleConfig,
};

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use std::ffi::{CStr, CString};
    use std::io::Cursor;
    use std::path::Path;
    use std::ptr;

    use crate::autostart::format_autostart_command;
    use crate::backup::{export_backup, hex_digest, import_backup, BackupBundle};
    use crate::config::{PerAppPreference, SenKeyConfig};
    use crate::conflict::{analyze_conflicts, ConflictKind};
    use crate::ffi::{
        senkey_backup_export, senkey_backup_import, senkey_config_load_json,
        senkey_config_save_json, senkey_convert_text, senkey_default_config_json,
        senkey_engine_test_input, senkey_gaming_evaluate, senkey_string_free,
        senkey_verify_file_sha256, senkey_verify_update_release, senkey_version,
    };
    use crate::ipc::{read_frame, write_frame, IpcRequest, IpcResponse, TrayStatusSnapshot};
    use crate::updater::{evaluate_release_json, verify_bytes_sha256};

    #[test]
    fn config_atomic_save_reload_and_per_app_persistence() {
        let dir = std::env::temp_dir().join(format!("senkey_cfg_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("config.toml");

        let mut cfg = SenKeyConfig::default();
        cfg.input.modern_style_check();
        cfg.set_per_app_preference(PerAppPreference {
            process_name: "C:\\Windows\\System32\\notepad.exe".into(),
            viet_mode: false,
            charset: "UTF-8".into(),
            input_method: None,
        });
        cfg.save_atomic(&path).unwrap();

        let reloaded = SenKeyConfig::load_or_default(&path).unwrap();
        let pref = reloaded.get_per_app_preference("Notepad.exe").unwrap();
        assert!(!pref.viet_mode);
        let _ = std::fs::remove_dir_all(&dir);
    }

    trait ConfigExt {
        fn modern_style_check(&mut self);
    }
    impl ConfigExt for crate::config::InputConfig {
        fn modern_style_check(&mut self) {
            self.spell_check = true;
        }
    }

    #[test]
    fn backup_roundtrip_and_tamper_detection() {
        let dir = std::env::temp_dir().join(format!("senkey_bak_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("backup.json");

        let mut cfg = SenKeyConfig::default();
        cfg.macros.push(crate::config::MacroRule {
            trigger: "vn".into(),
            expansion: "Việt Nam".into(),
        });
        export_backup(&cfg, &path).unwrap();
        let restored = import_backup(&path).unwrap();
        assert_eq!(restored, cfg);

        // Tamper JSON and confirm SHA-256 verification catches it
        let mut bundle: BackupBundle =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        bundle.config.system.start_with_windows = true;
        std::fs::write(&path, serde_json::to_string(&bundle).unwrap()).unwrap();
        assert!(import_backup(&path).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn conflict_detection_flags_legacy_imes_and_windows_vn_layout() {
        let reports = analyze_conflicts(
            &["explorer.exe", "UniKeyNT.exe", "EVKey64.exe"],
            &["00000409", "0000042A"],
        );
        assert_eq!(reports.len(), 3);
        assert_eq!(reports[0].kind, ConflictKind::LegacyHookProcess);
        assert_eq!(
            reports[2].kind,
            ConflictKind::BuiltInWindowsVietnameseLayout
        );
    }

    #[test]
    fn autostart_command_quotes_paths_with_spaces() {
        let cmd = format_autostart_command(Path::new(r"C:\Program Files\SenKey\senkey-tray.exe"));
        assert_eq!(
            cmd,
            r#""C:\Program Files\SenKey\senkey-tray.exe" --background"#
        );
    }

    #[test]
    fn updater_parses_release_and_verifies_sha256() {
        let payload_bytes = b"senkey-msi-installer-bytes";
        let expected_sha = hex_digest(payload_bytes);
        let json = format!(
            r#"{{
              "tag_name": "v0.2.0",
              "html_url": "https://github.com/senkey-ime/SenKey/releases/tag/v0.2.0",
              "body": "Checksums:\n{expected_sha}  SenKey-0.2.0-x64.msi",
              "assets": [
                {{
                  "name": "SenKey-0.2.0-x64.msi",
                  "browser_download_url": "https://example.invalid/SenKey-0.2.0-x64.msi",
                  "size": 123456
                }}
              ]
            }}"#
        );
        let res = evaluate_release_json("0.1.0", &json, "x64").unwrap();
        assert!(res.update_available);
        assert_eq!(res.latest_version, "0.2.0");
        assert_eq!(res.expected_sha256.as_deref(), Some(expected_sha.as_str()));
        assert!(verify_bytes_sha256(payload_bytes, &expected_sha));
        assert!(!verify_bytes_sha256(b"tampered", &expected_sha));
    }

    #[test]
    fn ipc_frame_roundtrip_and_oversized_rejection() {
        let mut buf = Vec::new();
        let req = IpcRequest::SetVietMode { enabled: true };
        write_frame(&mut buf, &req).unwrap();
        let decoded: IpcRequest = read_frame(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(decoded, req);

        let mut resp_buf = Vec::new();
        let resp = IpcResponse::Status(TrayStatusSnapshot {
            version: "0.1.0".into(),
            viet_enabled: true,
            gaming_mode_enabled: true,
            active_process: "notepad.exe".into(),
            input_method: "Telex".into(),
        });
        write_frame(&mut resp_buf, &resp).unwrap();
        let decoded_resp: IpcResponse = read_frame(&mut Cursor::new(&resp_buf)).unwrap();
        assert_eq!(decoded_resp, resp);

        let huge_header = (10u32 * 1024 * 1024).to_le_bytes();
        let err = read_frame::<_, IpcRequest>(&mut Cursor::new(&huge_header)).unwrap_err();
        assert!(err.to_string().contains("exceeds maximum"));
    }

    #[test]
    fn panic_safe_ffi_roundtrip_and_null_handling() {
        // SAFETY: All CString pointers passed to FFI are valid NUL-terminated strings allocated in this test,
        // and every returned non-null heap string is freed once via senkey_string_free.
        unsafe {
            let ver = CStr::from_ptr(senkey_version()).to_str().unwrap();
            assert_eq!(ver, env!("CARGO_PKG_VERSION"));

            senkey_string_free(ptr::null_mut());
            assert!(senkey_engine_test_input(ptr::null(), 0, false, false, false, true).is_null());

            let inp = CString::new("Tieesng Vieejt ").unwrap();
            let res_ptr = senkey_engine_test_input(inp.as_ptr(), 0, false, false, true, true);
            assert!(!res_ptr.is_null());
            assert_eq!(CStr::from_ptr(res_ptr).to_str().unwrap(), "Tiếng Việt ");
            senkey_string_free(res_ptr);

            let conv_in = CString::new("Tiếng Việt").unwrap();
            let from = CString::new("UTF-8").unwrap();
            let to = CString::new("VIQR").unwrap();
            let mut err_ptr: *mut i8 = ptr::null_mut();
            let conv_out = senkey_convert_text(
                conv_in.as_ptr(),
                from.as_ptr(),
                to.as_ptr(),
                false,
                false,
                false,
                &mut err_ptr,
            );
            assert!(err_ptr.is_null());
            assert_eq!(CStr::from_ptr(conv_out).to_str().unwrap(), "Tie^'ng Vie^.t");
            senkey_string_free(conv_out);

            let game = CString::new("VALORANT-Win64-Shipping.exe").unwrap();
            assert_eq!(senkey_gaming_evaluate(game.as_ptr(), 0x57, false, 0, 0), 0);
            assert_eq!(senkey_gaming_evaluate(game.as_ptr(), 0x57, false, 0, 1), 1);

            let def_ptr = senkey_default_config_json();
            assert!(!def_ptr.is_null());

            let tmp_dir = std::env::temp_dir().join(format!("senkey_ffi_{}", std::process::id()));
            let _ = std::fs::create_dir_all(&tmp_dir);
            let cfg_path = CString::new(tmp_dir.join("c.toml").to_string_lossy().as_ref()).unwrap();
            let bak_path = CString::new(tmp_dir.join("b.json").to_string_lossy().as_ref()).unwrap();

            assert_eq!(
                senkey_config_save_json(cfg_path.as_ptr(), def_ptr, &mut err_ptr),
                0
            );
            let loaded = senkey_config_load_json(cfg_path.as_ptr());
            assert!(!loaded.is_null());
            senkey_string_free(loaded);

            assert_eq!(
                senkey_backup_export(def_ptr, bak_path.as_ptr(), &mut err_ptr),
                0
            );
            let imp = senkey_backup_import(bak_path.as_ptr(), &mut err_ptr);
            assert!(!imp.is_null());
            senkey_string_free(imp);
            senkey_string_free(def_ptr);

            let cur_v = CString::new("0.1.0").unwrap();
            let rel = CString::new(r#"{"tag_name":"v0.1.1","assets":[]}"#).unwrap();
            let upd = senkey_verify_update_release(cur_v.as_ptr(), rel.as_ptr(), &mut err_ptr);
            assert!(!upd.is_null());
            senkey_string_free(upd);

            let digest = hex_digest(&std::fs::read(tmp_dir.join("c.toml")).unwrap());
            let c_digest = CString::new(digest).unwrap();
            assert_eq!(
                senkey_verify_file_sha256(cfg_path.as_ptr(), c_digest.as_ptr()),
                1
            );
            let _ = std::fs::remove_dir_all(&tmp_dir);
        }
    }
}
