// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Panic-safe `extern "C"` FFI boundary for `SenKey.WinUI.exe` (`include/senkey_ffi.h`).
//! Every exported symbol wraps its body inside `catch_unwind` so no Rust panic ever crosses FFI.

use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::ptr;

use senkey_converter::{convert_bytes, Charset, ConvertOptions};
use senkey_engine::{simulate_typing, InputMethod, OutputEncoding, SenKeyEngine};
use senkey_gaming::{GamingDecision, ModifierState, SmartGamingEngine, TextInputContext};

use crate::autostart::{is_autostart_enabled, set_autostart};
use crate::backup::{export_backup, import_backup};
use crate::config::SenKeyConfig;
use crate::conflict::detect_system_conflicts;
use crate::updater::{evaluate_release_json, verify_file_sha256};

const VERSION_CSTR: &[u8] = concat!(env!("CARGO_PKG_VERSION"), "\0").as_bytes();

fn alloc_cstring(s: &str) -> *mut c_char {
    let sanitized: String = s.chars().map(|c| if c == '\0' { ' ' } else { c }).collect();
    match CString::new(sanitized) {
        Ok(cs) => cs.into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

unsafe fn set_err(err_out: *mut *mut c_char, msg: &str) {
    if !err_out.is_null() {
        // SAFETY: Caller passed a valid non-null `*mut *mut c_char` out-parameter.
        unsafe {
            *err_out = alloc_cstring(msg);
        }
    }
}

unsafe fn read_cstr<'a>(ptr: *const c_char) -> Option<&'a str> {
    if ptr.is_null() {
        return None;
    }
    // SAFETY: Caller guarantees `ptr` points to a valid NUL-terminated C string.
    let cstr = unsafe { CStr::from_ptr(ptr) };
    cstr.to_str().ok()
}

/// Returns static UTF-8 version string (`"0.1.0"`). Caller MUST NOT free.
#[no_mangle]
pub extern "C" fn senkey_version() -> *const c_char {
    VERSION_CSTR.as_ptr().cast::<c_char>()
}

/// Frees a heap string previously allocated by `senkey_*`. Safe to pass NULL.
///
/// # Safety
/// `ptr` must either be NULL or a pointer previously returned by `senkey_*` in this DLL.
#[no_mangle]
pub unsafe extern "C" fn senkey_string_free(ptr: *mut c_char) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if !ptr.is_null() {
            // SAFETY: `ptr` was originally created via `CString::into_raw` in this module.
            unsafe {
                drop(CString::from_raw(ptr));
            }
        }
    }));
}

#[no_mangle]
pub extern "C" fn senkey_default_config_json() -> *mut c_char {
    catch_unwind(
        || match serde_json::to_string_pretty(&SenKeyConfig::default()) {
            Ok(json) => alloc_cstring(&json),
            Err(_) => ptr::null_mut(),
        },
    )
    .unwrap_or(ptr::null_mut())
}

/// # Safety
/// `path_utf8` must be NULL or a valid NUL-terminated UTF-8 string pointer.
#[no_mangle]
pub unsafe extern "C" fn senkey_config_load_json(path_utf8: *const c_char) -> *mut c_char {
    catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: `path_utf8` validity checked inside `read_cstr`.
        let cfg = match unsafe { read_cstr(path_utf8) } {
            Some(p) if !p.is_empty() => {
                SenKeyConfig::load_or_default(Path::new(p)).unwrap_or_default()
            }
            _ => SenKeyConfig::default(),
        };
        match serde_json::to_string(&cfg) {
            Ok(json) => alloc_cstring(&json),
            Err(_) => ptr::null_mut(),
        }
    }))
    .unwrap_or(ptr::null_mut())
}

/// # Safety
/// `path_utf8` and `config_json` must be valid NUL-terminated UTF-8 string pointers; `err_out` may be NULL.
#[no_mangle]
pub unsafe extern "C" fn senkey_config_save_json(
    path_utf8: *const c_char,
    config_json: *const c_char,
    err_out: *mut *mut c_char,
) -> i32 {
    catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: Validated non-null NUL-terminated pointers checked via `read_cstr`.
        let (Some(path), Some(json)) = (unsafe { read_cstr(path_utf8) }, unsafe {
            read_cstr(config_json)
        }) else {
            // SAFETY: `set_err` checks `err_out.is_null()`.
            unsafe { set_err(err_out, "null or invalid UTF-8 argument") };
            return -1;
        };
        let cfg: SenKeyConfig = match serde_json::from_str(json) {
            Ok(c) => c,
            Err(e) => {
                // SAFETY: `set_err` checks `err_out.is_null()`.
                unsafe { set_err(err_out, &e.to_string()) };
                return -2;
            }
        };
        if let Err(e) = cfg.save_atomic(Path::new(path)) {
            // SAFETY: `set_err` checks `err_out.is_null()`.
            unsafe { set_err(err_out, &e.to_string()) };
            return -3;
        }
        0
    }))
    .unwrap_or(-99)
}

/// # Safety
/// `input_utf8` must be a valid NUL-terminated UTF-8 string pointer (or NULL).
#[no_mangle]
pub unsafe extern "C" fn senkey_engine_test_input(
    input_utf8: *const c_char,
    method_id: i32,
    modern_style: bool,
    nfd: bool,
    auto_restore: bool,
    spell_check: bool,
) -> *mut c_char {
    catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: `read_cstr` checks null pointer.
        let Some(input) = (unsafe { read_cstr(input_utf8) }) else {
            return ptr::null_mut();
        };
        let mut eng = SenKeyEngine::new();
        let method = match method_id {
            1 => InputMethod::Vni,
            2 => InputMethod::SimpleTelex,
            3 => InputMethod::Viqr,
            4 => InputMethod::MsVi,
            _ => InputMethod::Telex,
        };
        eng.set_input_method(method);
        eng.options.modern_style = modern_style;
        eng.options.output_encoding = if nfd {
            OutputEncoding::UnicodeNfd
        } else {
            OutputEncoding::UnicodeNfc
        };
        eng.options.auto_restore_english = auto_restore;
        eng.options.spell_check_enabled = spell_check;
        let out = simulate_typing(&mut eng, input);
        alloc_cstring(&out)
    }))
    .unwrap_or(ptr::null_mut())
}

/// # Safety
/// `input_utf8`, `from_charset`, and `to_charset` must be valid NUL-terminated UTF-8 pointers; `err_out` may be NULL.
#[no_mangle]
pub unsafe extern "C" fn senkey_convert_text(
    input_utf8: *const c_char,
    from_charset: *const c_char,
    to_charset: *const c_char,
    to_upper: bool,
    to_lower: bool,
    remove_tone: bool,
    err_out: *mut *mut c_char,
) -> *mut c_char {
    catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: All pointers checked by `read_cstr`.
        let (Some(input), Some(from_s), Some(to_s)) = (
            unsafe { read_cstr(input_utf8) },
            unsafe { read_cstr(from_charset) },
            unsafe { read_cstr(to_charset) },
        ) else {
            // SAFETY: `set_err` checks `err_out.is_null()`.
            unsafe { set_err(err_out, "null or invalid UTF-8 argument") };
            return ptr::null_mut();
        };
        let (Some(from_cs), Some(to_cs)) = (Charset::from_name(from_s), Charset::from_name(to_s))
        else {
            // SAFETY: `set_err` checks `err_out.is_null()`.
            unsafe { set_err(err_out, "unsupported charset name") };
            return ptr::null_mut();
        };
        let opts = ConvertOptions {
            to_upper,
            to_lower,
            remove_tone,
            ..Default::default()
        };
        let bytes = convert_bytes(from_cs, to_cs, input.as_bytes(), &opts);
        let text = String::from_utf8_lossy(&bytes);
        alloc_cstring(&text)
    }))
    .unwrap_or(ptr::null_mut())
}

/// # Safety
/// `process_utf8` must be a valid NUL-terminated UTF-8 string pointer (or NULL).
#[no_mangle]
pub unsafe extern "C" fn senkey_gaming_evaluate(
    process_utf8: *const c_char,
    vk: u16,
    is_repeat: bool,
    modifiers_mask: u8,
    context_id: i32,
) -> i32 {
    catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: `read_cstr` checks null pointer.
        let Some(proc_name) = (unsafe { read_cstr(process_utf8) }) else {
            return -1;
        };
        let ctx = match context_id {
            1 => TextInputContext::EditableIme,
            2 => TextInputContext::Gameplay,
            _ => TextInputContext::Unknown,
        };
        let mut gaming = SmartGamingEngine::new();
        match gaming.evaluate_key_down(
            proc_name,
            vk,
            is_repeat,
            ModifierState::from_mask(modifiers_mask),
            ctx,
            true,
        ) {
            GamingDecision::PassthroughRaw => 0,
            GamingDecision::AllowVietnamese => 1,
        }
    }))
    .unwrap_or(-99)
}

#[no_mangle]
pub extern "C" fn senkey_detect_conflicts_json() -> *mut c_char {
    catch_unwind(|| {
        let reports = detect_system_conflicts();
        match serde_json::to_string(&reports) {
            Ok(json) => alloc_cstring(&json),
            Err(_) => ptr::null_mut(),
        }
    })
    .unwrap_or(ptr::null_mut())
}

/// # Safety
/// `config_json` and `out_path_utf8` must be valid NUL-terminated UTF-8 pointers; `err_out` may be NULL.
#[no_mangle]
pub unsafe extern "C" fn senkey_backup_export(
    config_json: *const c_char,
    out_path_utf8: *const c_char,
    err_out: *mut *mut c_char,
) -> i32 {
    catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: `read_cstr` validates non-null pointers.
        let (Some(json), Some(path)) = (unsafe { read_cstr(config_json) }, unsafe {
            read_cstr(out_path_utf8)
        }) else {
            // SAFETY: `set_err` checks `err_out.is_null()`.
            unsafe { set_err(err_out, "null or invalid UTF-8 argument") };
            return -1;
        };
        let cfg: SenKeyConfig = match serde_json::from_str(json) {
            Ok(c) => c,
            Err(e) => {
                // SAFETY: `set_err` checks `err_out.is_null()`.
                unsafe { set_err(err_out, &e.to_string()) };
                return -2;
            }
        };
        if let Err(e) = export_backup(&cfg, Path::new(path)) {
            // SAFETY: `set_err` checks `err_out.is_null()`.
            unsafe { set_err(err_out, &e.to_string()) };
            return -3;
        }
        0
    }))
    .unwrap_or(-99)
}

/// # Safety
/// `in_path_utf8` must be a valid NUL-terminated UTF-8 pointer; `err_out` may be NULL.
#[no_mangle]
pub unsafe extern "C" fn senkey_backup_import(
    in_path_utf8: *const c_char,
    err_out: *mut *mut c_char,
) -> *mut c_char {
    catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: `read_cstr` validates non-null pointer.
        let Some(path) = (unsafe { read_cstr(in_path_utf8) }) else {
            // SAFETY: `set_err` checks `err_out.is_null()`.
            unsafe { set_err(err_out, "null or invalid UTF-8 path") };
            return ptr::null_mut();
        };
        match import_backup(Path::new(path)) {
            Ok(cfg) => match serde_json::to_string(&cfg) {
                Ok(json) => alloc_cstring(&json),
                Err(e) => {
                    // SAFETY: `set_err` checks `err_out.is_null()`.
                    unsafe { set_err(err_out, &e.to_string()) };
                    ptr::null_mut()
                }
            },
            Err(e) => {
                // SAFETY: `set_err` checks `err_out.is_null()`.
                unsafe { set_err(err_out, &e.to_string()) };
                ptr::null_mut()
            }
        }
    }))
    .unwrap_or(ptr::null_mut())
}

/// # Safety
/// `current_ver` and `release_json` must be valid NUL-terminated UTF-8 pointers; `err_out` may be NULL.
#[no_mangle]
pub unsafe extern "C" fn senkey_verify_update_release(
    current_ver: *const c_char,
    release_json: *const c_char,
    err_out: *mut *mut c_char,
) -> *mut c_char {
    catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: `read_cstr` validates non-null pointers.
        let (Some(cur), Some(rel)) = (unsafe { read_cstr(current_ver) }, unsafe {
            read_cstr(release_json)
        }) else {
            // SAFETY: `set_err` checks `err_out.is_null()`.
            unsafe { set_err(err_out, "null or invalid UTF-8 argument") };
            return ptr::null_mut();
        };
        let arch_hint = if cfg!(target_arch = "aarch64") {
            "arm64"
        } else {
            "x64"
        };
        match evaluate_release_json(cur, rel, arch_hint) {
            Ok(res) => match serde_json::to_string(&res) {
                Ok(json) => alloc_cstring(&json),
                Err(e) => {
                    // SAFETY: `set_err` checks `err_out.is_null()`.
                    unsafe { set_err(err_out, &e.to_string()) };
                    ptr::null_mut()
                }
            },
            Err(e) => {
                // SAFETY: `set_err` checks `err_out.is_null()`.
                unsafe { set_err(err_out, &e.to_string()) };
                ptr::null_mut()
            }
        }
    }))
    .unwrap_or(ptr::null_mut())
}

/// # Safety
/// `file_path_utf8` and `expected_hex` must be valid NUL-terminated UTF-8 pointers.
#[no_mangle]
pub unsafe extern "C" fn senkey_verify_file_sha256(
    file_path_utf8: *const c_char,
    expected_hex: *const c_char,
) -> i32 {
    catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: `read_cstr` validates non-null pointers.
        let (Some(p), Some(hex)) = (unsafe { read_cstr(file_path_utf8) }, unsafe {
            read_cstr(expected_hex)
        }) else {
            return -1;
        };
        match verify_file_sha256(Path::new(p), hex) {
            Ok(true) => 1,
            Ok(false) => 0,
            Err(_) => -2,
        }
    }))
    .unwrap_or(-99)
}

/// # Safety
/// `exe_path_utf8` must be NULL (when disabling) or a valid NUL-terminated UTF-8 pointer; `err_out` may be NULL.
#[no_mangle]
pub unsafe extern "C" fn senkey_autostart_set(
    enabled: bool,
    exe_path_utf8: *const c_char,
    err_out: *mut *mut c_char,
) -> i32 {
    catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: `read_cstr` validates null/UTF-8.
        let path_str = unsafe { read_cstr(exe_path_utf8) }.unwrap_or("");
        if enabled && path_str.is_empty() {
            // SAFETY: `set_err` checks `err_out.is_null()`.
            unsafe { set_err(err_out, "exe_path_utf8 is required when enabling autostart") };
            return -1;
        }
        match set_autostart(enabled, Path::new(path_str)) {
            Ok(()) => 0,
            Err(e) => {
                // SAFETY: `set_err` checks `err_out.is_null()`.
                unsafe { set_err(err_out, &e.to_string()) };
                -2
            }
        }
    }))
    .unwrap_or(-99)
}

#[no_mangle]
pub extern "C" fn senkey_autostart_is_enabled() -> i32 {
    catch_unwind(|| match is_autostart_enabled() {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    })
    .unwrap_or(-99)
}
