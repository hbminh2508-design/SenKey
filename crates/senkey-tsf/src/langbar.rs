// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Windows 11 TSF Language Bar / System Tray indicator button (`VIE` / `ENG`).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use windows::Win32::Foundation::{E_INVALIDARG, E_POINTER, POINT, RECT};
use windows::Win32::UI::TextServices::{
    ITfLangBarItemButton, ITfLangBarItemButton_Impl, ITfLangBarItemSink, ITfLangBarItem_Impl,
    ITfMenu, ITfSource, ITfSource_Impl, TfLBIClick, TF_LANGBARITEMINFO, TF_LBI_ICON, TF_LBI_STATUS,
    TF_LBI_STYLE_BTN_BUTTON, TF_LBI_STYLE_SHOWNINTRAY, TF_LBI_TEXT, TF_LBI_TOOLTIP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconFromResourceEx, GetSystemMetrics, HICON, LR_DEFAULTCOLOR, SM_CXSMICON, SM_CYSMICON,
};
use windows_core::{implement, Interface, Ref, Result, BOOL, BSTR, GUID};

use crate::guids::{CLSID_SENKEY_TIP, GUID_SENKEY_LANGBAR_ITEM};
use crate::session::TsfSessionController;

static TRAY_VIE_PNG: &[u8] = include_bytes!("../../../assets/tray-vie.png");
static TRAY_ENG_PNG: &[u8] = include_bytes!("../../../assets/tray-eng.png");

#[implement(ITfLangBarItemButton, ITfSource)]
#[derive(Debug)]
pub struct SenKeyLangBarButton {
    controller: Arc<Mutex<TsfSessionController>>,
    sinks: RefCell<BTreeMap<u32, ITfLangBarItemSink>>,
    next_cookie: RefCell<u32>,
}

impl SenKeyLangBarButton {
    pub fn new(controller: Arc<Mutex<TsfSessionController>>) -> Self {
        Self {
            controller,
            sinks: RefCell::new(BTreeMap::new()),
            next_cookie: RefCell::new(1),
        }
    }

    pub fn notify_mode_changed(&self) {
        let sinks: Vec<ITfLangBarItemSink> = self.sinks.borrow().values().cloned().collect();
        for sink in sinks {
            // SAFETY: Each sink was registered via `ITfSource::AdviseSink` as `ITfLangBarItemSink`.
            unsafe {
                let _ = sink.OnUpdate(TF_LBI_ICON | TF_LBI_TEXT | TF_LBI_TOOLTIP | TF_LBI_STATUS);
            }
        }
    }

    fn is_viet(&self) -> bool {
        self.controller
            .lock()
            .map(|c| c.viet_enabled())
            .unwrap_or(true)
    }
}

impl ITfLangBarItem_Impl for SenKeyLangBarButton_Impl {
    fn GetInfo(&self, pinfo: *mut TF_LANGBARITEMINFO) -> Result<()> {
        if pinfo.is_null() {
            return Err(windows_core::Error::from_hresult(E_POINTER));
        }
        let mut info = TF_LANGBARITEMINFO {
            clsidService: CLSID_SENKEY_TIP,
            guidItem: GUID_SENKEY_LANGBAR_ITEM,
            dwStyle: TF_LBI_STYLE_BTN_BUTTON | TF_LBI_STYLE_SHOWNINTRAY,
            ulSort: 0,
            szDescription: [0u16; 32],
        };
        let desc: Vec<u16> = "SenKey Input Mode".encode_utf16().collect();
        let copy_len = desc.len().min(info.szDescription.len() - 1);
        info.szDescription[..copy_len].copy_from_slice(&desc[..copy_len]);
        // SAFETY: Caller checked `pinfo` non-null; `TF_LANGBARITEMINFO` is valid writable out-param.
        unsafe {
            pinfo.write(info);
        }
        Ok(())
    }

    fn GetStatus(&self) -> Result<u32> {
        Ok(0)
    }

    fn Show(&self, _fshow: BOOL) -> Result<()> {
        Ok(())
    }

    fn GetTooltipString(&self) -> Result<BSTR> {
        if self.is_viet() {
            Ok(BSTR::from("SenKey: Vietnamese (VIE)"))
        } else {
            Ok(BSTR::from("SenKey: English (ENG)"))
        }
    }
}

impl ITfLangBarItemButton_Impl for SenKeyLangBarButton_Impl {
    fn OnClick(&self, _click: TfLBIClick, _pt: &POINT, _prcarea: *const RECT) -> Result<()> {
        if let Ok(mut guard) = self.controller.lock() {
            guard.toggle_viet_enabled();
        }
        self.notify_mode_changed();
        Ok(())
    }

    fn InitMenu(&self, _pmenu: Ref<'_, ITfMenu>) -> Result<()> {
        Ok(())
    }

    fn OnMenuSelect(&self, _wid: u32) -> Result<()> {
        Ok(())
    }

    fn GetIcon(&self) -> Result<HICON> {
        let png = if self.is_viet() {
            TRAY_VIE_PNG
        } else {
            TRAY_ENG_PNG
        };
        // SAFETY: Standard Win32 small-icon dimension metrics query.
        let (cx, cy) = unsafe {
            let w = GetSystemMetrics(SM_CXSMICON);
            let h = GetSystemMetrics(SM_CYSMICON);
            (if w > 0 { w } else { 16 }, if h > 0 { h } else { 16 })
        };
        // SAFETY: Static valid PNG image slice returns fresh non-shared HICON owned by TSF caller.
        unsafe { CreateIconFromResourceEx(png, true, 0x0003_0000, cx, cy, LR_DEFAULTCOLOR) }
    }

    fn GetText(&self) -> Result<BSTR> {
        if self.is_viet() {
            Ok(BSTR::from("VIE"))
        } else {
            Ok(BSTR::from("ENG"))
        }
    }
}

impl ITfSource_Impl for SenKeyLangBarButton_Impl {
    fn AdviseSink(&self, riid: *const GUID, punk: Ref<'_, windows_core::IUnknown>) -> Result<u32> {
        if riid.is_null() {
            return Err(windows_core::Error::from_hresult(E_INVALIDARG));
        }
        // SAFETY: Null pointer checked immediately above.
        let iid = unsafe { *riid };
        if iid != ITfLangBarItemSink::IID {
            return Err(windows_core::Error::from_hresult(E_INVALIDARG));
        }
        let unk = punk
            .as_ref()
            .ok_or_else(|| windows_core::Error::from_hresult(E_INVALIDARG))?;
        let sink: ITfLangBarItemSink = unk.cast()?;

        let mut cookie_ref = self.next_cookie.borrow_mut();
        let cookie = *cookie_ref;
        *cookie_ref = cookie.wrapping_add(1).max(1);
        self.sinks.borrow_mut().insert(cookie, sink);
        Ok(cookie)
    }

    fn UnadviseSink(&self, dwcookie: u32) -> Result<()> {
        self.sinks.borrow_mut().remove(&dwcookie);
        Ok(())
    }
}
