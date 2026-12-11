// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Windows Text Services Framework (TSF) COM in-process DLL for SenKey.
//! Zero WinUI / XAML / WebView dependencies are permitted in this crate.

pub mod guids;
pub mod session;

#[cfg(windows)]
mod edit_session;
#[cfg(windows)]
mod factory;
#[cfg(windows)]
mod langbar;
#[cfg(windows)]
mod register;
#[cfg(windows)]
mod tip;

#[cfg(windows)]
mod win_exports {
    use core::ffi::c_void;
    use std::panic::catch_unwind;

    use windows::Win32::Foundation::{
        CLASS_E_CLASSNOTAVAILABLE, E_FAIL, E_POINTER, HMODULE, S_FALSE, S_OK,
    };
    use windows::Win32::System::Com::IClassFactory;
    use windows::Win32::System::LibraryLoader::DisableThreadLibraryCalls;
    use windows_core::{ComObject, Interface, BOOL, GUID, HRESULT};

    use crate::factory::{dll_can_unload, set_dll_hmodule, SenKeyClassFactory};
    use crate::guids::CLSID_SENKEY_TIP;
    use crate::register::{register_server, unregister_server};

    const DLL_PROCESS_ATTACH: u32 = 1;

    /// # Safety
    /// Standard Windows DLL entry point called by the OS loader.
    #[no_mangle]
    pub unsafe extern "system" fn DllMain(
        hinst_dll: HMODULE,
        fdw_reason: u32,
        _lpv_reserved: *mut c_void,
    ) -> BOOL {
        let res = catch_unwind(|| {
            if fdw_reason == DLL_PROCESS_ATTACH {
                set_dll_hmodule(hinst_dll);
                // SAFETY: `hinst_dll` is the valid module handle provided by Windows on attach.
                unsafe {
                    let _ = DisableThreadLibraryCalls(hinst_dll);
                }
            }
            true
        });
        res.unwrap_or(false).into()
    }

    /// # Safety
    /// Standard COM server factory lookup; `rclsid` and `riid` must point to valid GUIDs and `ppv` must be writable.
    #[no_mangle]
    pub unsafe extern "system" fn DllGetClassObject(
        rclsid: *const GUID,
        riid: *const GUID,
        ppv: *mut *mut c_void,
    ) -> HRESULT {
        let res = catch_unwind(|| {
            if rclsid.is_null() || riid.is_null() || ppv.is_null() {
                return E_POINTER;
            }
            // SAFETY: Non-null pointers checked immediately above.
            unsafe {
                *ppv = core::ptr::null_mut();
                if *rclsid != CLSID_SENKEY_TIP {
                    return CLASS_E_CLASSNOTAVAILABLE;
                }
                let factory: IClassFactory =
                    ComObject::new(SenKeyClassFactory::new()).into_interface();
                factory.query(riid, ppv)
            }
        });
        res.unwrap_or(E_FAIL)
    }

    /// # Safety
    /// Standard COM DLL unload query.
    #[no_mangle]
    pub unsafe extern "system" fn DllCanUnloadNow() -> HRESULT {
        let res = catch_unwind(|| if dll_can_unload() { S_OK } else { S_FALSE });
        res.unwrap_or(S_FALSE)
    }

    /// # Safety
    /// Standard COM self-registration hook called by `regsvr32 senkey_tsf.dll`.
    #[no_mangle]
    pub unsafe extern "system" fn DllRegisterServer() -> HRESULT {
        let res = catch_unwind(|| match register_server() {
            Ok(()) => S_OK,
            Err(hr) => hr,
        });
        res.unwrap_or(E_FAIL)
    }

    /// # Safety
    /// Standard COM self-unregistration hook called by `regsvr32 /u senkey_tsf.dll`.
    #[no_mangle]
    pub unsafe extern "system" fn DllUnregisterServer() -> HRESULT {
        let res = catch_unwind(|| match unregister_server() {
            Ok(()) => S_OK,
            Err(hr) => hr,
        });
        res.unwrap_or(E_FAIL)
    }
}

#[cfg(windows)]
pub use win_exports::*;
