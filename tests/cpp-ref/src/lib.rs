// SenKey - Safe Rust FFI facade over unmodified upstream C++ X-UniKey 1.0.4 and UVConverter 1.1.3b
// SPDX-License-Identifier: GPL-3.0-or-later

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::ffi::CString;
use std::ptr::NonNull;

#[repr(C)]
struct UkRefHandle {
    _private: [u8; 0],
}

extern "C" {
    fn uk_ref_create() -> *mut UkRefHandle;
    fn uk_ref_destroy(h: *mut UkRefHandle);
    fn uk_ref_reset(h: *mut UkRefHandle);
    fn uk_ref_set_viet_key(h: *mut UkRefHandle, enabled: i32);
    fn uk_ref_set_im(h: *mut UkRefHandle, im: i32);
    fn uk_ref_set_charset(h: *mut UkRefHandle, charset_id: i32);
    fn uk_ref_set_options(
        h: *mut UkRefHandle,
        free_marking: i32,
        modern_style: i32,
        macro_enabled: i32,
        spell_check: i32,
        auto_non_vn_restore: i32,
    );
    fn uk_ref_set_caps(h: *mut UkRefHandle, shift_pressed: i32, caps_lock_on: i32);
    fn uk_ref_add_macro(h: *mut UkRefHandle, key: *const i8, text: *const i8) -> i32;
    fn uk_ref_process(
        h: *mut UkRefHandle,
        key_code: u32,
        out_backs: *mut i32,
        out_buf: *mut u8,
        out_size: *mut i32,
        out_type: *mut i32,
    ) -> i32;
    fn uk_ref_process_backspace(
        h: *mut UkRefHandle,
        out_backs: *mut i32,
        out_buf: *mut u8,
        out_size: *mut i32,
        out_type: *mut i32,
    ) -> i32;
    fn uk_ref_restore_keystrokes(
        h: *mut UkRefHandle,
        out_backs: *mut i32,
        out_buf: *mut u8,
        out_size: *mut i32,
        out_type: *mut i32,
    ) -> i32;

    fn uv_ref_convert(
        in_charset: i32,
        out_charset: i32,
        input: *const u8,
        in_len: i32,
        output: *mut u8,
        out_len: *mut i32,
        viqr_mixed: i32,
        viqr_esc: i32,
        to_upper: i32,
        to_lower: i32,
        remove_tone: i32,
    ) -> i32;
}

pub const CHARSET_UNICODE: i32 = 0;
pub const CHARSET_UNIUTF8: i32 = 1;
pub const CHARSET_UNIREF: i32 = 2;
pub const CHARSET_UNIREF_HEX: i32 = 3;
pub const CHARSET_UNIDECOMPOSED: i32 = 4;
pub const CHARSET_WINCP1258: i32 = 5;
pub const CHARSET_UNI_CSTRING: i32 = 6;
pub const CHARSET_VIQR: i32 = 10;
pub const CHARSET_UTF8VIQR: i32 = 11;
pub const CHARSET_XUTF8: i32 = 12;
pub const CHARSET_TCVN3: i32 = 20;
pub const CHARSET_VPS: i32 = 21;
pub const CHARSET_VISCII: i32 = 22;
pub const CHARSET_BKHCM1: i32 = 23;
pub const CHARSET_VIETWAREF: i32 = 24;
pub const CHARSET_ISC: i32 = 25;
pub const CHARSET_VNIWIN: i32 = 40;
pub const CHARSET_BKHCM2: i32 = 41;
pub const CHARSET_VIETWAREX: i32 = 42;
pub const CHARSET_VNIMAC: i32 = 43;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CppInputMethod {
    Telex = 0,
    Vni = 1,
    Viqr = 2,
    MsVi = 3,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CppEngineStep {
    pub changed: bool,
    pub backs: usize,
    pub bytes: Vec<u8>,
    pub out_type: i32,
}

#[derive(Debug)]
pub struct CppUkEngine {
    handle: NonNull<UkRefHandle>,
}

impl CppUkEngine {
    pub fn new() -> Self {
        // SAFETY: `uk_ref_create` allocates and initializes a `UkRefHandle` on the C++ heap.
        let ptr = unsafe { uk_ref_create() };
        Self {
            handle: NonNull::new(ptr).expect("uk_ref_create returned null"),
        }
    }

    pub fn reset(&mut self) {
        // SAFETY: `self.handle` is a valid owned `UkRefHandle`.
        unsafe { uk_ref_reset(self.handle.as_ptr()) };
    }

    pub fn set_viet_key(&mut self, enabled: bool) {
        // SAFETY: `self.handle` is valid.
        unsafe { uk_ref_set_viet_key(self.handle.as_ptr(), i32::from(enabled)) };
    }

    pub fn set_input_method(&mut self, im: CppInputMethod) {
        // SAFETY: `self.handle` is valid.
        unsafe { uk_ref_set_im(self.handle.as_ptr(), im as i32) };
    }

    pub fn set_charset(&mut self, charset_id: i32) {
        // SAFETY: `self.handle` is valid.
        unsafe { uk_ref_set_charset(self.handle.as_ptr(), charset_id) };
    }

    pub fn set_options(
        &mut self,
        free_marking: bool,
        modern_style: bool,
        macro_enabled: bool,
        spell_check: bool,
        auto_non_vn_restore: bool,
    ) {
        // SAFETY: `self.handle` is valid.
        unsafe {
            uk_ref_set_options(
                self.handle.as_ptr(),
                i32::from(free_marking),
                i32::from(modern_style),
                i32::from(macro_enabled),
                i32::from(spell_check),
                i32::from(auto_non_vn_restore),
            );
        }
    }

    pub fn set_caps(&mut self, shift_pressed: bool, caps_lock_on: bool) {
        // SAFETY: `self.handle` is valid.
        unsafe {
            uk_ref_set_caps(
                self.handle.as_ptr(),
                i32::from(shift_pressed),
                i32::from(caps_lock_on),
            );
        }
    }

    pub fn add_macro(&mut self, key: &str, text: &str) -> bool {
        let c_key = CString::new(key).expect("macro key CString");
        let c_text = CString::new(text).expect("macro text CString");
        // SAFETY: Valid C strings passed to `uk_ref_add_macro`.
        unsafe { uk_ref_add_macro(self.handle.as_ptr(), c_key.as_ptr(), c_text.as_ptr()) >= 0 }
    }

    pub fn process_key(&mut self, key_code: u32) -> CppEngineStep {
        let mut backs = 0i32;
        let mut buf = [0u8; 4096];
        let mut size = buf.len() as i32;
        let mut out_type = 0i32;
        // SAFETY: Valid pointers to stack buffers.
        let ret = unsafe {
            uk_ref_process(
                self.handle.as_ptr(),
                key_code,
                &mut backs,
                buf.as_mut_ptr(),
                &mut size,
                &mut out_type,
            )
        };
        let len = (size.max(0) as usize).min(buf.len());
        CppEngineStep {
            changed: ret != 0,
            backs: backs.max(0) as usize,
            bytes: buf[..len].to_vec(),
            out_type,
        }
    }

    pub fn process_backspace(&mut self) -> CppEngineStep {
        let mut backs = 0i32;
        let mut buf = [0u8; 4096];
        let mut size = buf.len() as i32;
        let mut out_type = 0i32;
        // SAFETY: Valid pointers to stack buffers.
        let ret = unsafe {
            uk_ref_process_backspace(
                self.handle.as_ptr(),
                &mut backs,
                buf.as_mut_ptr(),
                &mut size,
                &mut out_type,
            )
        };
        let len = (size.max(0) as usize).min(buf.len());
        CppEngineStep {
            changed: ret != 0,
            backs: backs.max(0) as usize,
            bytes: buf[..len].to_vec(),
            out_type,
        }
    }

    pub fn restore_keystrokes(&mut self) -> CppEngineStep {
        let mut backs = 0i32;
        let mut buf = [0u8; 4096];
        let mut size = buf.len() as i32;
        let mut out_type = 0i32;
        // SAFETY: Valid pointers to stack buffers.
        let ret = unsafe {
            uk_ref_restore_keystrokes(
                self.handle.as_ptr(),
                &mut backs,
                buf.as_mut_ptr(),
                &mut size,
                &mut out_type,
            )
        };
        let len = (size.max(0) as usize).min(buf.len());
        CppEngineStep {
            changed: ret != 0,
            backs: backs.max(0) as usize,
            bytes: buf[..len].to_vec(),
            out_type,
        }
    }

    pub fn simulate_typing(&mut self, seq: &str) -> String {
        let mut utf16: Vec<u16> = Vec::new();
        for ch in seq.chars() {
            if ch == '\x08' {
                let step = self.process_backspace();
                if step.changed {
                    let new_len = utf16.len().saturating_sub(step.backs);
                    utf16.truncate(new_len);
                    let s = String::from_utf8_lossy(&step.bytes);
                    utf16.extend(s.encode_utf16());
                } else {
                    let b = step.backs.max(1);
                    let new_len = utf16.len().saturating_sub(b);
                    utf16.truncate(new_len);
                }
            } else {
                let step = self.process_key(ch as u32);
                if step.changed {
                    let new_len = utf16.len().saturating_sub(step.backs);
                    utf16.truncate(new_len);
                    let s = String::from_utf8_lossy(&step.bytes);
                    utf16.extend(s.encode_utf16());
                } else {
                    let mut tmp = [0u16; 2];
                    utf16.extend_from_slice(ch.encode_utf16(&mut tmp));
                }
            }
        }
        String::from_utf16_lossy(&utf16)
    }
}

impl Default for CppUkEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for CppUkEngine {
    fn drop(&mut self) {
        // SAFETY: `self.handle` was created by `uk_ref_create` and is dropped once.
        unsafe { uk_ref_destroy(self.handle.as_ptr()) };
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct CppVnConvOptions {
    pub viqr_mixed: bool,
    pub viqr_esc: bool,
    pub to_upper: bool,
    pub to_lower: bool,
    pub remove_tone: bool,
}

static UVCONV_MUTEX: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub fn cpp_uvconv_convert(
    in_charset: i32,
    out_charset: i32,
    input: &[u8],
    opts: CppVnConvOptions,
) -> Result<Vec<u8>, i32> {
    let _guard = UVCONV_MUTEX.lock().expect("uvconv mutex poisoned");
    let mut cap = input.len().saturating_mul(10).max(256);
    loop {
        let mut out = vec![0u8; cap];
        let mut out_len = cap as i32;
        // SAFETY: Valid input/output slice pointers passed to `uv_ref_convert`.
        let rc = unsafe {
            uv_ref_convert(
                in_charset,
                out_charset,
                input.as_ptr(),
                input.len() as i32,
                out.as_mut_ptr(),
                &mut out_len,
                i32::from(opts.viqr_mixed),
                i32::from(opts.viqr_esc),
                i32::from(opts.to_upper),
                i32::from(opts.to_lower),
                i32::from(opts.remove_tone),
            )
        };
        if rc == 0 {
            out.truncate(out_len.max(0) as usize);
            return Ok(out);
        }
        // VNCONV_OUT_OF_MEMORY == 5
        if rc == 5 && cap < 64 * 1024 * 1024 {
            cap *= 2;
            continue;
        }
        return Err(rc);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpp_uk_engine_smoke() {
        let mut eng = CppUkEngine::new();
        assert_eq!(eng.simulate_typing("Tieesng Vieejt "), "Tiếng Việt ");
    }

    #[test]
    fn cpp_uvconv_smoke() {
        let out = cpp_uvconv_convert(
            CHARSET_UNIUTF8,
            CHARSET_TCVN3,
            "Tiếng Việt".as_bytes(),
            CppVnConvOptions::default(),
        )
        .unwrap();
        let back = cpp_uvconv_convert(
            CHARSET_TCVN3,
            CHARSET_UNIUTF8,
            &out,
            CppVnConvOptions::default(),
        )
        .unwrap();
        assert_eq!(String::from_utf8(back).unwrap(), "Tiếng Việt");
    }
}
