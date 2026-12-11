// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! COM InprocServer32 and TSF Input Processor Profile / Category registration.
//!
//! Uses `HKLM\Software\Classes\CLSID\...` when elevated, and gracefully falls
//! back to `HKCU\Software\Classes\CLSID\...` for per-user non-admin installs.

use std::path::PathBuf;

use windows::Win32::Foundation::{ERROR_SUCCESS, HMODULE};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
    HKEY_LOCAL_MACHINE, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ,
};
use windows::Win32::UI::Input::KeyboardAndMouse::HKL;
use windows::Win32::UI::TextServices::{
    CLSID_TF_CategoryMgr, CLSID_TF_InputProcessorProfiles, ITfCategoryMgr,
    ITfInputProcessorProfileMgr, GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT, GUID_TFCAT_TIPCAP_SECUREMODE,
    GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT, GUID_TFCAT_TIPCAP_UIELEMENTENABLED, GUID_TFCAT_TIP_KEYBOARD,
};
use windows_core::{GUID, HRESULT, PCWSTR};

use crate::factory::dll_hmodule;
use crate::guids::{
    CLSID_SENKEY_TIP, CLSID_SENKEY_TIP_STR, GUID_SENKEY_PROFILE, LANGID_VIETNAMESE,
    SENKEY_PROFILE_DESCRIPTION,
};

const TSF_CATEGORIES: &[GUID] = &[
    GUID_TFCAT_TIP_KEYBOARD,
    GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT,
    GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT,
    GUID_TFCAT_TIPCAP_UIELEMENTENABLED,
    GUID_TFCAT_TIPCAP_SECUREMODE,
];

fn to_wide_nul(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn to_wide_no_nul(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

fn current_dll_path() -> Result<String, HRESULT> {
    let mut buf = vec![0u16; 1024];
    let hmod: Option<HMODULE> = dll_hmodule();
    // SAFETY: `hmod` is a valid HMODULE saved during DllMain, and `buf` is mutable UTF-16 storage.
    let len = unsafe { GetModuleFileNameW(hmod, &mut buf) } as usize;
    if len == 0 || len >= buf.len() {
        return Err(windows_core::Error::from_win32().code());
    }
    let path = String::from_utf16_lossy(&buf[..len]);
    let normalized: PathBuf = PathBuf::from(path);
    Ok(normalized.to_string_lossy().into_owned())
}

fn set_reg_sz(root: HKEY, subkey: &str, name: Option<&str>, value: &str) -> Result<(), HRESULT> {
    let sub_w = to_wide_nul(subkey);
    let val_w = to_wide_nul(value);
    let bytes: &[u8] = {
        let ptr = val_w.as_ptr() as *const u8;
        let len = val_w.len() * 2;
        // SAFETY: `val_w` is an aligned `[u16]` slice valid for `len` bytes in this scope.
        unsafe { std::slice::from_raw_parts(ptr, len) }
    };

    let mut hkey = HKEY::default();
    // SAFETY: `sub_w` is NUL-terminated UTF-16 and `hkey` receives the opened/created key handle.
    let err = unsafe {
        RegCreateKeyExW(
            root,
            PCWSTR::from_raw(sub_w.as_ptr()),
            None,
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut hkey,
            None,
        )
    };
    if err != ERROR_SUCCESS {
        return Err(HRESULT::from_win32(err.0));
    }

    let name_w = name.map(to_wide_nul);
    let name_pcw = name_w
        .as_ref()
        .map_or_else(PCWSTR::null, |v| PCWSTR::from_raw(v.as_ptr()));
    // SAFETY: `hkey` is open and valid, `name_pcw` is NUL-terminated or null, `bytes` holds valid UTF-16 data.
    let set_err = unsafe { RegSetValueExW(hkey, name_pcw, None, REG_SZ, Some(bytes)) };
    // SAFETY: `hkey` was successfully opened by `RegCreateKeyExW`.
    unsafe {
        let _ = RegCloseKey(hkey);
    }
    if set_err != ERROR_SUCCESS {
        return Err(HRESULT::from_win32(set_err.0));
    }
    Ok(())
}

fn register_clsid_in_root(root: HKEY, dll_path: &str) -> Result<(), HRESULT> {
    let clsid_key = format!("Software\\Classes\\CLSID\\{CLSID_SENKEY_TIP_STR}");
    let inproc_key = format!("{clsid_key}\\InprocServer32");
    set_reg_sz(root, &clsid_key, None, SENKEY_PROFILE_DESCRIPTION)?;
    set_reg_sz(root, &inproc_key, None, dll_path)?;
    set_reg_sz(root, &inproc_key, Some("ThreadingModel"), "Apartment")?;
    Ok(())
}

pub fn register_server() -> Result<(), HRESULT> {
    let dll_path = current_dll_path()?;
    // Prefer machine-wide registration if elevated; fall back cleanly to HKCU per-user Classes.
    if register_clsid_in_root(HKEY_LOCAL_MACHINE, &dll_path).is_err() {
        register_clsid_in_root(HKEY_CURRENT_USER, &dll_path)?;
    }

    // SAFETY: COM apartment is initialized by regsvr32 / caller before calling DllRegisterServer.
    let profiles: ITfInputProcessorProfileMgr =
        unsafe { CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER) }
            .map_err(|e| e.code())?;

    let desc_w = to_wide_no_nul(SENKEY_PROFILE_DESCRIPTION);
    let icon_w = to_wide_no_nul(&dll_path);
    // SAFETY: All pointers/slices remain valid across the synchronous COM call.
    unsafe {
        profiles
            .RegisterProfile(
                &CLSID_SENKEY_TIP,
                LANGID_VIETNAMESE,
                &GUID_SENKEY_PROFILE,
                &desc_w,
                &icon_w,
                0,
                HKL::default(),
                0,
                true,
                0,
            )
            .map_err(|e| e.code())?;
    }

    // SAFETY: COM is active and CLSID_TF_CategoryMgr is standard in-process TSF class.
    let cats: ITfCategoryMgr =
        unsafe { CoCreateInstance(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER) }
            .map_err(|e| e.code())?;

    for cat in TSF_CATEGORIES {
        // SAFETY: `CLSID_SENKEY_TIP` and `cat` point to static valid GUID values.
        unsafe {
            cats.RegisterCategory(&CLSID_SENKEY_TIP, cat, &CLSID_SENKEY_TIP)
                .map_err(|e| e.code())?;
        }
    }

    Ok(())
}

pub fn unregister_server() -> Result<(), HRESULT> {
    // Best-effort unregister categories and profile even if one piece was already removed.
    // SAFETY: COM apartment is active when invoked via regsvr32 /u.
    let cats_res = unsafe {
        CoCreateInstance::<_, ITfCategoryMgr>(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER)
    };
    if let Ok(cats) = cats_res {
        for cat in TSF_CATEGORIES {
            // SAFETY: Pointers target static GUID structs.
            unsafe {
                let _ = cats.UnregisterCategory(&CLSID_SENKEY_TIP, cat, &CLSID_SENKEY_TIP);
            }
        }
    }

    // SAFETY: COM apartment is active when invoked via regsvr32 /u.
    let profiles_res = unsafe {
        CoCreateInstance::<_, ITfInputProcessorProfileMgr>(
            &CLSID_TF_InputProcessorProfiles,
            None,
            CLSCTX_INPROC_SERVER,
        )
    };
    if let Ok(profiles) = profiles_res {
        // SAFETY: Valid pointers to static CLSID and profile GUIDs.
        unsafe {
            let _ = profiles.UnregisterProfile(
                &CLSID_SENKEY_TIP,
                LANGID_VIETNAMESE,
                &GUID_SENKEY_PROFILE,
                0,
            );
        }
    }

    let clsid_key = to_wide_nul(&format!("Software\\Classes\\CLSID\\{CLSID_SENKEY_TIP_STR}"));
    // SAFETY: `clsid_key` is a valid NUL-terminated UTF-16 registry subkey path.
    unsafe {
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, PCWSTR::from_raw(clsid_key.as_ptr()));
        let _ = RegDeleteTreeW(HKEY_LOCAL_MACHINE, PCWSTR::from_raw(clsid_key.as_ptr()));
    }

    Ok(())
}
