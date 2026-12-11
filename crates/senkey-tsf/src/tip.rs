// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Core TSF Text Input Processor (`ITfTextInputProcessorEx`, `ITfKeyEventSink`,
//! `ITfThreadMgrEventSink`, `ITfCompositionSink`).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use windows::Win32::Foundation::{E_INVALIDARG, LPARAM, MAX_PATH, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, GetKeyboardState, ToUnicode, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::TextServices::{
    ITfComposition, ITfCompositionSink, ITfCompositionSink_Impl, ITfContext, ITfDocumentMgr,
    ITfEditSession, ITfKeyEventSink, ITfKeyEventSink_Impl, ITfKeystrokeMgr, ITfLangBarItem,
    ITfLangBarItemButton, ITfLangBarItemMgr, ITfSource, ITfTextInputProcessorEx,
    ITfTextInputProcessorEx_Impl, ITfTextInputProcessor_Impl, ITfThreadMgr, ITfThreadMgrEventSink,
    ITfThreadMgrEventSink_Impl, TF_ES_READWRITE, TF_ES_SYNC, TF_INVALID_EDIT_COOKIE,
    TS_SD_READONLY,
};
use windows_core::{implement, ComObject, IUnknownImpl, Interface, Ref, Result, BOOL};

use senkey_gaming::{ModifierState, TextInputContext};
use senkey_settings::config::SenKeyConfig;
use senkey_settings::ipc::{send_named_pipe_request, IpcRequest};

use crate::edit_session::{SenKeyEditSession, SharedCompositionSlot};
use crate::factory::dll_dec_ref;
use crate::langbar::SenKeyLangBarButton;
use crate::session::{KeyDisposition, KeyInputEvent, TsfSessionController};

#[implement(
    ITfTextInputProcessorEx,
    ITfKeyEventSink,
    ITfThreadMgrEventSink,
    ITfCompositionSink
)]
#[derive(Debug)]
pub struct SenKeyTextService {
    thread_mgr: RefCell<Option<ITfThreadMgr>>,
    client_id: RefCell<u32>,
    thread_mgr_sink_cookie: RefCell<u32>,
    langbar_btn: RefCell<Option<ComObject<SenKeyLangBarButton>>>,
    controller: Arc<Mutex<TsfSessionController>>,
    compositions: RefCell<HashMap<usize, SharedCompositionSlot>>,
    toggle_hotkey_shift_down: Cell<bool>,
}

impl Drop for SenKeyTextService {
    fn drop(&mut self) {
        dll_dec_ref();
    }
}

impl SenKeyTextService {
    pub fn new() -> Self {
        let cfg =
            SenKeyConfig::load_or_default(&SenKeyConfig::default_config_path()).unwrap_or_default();
        Self {
            thread_mgr: RefCell::new(None),
            client_id: RefCell::new(TF_INVALID_EDIT_COOKIE),
            thread_mgr_sink_cookie: RefCell::new(TF_INVALID_EDIT_COOKIE),
            langbar_btn: RefCell::new(None),
            controller: Arc::new(Mutex::new(TsfSessionController::new(cfg))),
            compositions: RefCell::new(HashMap::new()),
            toggle_hotkey_shift_down: Cell::new(false),
        }
    }

    fn current_process_exe() -> String {
        let mut buf = [0u16; MAX_PATH as usize];
        // SAFETY: Passing `None` queries the host process executable path into stack buffer `buf`.
        let len = unsafe { GetModuleFileNameW(None, &mut buf) } as usize;
        if len == 0 || len >= buf.len() {
            return String::new();
        }
        String::from_utf16_lossy(&buf[..len])
    }

    fn context_key(pic: &ITfContext) -> usize {
        pic.as_raw() as usize
    }

    fn get_or_init_comp_slot(&self, ctx_key: usize) -> SharedCompositionSlot {
        let mut map = self.compositions.borrow_mut();
        map.entry(ctx_key)
            .or_insert_with(|| Rc::new(RefCell::new(None)))
            .clone()
    }

    fn detect_context_type(pic: &ITfContext) -> TextInputContext {
        // SAFETY: `pic` is an active TSF `ITfContext` on the calling STA thread.
        unsafe {
            match pic.GetStatus() {
                Ok(status) => {
                    if (status.dwDynamicFlags & TS_SD_READONLY) != 0 {
                        TextInputContext::Gameplay
                    } else {
                        TextInputContext::EditableIme
                    }
                }
                Err(_) => TextInputContext::Unknown,
            }
        }
    }

    fn build_key_event(wparam: WPARAM, lparam: LPARAM, pic: &ITfContext) -> KeyInputEvent {
        let vk = (wparam.0 & 0xFFFF) as u16;
        let is_repeat = (lparam.0 & (1 << 30)) != 0;

        // SAFETY: `GetKeyState` reads thread-local async key status synchronously.
        let (shift, ctrl, alt, win) = unsafe {
            (
                (GetKeyState(i32::from(VK_SHIFT.0)) as u16 & 0x8000) != 0,
                (GetKeyState(i32::from(VK_CONTROL.0)) as u16 & 0x8000) != 0,
                (GetKeyState(i32::from(VK_MENU.0)) as u16 & 0x8000) != 0,
                ((GetKeyState(i32::from(VK_LWIN.0)) as u16 & 0x8000) != 0)
                    || ((GetKeyState(i32::from(VK_RWIN.0)) as u16 & 0x8000) != 0),
            )
        };
        // SAFETY: `VK_CAPITAL` low bit indicates active CapsLock toggle state.
        let caps_lock = unsafe { (GetKeyState(0x14) & 0x0001) != 0 };

        let unicode_char = if ctrl || alt || win {
            None
        } else {
            let mut key_state = [0u8; 256];
            let mut out_utf16 = [0u16; 4];
            let scan_code = ((lparam.0 >> 16) & 0xFF) as u32;
            // SAFETY: `key_state` and `out_utf16` are fixed-size stack buffers matching Win32 signature.
            let translated = unsafe {
                if GetKeyboardState(&mut key_state).is_ok() {
                    // Preserve `wflags = 0` so ToUnicode translates dead/ASCII keys without shifting thread layout.
                    ToUnicode(
                        u32::from(vk),
                        scan_code,
                        Some(&key_state),
                        &mut out_utf16,
                        0,
                    )
                } else {
                    0
                }
            };
            if translated == 1 {
                char::from_u32(u32::from(out_utf16[0]))
            } else {
                None
            }
        };

        KeyInputEvent {
            vk,
            unicode_char,
            is_repeat,
            modifiers: ModifierState {
                shift,
                ctrl,
                alt,
                win,
            },
            caps_lock,
            context: Self::detect_context_type(pic),
        }
    }
}

impl SenKeyTextService_Impl {
    fn refresh_saved_config(&self) {
        if let Ok(config) = SenKeyConfig::load_or_default(&SenKeyConfig::default_config_path()) {
            if let Ok(mut controller) = self.controller.lock() {
                controller.reload_config(config);
            }
        }
    }

    fn activate_internal(&self, ptim: Ref<'_, ITfThreadMgr>, tid: u32) -> Result<()> {
        let mgr = ptim
            .as_ref()
            .ok_or_else(|| windows_core::Error::from_hresult(E_INVALIDARG))?
            .clone();

        *self.thread_mgr.borrow_mut() = Some(mgr.clone());
        *self.client_id.borrow_mut() = tid;
        self.refresh_saved_config();

        let proc_path = SenKeyTextService::current_process_exe();
        if let Ok(mut guard) = self.controller.lock() {
            guard.on_focus_changed(&proc_path, 0);
        }

        // Advise ITfThreadMgrEventSink via ITfSource.
        let source: ITfSource = mgr.cast()?;
        let tm_sink: ITfThreadMgrEventSink = self.to_interface();
        // SAFETY: `self` implements `ITfThreadMgrEventSink`; cookie is saved for `Deactivate`.
        let tm_cookie = unsafe { source.AdviseSink(&ITfThreadMgrEventSink::IID, &tm_sink)? };
        *self.thread_mgr_sink_cookie.borrow_mut() = tm_cookie;

        // Advise ITfKeyEventSink via ITfKeystrokeMgr.
        let keymgr: ITfKeystrokeMgr = mgr.cast()?;
        let key_sink: ITfKeyEventSink = self.to_interface();
        // SAFETY: `tid` is the active TSF client ID and `key_sink` is implemented by `self`.
        unsafe {
            keymgr.AdviseKeyEventSink(tid, &key_sink, true)?;
        }

        // Register language bar button (`VIE`/`ENG`) if available in host process.
        if let Ok(lb_mgr) = mgr.cast::<ITfLangBarItemMgr>() {
            let btn = ComObject::new(SenKeyLangBarButton::new(Arc::clone(&self.controller)));
            let btn_iface: ITfLangBarItemButton = btn.to_interface();
            let item: ITfLangBarItem = (*btn_iface).clone();
            // SAFETY: `item` is a valid COM object implementing `ITfLangBarItemButton`.
            unsafe {
                if lb_mgr.AddItem(&item).is_ok() {
                    *self.langbar_btn.borrow_mut() = Some(btn);
                }
            }
        }

        Ok(())
    }
}

impl ITfTextInputProcessor_Impl for SenKeyTextService_Impl {
    fn Activate(&self, ptim: Ref<'_, ITfThreadMgr>, tid: u32) -> Result<()> {
        self.activate_internal(ptim, tid)
    }

    fn Deactivate(&self) -> Result<()> {
        let tid = *self.client_id.borrow();
        let tm_cookie = *self.thread_mgr_sink_cookie.borrow();
        let mgr_opt = self.thread_mgr.borrow_mut().take();
        let btn_opt = self.langbar_btn.borrow_mut().take();

        if let Some(mgr) = mgr_opt {
            if tm_cookie != TF_INVALID_EDIT_COOKIE {
                if let Ok(source) = mgr.cast::<ITfSource>() {
                    // SAFETY: `tm_cookie` came from `AdviseSink` in `activate_internal`.
                    unsafe {
                        let _ = source.UnadviseSink(tm_cookie);
                    }
                }
            }
            if tid != TF_INVALID_EDIT_COOKIE {
                if let Ok(keymgr) = mgr.cast::<ITfKeystrokeMgr>() {
                    // SAFETY: `tid` was advised during `activate_internal`.
                    unsafe {
                        let _ = keymgr.UnadviseKeyEventSink(tid);
                    }
                }
            }
            if let Some(btn) = btn_opt {
                if let Ok(lb_mgr) = mgr.cast::<ITfLangBarItemMgr>() {
                    let btn_iface: ITfLangBarItemButton = btn.to_interface();
                    let item: ITfLangBarItem = (*btn_iface).clone();
                    // SAFETY: `item` was added to `lb_mgr` in `activate_internal`.
                    unsafe {
                        let _ = lb_mgr.RemoveItem(&item);
                    }
                }
            }
        }

        self.compositions.borrow_mut().clear();
        *self.client_id.borrow_mut() = TF_INVALID_EDIT_COOKIE;
        *self.thread_mgr_sink_cookie.borrow_mut() = TF_INVALID_EDIT_COOKIE;
        Ok(())
    }
}

impl ITfTextInputProcessorEx_Impl for SenKeyTextService_Impl {
    fn ActivateEx(&self, ptim: Ref<'_, ITfThreadMgr>, tid: u32, _dwflags: u32) -> Result<()> {
        self.activate_internal(ptim, tid)
    }
}

impl ITfKeyEventSink_Impl for SenKeyTextService_Impl {
    fn OnSetFocus(&self, fforeground: BOOL) -> Result<()> {
        if fforeground.as_bool() {
            self.refresh_saved_config();
            if let Some(btn) = self.langbar_btn.borrow().as_ref() {
                btn.notify_mode_changed();
            }
        }
        Ok(())
    }

    fn OnTestKeyDown(
        &self,
        pic: Ref<'_, ITfContext>,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> Result<BOOL> {
        let Some(ctx) = pic.as_ref() else {
            return Ok(false.into());
        };
        let ev = SenKeyTextService::build_key_event(wparam, lparam, ctx);
        // The configured Ctrl+Shift shortcut is handled by SenKey's UniKey-derived
        // TSF service so it works in the focused application without switching to
        // Microsoft's built-in Vietnamese IME.
        if ev.modifiers.ctrl
            && ev.modifiers.shift
            && !ev.modifiers.alt
            && !ev.modifiers.win
            && !ev.is_repeat
            && matches!(
                ev.vk,
                crate::session::VK_SHIFT | crate::session::VK_LSHIFT | crate::session::VK_RSHIFT
            )
            && self
                .controller
                .lock()
                .map(|controller| !controller.config().hotkeys.disable_all_hotkeys)
                .unwrap_or(false)
        {
            self.toggle_hotkey_shift_down.set(true);
            return Ok(true.into());
        }
        if !ev.modifiers.ctrl && !ev.modifiers.alt && !ev.modifiers.win {
            if let Ok(ctrl) = self.controller.lock() {
                if ctrl.viet_enabled()
                    && ev.context != TextInputContext::Gameplay
                    && ev.vk != crate::session::VK_SHIFT
                {
                    if ev.vk == crate::session::VK_BACK {
                        let has_comp = !ctrl
                            .active_composition(SenKeyTextService::context_key(ctx))
                            .is_empty();
                        return Ok(has_comp.into());
                    }
                    if ev.unicode_char.is_some() && !ev.is_repeat {
                        return Ok(true.into());
                    }
                }
            }
        }
        Ok(false.into())
    }

    fn OnTestKeyUp(
        &self,
        _pic: Ref<'_, ITfContext>,
        wparam: WPARAM,
        _lparam: LPARAM,
    ) -> Result<BOOL> {
        let vk = (wparam.0 & 0xFFFF) as u16;
        Ok((self.toggle_hotkey_shift_down.get()
            && matches!(
                vk,
                crate::session::VK_SHIFT | crate::session::VK_LSHIFT | crate::session::VK_RSHIFT
            ))
        .into())
    }

    fn OnKeyDown(&self, pic: Ref<'_, ITfContext>, wparam: WPARAM, lparam: LPARAM) -> Result<BOOL> {
        let Some(ctx) = pic.as_ref() else {
            return Ok(false.into());
        };
        let ctx_key = SenKeyTextService::context_key(ctx);
        let ev = SenKeyTextService::build_key_event(wparam, lparam, ctx);

        if ev.modifiers.ctrl
            && ev.modifiers.shift
            && !ev.modifiers.alt
            && !ev.modifiers.win
            && !ev.is_repeat
            && matches!(
                ev.vk,
                crate::session::VK_SHIFT | crate::session::VK_LSHIFT | crate::session::VK_RSHIFT
            )
        {
            let mut changed_mode = None;
            if let Ok(mut controller) = self.controller.lock() {
                if !controller.config().hotkeys.disable_all_hotkeys {
                    let enabled = controller.toggle_viet_enabled();
                    let mut config = controller.config().clone();
                    config.input.viet_enabled_by_default = enabled;
                    if config.system.remember_per_app_state {
                        if let Some(mut preference) = config
                            .get_per_app_preference(controller.current_process())
                            .cloned()
                        {
                            preference.viet_mode = enabled;
                            config.set_per_app_preference(preference);
                        }
                    }
                    if config
                        .save_atomic(&SenKeyConfig::default_config_path())
                        .is_ok()
                    {
                        controller.reload_config(config);
                    }
                    changed_mode = Some(enabled);
                }
            }
            if let Some(enabled) = changed_mode {
                let _ = send_named_pipe_request(&IpcRequest::SetVietMode { enabled });
                if let Some(btn) = self.langbar_btn.borrow().as_ref() {
                    btn.notify_mode_changed();
                }
                return Ok(true.into());
            }
        }

        let disp = {
            let Ok(mut guard) = self.controller.lock() else {
                return Ok(false.into());
            };
            guard.handle_key_down(ctx_key, ev)
        };

        let eat = disp.should_eat_key();
        if let KeyDisposition::Apply(action) = disp {
            let tid = *self.client_id.borrow();
            if tid != TF_INVALID_EDIT_COOKIE {
                let comp_slot = self.get_or_init_comp_slot(ctx_key);
                let comp_sink: ITfCompositionSink = self.to_interface();
                let edit_session: ITfEditSession =
                    SenKeyEditSession::new(ctx.clone(), comp_sink, comp_slot, action).into();
                // SAFETY: Requesting synchronous read-write edit session on active context `ctx`.
                unsafe {
                    let _ =
                        ctx.RequestEditSession(tid, &edit_session, TF_ES_SYNC | TF_ES_READWRITE);
                }
            }
        }

        Ok(eat.into())
    }

    fn OnKeyUp(&self, _pic: Ref<'_, ITfContext>, wparam: WPARAM, _lparam: LPARAM) -> Result<BOOL> {
        let vk = (wparam.0 & 0xFFFF) as u16;
        let eat_toggle_shift_up = self.toggle_hotkey_shift_down.get()
            && matches!(
                vk,
                crate::session::VK_SHIFT | crate::session::VK_LSHIFT | crate::session::VK_RSHIFT
            );
        if eat_toggle_shift_up {
            self.toggle_hotkey_shift_down.set(false);
        }
        if let Ok(mut guard) = self.controller.lock() {
            guard.on_key_up(vk);
        }
        Ok(eat_toggle_shift_up.into())
    }

    fn OnPreservedKey(
        &self,
        _pic: Ref<'_, ITfContext>,
        _rguid: *const windows_core::GUID,
    ) -> Result<BOOL> {
        Ok(false.into())
    }
}

impl ITfThreadMgrEventSink_Impl for SenKeyTextService_Impl {
    fn OnInitDocumentMgr(&self, _pdim: Ref<'_, ITfDocumentMgr>) -> Result<()> {
        Ok(())
    }

    fn OnUninitDocumentMgr(&self, _pdim: Ref<'_, ITfDocumentMgr>) -> Result<()> {
        Ok(())
    }

    fn OnSetFocus(
        &self,
        pdimfocus: Ref<'_, ITfDocumentMgr>,
        _pdimprevfocus: Ref<'_, ITfDocumentMgr>,
    ) -> Result<()> {
        let ctx_key = pdimfocus
            .as_ref()
            .and_then(|dm| {
                // SAFETY: `dm` is a valid `ITfDocumentMgr` on the STA thread.
                unsafe { dm.GetTop().ok() }
            })
            .map_or(0usize, |c| SenKeyTextService::context_key(&c));
        let proc_path = SenKeyTextService::current_process_exe();
        if let Ok(mut guard) = self.controller.lock() {
            guard.on_focus_changed(&proc_path, ctx_key);
        }
        if let Some(btn) = self.langbar_btn.borrow().as_ref() {
            btn.notify_mode_changed();
        }
        Ok(())
    }

    fn OnPushContext(&self, _pic: Ref<'_, ITfContext>) -> Result<()> {
        Ok(())
    }

    fn OnPopContext(&self, pic: Ref<'_, ITfContext>) -> Result<()> {
        if let Some(ctx) = pic.as_ref() {
            let key = SenKeyTextService::context_key(ctx);
            self.compositions.borrow_mut().remove(&key);
            if let Ok(mut guard) = self.controller.lock() {
                guard.remove_context(key);
            }
        }
        Ok(())
    }
}

impl ITfCompositionSink_Impl for SenKeyTextService_Impl {
    fn OnCompositionTerminated(
        &self,
        _ecwrite: u32,
        pcomposition: Ref<'_, ITfComposition>,
    ) -> Result<()> {
        if let Some(ended) = pcomposition.as_ref() {
            let ended_raw = ended.as_raw();
            let mut matched_key = None;
            for (&ctx_key, slot) in self.compositions.borrow().iter() {
                if let Some(active) = slot.borrow().as_ref() {
                    if active.as_raw() == ended_raw {
                        matched_key = Some(ctx_key);
                        break;
                    }
                }
            }
            if let Some(key) = matched_key {
                if let Some(slot) = self.compositions.borrow().get(&key) {
                    *slot.borrow_mut() = None;
                }
                if let Ok(mut guard) = self.controller.lock() {
                    guard.on_composition_terminated(key);
                }
            }
        }
        Ok(())
    }
}
