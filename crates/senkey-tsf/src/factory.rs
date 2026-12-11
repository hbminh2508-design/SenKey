// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! COM `IClassFactory` and DLL lifetime / module handle tracking.

use std::sync::atomic::{AtomicIsize, AtomicUsize, Ordering};

use windows::Win32::Foundation::{CLASS_E_NOAGGREGATION, E_POINTER, HMODULE};
use windows::Win32::System::Com::{IClassFactory, IClassFactory_Impl};
use windows_core::{implement, ComObject, IUnknown, Interface, Ref, Result, BOOL};

use crate::tip::SenKeyTextService;

static DLL_REF_COUNT: AtomicUsize = AtomicUsize::new(0);
static DLL_INSTANCE: AtomicIsize = AtomicIsize::new(0);

pub fn set_dll_hmodule(hmod: HMODULE) {
    DLL_INSTANCE.store(hmod.0 as isize, Ordering::Release);
}

pub fn dll_hmodule() -> Option<HMODULE> {
    let raw = DLL_INSTANCE.load(Ordering::Acquire);
    if raw == 0 {
        None
    } else {
        Some(HMODULE(raw as *mut core::ffi::c_void))
    }
}

pub fn dll_inc_ref() {
    DLL_REF_COUNT.fetch_add(1, Ordering::Relaxed);
}

pub fn dll_dec_ref() {
    DLL_REF_COUNT.fetch_sub(1, Ordering::Relaxed);
}

pub fn dll_can_unload() -> bool {
    DLL_REF_COUNT.load(Ordering::Acquire) == 0
}

#[implement(IClassFactory)]
#[derive(Debug)]
pub struct SenKeyClassFactory;

impl SenKeyClassFactory {
    pub fn new() -> Self {
        dll_inc_ref();
        Self
    }
}

impl Drop for SenKeyClassFactory {
    fn drop(&mut self) {
        dll_dec_ref();
    }
}

impl IClassFactory_Impl for SenKeyClassFactory_Impl {
    fn CreateInstance(
        &self,
        punkouter: Ref<'_, IUnknown>,
        riid: *const windows_core::GUID,
        ppvobject: *mut *mut core::ffi::c_void,
    ) -> Result<()> {
        if ppvobject.is_null() || riid.is_null() {
            return Err(windows_core::Error::from_hresult(E_POINTER));
        }
        // SAFETY: `ppvobject` was verified non-null immediately above.
        unsafe {
            *ppvobject = core::ptr::null_mut();
        }
        if punkouter.is_some() {
            return Err(windows_core::Error::from_hresult(CLASS_E_NOAGGREGATION));
        }

        dll_inc_ref();
        let tip: IUnknown = ComObject::new(SenKeyTextService::new()).into_interface();
        // SAFETY: `riid` and `ppvobject` were verified non-null above; `tip` is a live COM object.
        unsafe { tip.query(riid, ppvobject).ok() }
    }

    fn LockServer(&self, flock: BOOL) -> Result<()> {
        if flock.as_bool() {
            dll_inc_ref();
        } else {
            dll_dec_ref();
        }
        Ok(())
    }
}
