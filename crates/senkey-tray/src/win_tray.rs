// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Windows 11 system tray (`Shell_NotifyIconW`), global hotkey (`RegisterHotKey`),
//! single-instance Mutex, and Named Pipe IPC server (`\\.\pipe\SenKey.Control.v1`).

use std::fs::File;
use std::os::windows::io::{FromRawHandle, RawHandle};
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};

use windows::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HINSTANCE, HWND, LPARAM, LRESULT, POINT,
    WPARAM,
};
use windows::Win32::Storage::FileSystem::PIPE_ACCESS_DUPLEX;
use windows::Win32::System::LibraryLoader::{
    GetModuleFileNameW, GetModuleHandleW, SetDefaultDllDirectories, LOAD_LIBRARY_SEARCH_SYSTEM32,
};
use windows::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, PIPE_READMODE_BYTE, PIPE_TYPE_BYTE,
    PIPE_WAIT,
};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_SHIFT,
};
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    DispatchMessageW, GetCursorPos, GetMessageW, LoadIconW, PostMessageW, PostQuitMessage,
    RegisterClassExW, SetForegroundWindow, TrackPopupMenu, TranslateMessage, CW_USEDEFAULT,
    IDI_APPLICATION, MF_CHECKED, MF_SEPARATOR, MF_STRING, MF_UNCHECKED, MSG, TPM_BOTTOMALIGN,
    TPM_LEFTALIGN, WM_APP, WM_COMMAND, WM_DESTROY, WM_HOTKEY, WM_LBUTTONUP, WM_RBUTTONUP,
    WNDCLASSEXW, WS_OVERLAPPEDWINDOW,
};
use windows_core::PCWSTR;

use senkey_settings::config::InputMethodConfig;
use senkey_settings::ipc::{read_frame, write_frame, IpcRequest, PIPE_NAME};

use crate::state::TrayRuntimeState;

const WM_TRAY_CALLBACK: u32 = WM_APP + 1;
const WM_SYNC_TRAY_STATE: u32 = WM_APP + 2;
const HOTKEY_TOGGLE_ID: i32 = 1;

const IDM_TOGGLE_MODE: usize = 1001;
const IDM_IM_TELEX: usize = 1002;
const IDM_IM_VNI: usize = 1003;
const IDM_IM_SIMPLE_TELEX: usize = 1004;
const IDM_OPEN_SETTINGS: usize = 1005;
const IDM_RELOAD_CONFIG: usize = 1006;
const IDM_EXIT: usize = 1007;

fn to_wide_nul(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn fill_tip(buf: &mut [u16; 128], text: &str) {
    buf.fill(0);
    let encoded: Vec<u16> = text.encode_utf16().collect();
    let count = encoded.len().min(buf.len() - 1);
    buf[..count].copy_from_slice(&encoded[..count]);
}

struct WindowUserData {
    state: Arc<Mutex<TrayRuntimeState>>,
}

unsafe fn get_state_arc(hwnd: HWND) -> Option<Arc<Mutex<TrayRuntimeState>>> {
    // SAFETY: Caller passes a valid tray HWND managed by `win_tray::run`.
    let raw = unsafe {
        windows::Win32::UI::WindowsAndMessaging::GetWindowLongPtrW(
            hwnd,
            windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA,
        )
    };
    if raw == 0 {
        None
    } else {
        // SAFETY: `raw` is a leaked WindowUserData pointer valid until `WM_DESTROY`.
        unsafe {
            let ptr = raw as *const WindowUserData;
            Some(Arc::clone(&(*ptr).state))
        }
    }
}

fn update_tray_icon(hwnd: HWND, state: &TrayRuntimeState, add: bool) {
    let mut nid = NOTIFYICONDATAW {
        cbSize: core::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        uFlags: NIF_MESSAGE | NIF_TIP | NIF_ICON,
        uCallbackMessage: WM_TRAY_CALLBACK,
        // SAFETY: `LoadIconW(None, IDI_APPLICATION)` loads standard system fallback icon.
        hIcon: unsafe { LoadIconW(None, IDI_APPLICATION).unwrap_or_default() },
        ..Default::default()
    };
    let mode = if state.viet_enabled { "VIE" } else { "ENG" };
    fill_tip(&mut nid.szTip, &format!("SenKey - {mode}"));
    // SAFETY: `nid` has valid `cbSize` and belongs to `hwnd`.
    unsafe {
        let _ = Shell_NotifyIconW(if add { NIM_ADD } else { NIM_MODIFY }, &nid);
    }
}

fn launch_winui_settings() {
    let mut exe_buf = [0u16; 1024];
    // SAFETY: Queries current `senkey-tray.exe` folder to launch sibling `SenKey.WinUI.exe`.
    let len = unsafe { GetModuleFileNameW(None, &mut exe_buf) } as usize;
    let target = if len > 0 && len < exe_buf.len() {
        let self_path = PathBuf::from(String::from_utf16_lossy(&exe_buf[..len]));
        self_path.parent().map_or_else(
            || PathBuf::from("SenKey.WinUI.exe"),
            |p| p.join("SenKey.WinUI.exe"),
        )
    } else {
        PathBuf::from("SenKey.WinUI.exe")
    };
    if target.exists() {
        let _ = Command::new(target).spawn();
        return;
    }

    let cfg_path = senkey_settings::config::SenKeyConfig::default_config_path();
    if !cfg_path.exists() {
        let cfg = senkey_settings::config::SenKeyConfig::default();
        let _ = cfg.save_atomic(&cfg_path);
    }
    let _ = Command::new("notepad.exe").arg(&cfg_path).spawn();
}

unsafe fn show_context_menu(hwnd: HWND, state: &TrayRuntimeState) {
    // SAFETY: Creates and populates an ephemeral Win32 popup menu on the owner STA thread.
    unsafe {
        let Ok(menu) = CreatePopupMenu() else {
            return;
        };
        let mode_flag = if state.viet_enabled {
            MF_STRING | MF_CHECKED
        } else {
            MF_STRING | MF_UNCHECKED
        };
        let telex_flag = if state.config.input.method == InputMethodConfig::Telex {
            MF_STRING | MF_CHECKED
        } else {
            MF_STRING
        };
        let vni_flag = if state.config.input.method == InputMethodConfig::Vni {
            MF_STRING | MF_CHECKED
        } else {
            MF_STRING
        };
        let st_flag = if state.config.input.method == InputMethodConfig::SimpleTelex {
            MF_STRING | MF_CHECKED
        } else {
            MF_STRING
        };

        let items = [
            (
                mode_flag,
                IDM_TOGGLE_MODE,
                to_wide_nul("Vietnamese Mode (VIE)"),
            ),
            (MF_SEPARATOR, 0, to_wide_nul("")),
            (telex_flag, IDM_IM_TELEX, to_wide_nul("Telex")),
            (vni_flag, IDM_IM_VNI, to_wide_nul("VNI")),
            (st_flag, IDM_IM_SIMPLE_TELEX, to_wide_nul("Simple Telex")),
            (MF_SEPARATOR, 0, to_wide_nul("")),
            (
                MF_STRING,
                IDM_OPEN_SETTINGS,
                to_wide_nul("Settings (SenKey WinUI)..."),
            ),
            (
                MF_STRING,
                IDM_RELOAD_CONFIG,
                to_wide_nul("Reload Configuration"),
            ),
            (MF_SEPARATOR, 0, to_wide_nul("")),
            (MF_STRING, IDM_EXIT, to_wide_nul("Exit SenKey Tray")),
        ];
        for (flags, id, label) in &items {
            let text = if *flags == MF_SEPARATOR {
                PCWSTR::null()
            } else {
                PCWSTR::from_raw(label.as_ptr())
            };
            let _ = AppendMenuW(menu, *flags, *id, text);
        }

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let _ = TrackPopupMenu(
            menu,
            TPM_LEFTALIGN | TPM_BOTTOMALIGN,
            pt.x,
            pt.y,
            None,
            hwnd,
            None,
        );
        let _ = DestroyMenu(menu);
    }
}

unsafe extern "system" fn tray_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_TRAY_CALLBACK => {
            let evt = (lparam.0 & 0xFFFF) as u32;
            if evt == WM_LBUTTONUP {
                // SAFETY: `hwnd` is a valid tray window created in `win_tray::run`.
                let arc_opt = unsafe { get_state_arc(hwnd) };
                if let Some(arc) = arc_opt {
                    if let Ok(mut guard) = arc.lock() {
                        guard.viet_enabled = !guard.viet_enabled;
                        update_tray_icon(hwnd, &guard, false);
                    }
                }
            } else if evt == WM_RBUTTONUP {
                // SAFETY: `hwnd` is a valid tray window created in `win_tray::run`.
                let arc_opt = unsafe { get_state_arc(hwnd) };
                if let Some(arc) = arc_opt {
                    if let Ok(guard) = arc.lock() {
                        // SAFETY: Executed on owner STA window thread with valid `hwnd`.
                        unsafe { show_context_menu(hwnd, &guard) };
                    }
                }
            }
            LRESULT(0)
        }
        WM_HOTKEY => {
            if wparam.0 as i32 == HOTKEY_TOGGLE_ID {
                // SAFETY: `hwnd` is a valid tray window created in `win_tray::run`.
                let arc_opt = unsafe { get_state_arc(hwnd) };
                if let Some(arc) = arc_opt {
                    if let Ok(mut guard) = arc.lock() {
                        guard.viet_enabled = !guard.viet_enabled;
                        update_tray_icon(hwnd, &guard, false);
                    }
                }
            }
            LRESULT(0)
        }
        WM_SYNC_TRAY_STATE => {
            // SAFETY: `hwnd` is a valid tray window created in `win_tray::run`.
            let arc_opt = unsafe { get_state_arc(hwnd) };
            if let Some(arc) = arc_opt {
                if let Ok(guard) = arc.lock() {
                    update_tray_icon(hwnd, &guard, false);
                    if guard.should_quit {
                        // SAFETY: Destroys our hidden window and terminates the loop cleanly.
                        unsafe {
                            let _ = DestroyWindow(hwnd);
                        }
                    }
                }
            }
            LRESULT(0)
        }
        WM_COMMAND => {
            let cmd = wparam.0 & 0xFFFF;
            // SAFETY: `hwnd` is a valid tray window created in `win_tray::run`.
            let arc_opt = unsafe { get_state_arc(hwnd) };
            if let Some(arc) = arc_opt {
                if let Ok(mut guard) = arc.lock() {
                    match cmd {
                        IDM_TOGGLE_MODE => {
                            guard.viet_enabled = !guard.viet_enabled;
                            update_tray_icon(hwnd, &guard, false);
                        }
                        IDM_IM_TELEX => guard.set_input_method(InputMethodConfig::Telex),
                        IDM_IM_VNI => guard.set_input_method(InputMethodConfig::Vni),
                        IDM_IM_SIMPLE_TELEX => {
                            guard.set_input_method(InputMethodConfig::SimpleTelex)
                        }
                        IDM_OPEN_SETTINGS => launch_winui_settings(),
                        IDM_RELOAD_CONFIG => {
                            let _ = guard.reload_from_disk();
                            update_tray_icon(hwnd, &guard, false);
                        }
                        IDM_EXIT => {
                            guard.should_quit = true;
                            // SAFETY: Clean shutdown triggered by user tray menu.
                            unsafe {
                                let _ = DestroyWindow(hwnd);
                            }
                        }
                        _ => {}
                    }
                }
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            let nid = NOTIFYICONDATAW {
                cbSize: core::mem::size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: hwnd,
                uID: 1,
                ..Default::default()
            };
            // SAFETY: Removes tray icon before releasing window user data.
            unsafe {
                let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
                let _ = UnregisterHotKey(Some(hwnd), HOTKEY_TOGGLE_ID);
                let raw = windows::Win32::UI::WindowsAndMessaging::SetWindowLongPtrW(
                    hwnd,
                    windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA,
                    0,
                );
                if raw != 0 {
                    drop(Box::from_raw(raw as *mut WindowUserData));
                }
                PostQuitMessage(0);
            }
            LRESULT(0)
        }
        _ => {
            // SAFETY: Default handling for all non-custom Win32 messages.
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
    }
}

fn spawn_pipe_server(state: Arc<Mutex<TrayRuntimeState>>, hwnd_raw: isize) {
    std::thread::spawn(move || {
        let pipe_w = to_wide_nul(PIPE_NAME);
        loop {
            // SAFETY: Creates a blocking duplex named pipe instance using `SenKey.Control.v1`.
            let handle = unsafe {
                CreateNamedPipeW(
                    PCWSTR::from_raw(pipe_w.as_ptr()),
                    PIPE_ACCESS_DUPLEX,
                    PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT,
                    4,
                    4096,
                    4096,
                    0,
                    None,
                )
            };
            if handle.is_invalid() {
                std::thread::sleep(std::time::Duration::from_millis(250));
                continue;
            }

            // SAFETY: Blocks synchronously (0% CPU) until a client connects to the pipe.
            let connected = unsafe { ConnectNamedPipe(handle, None) }.is_ok()
                || unsafe { GetLastError() }.0 == 535; // ERROR_PIPE_CONNECTED
            if connected {
                // SAFETY: `handle` is an owned valid Windows pipe HANDLE.
                let mut file = unsafe { File::from_raw_handle(handle.0 as RawHandle) };
                if let Ok(req) = read_frame::<_, IpcRequest>(&mut file) {
                    let (resp, quit) = if let Ok(mut guard) = state.lock() {
                        let resp = guard.handle_ipc_request(req);
                        (resp, guard.should_quit)
                    } else {
                        (
                            senkey_settings::ipc::IpcResponse::Error {
                                message: "tray state lock poisoned".into(),
                            },
                            false,
                        )
                    };
                    let _ = write_frame(&mut file, &resp);
                    // Notify the message window to refresh tray badge / quit.
                    let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
                    // SAFETY: `PostMessageW` safely wakes the tray UI thread asynchronously.
                    unsafe {
                        let _ = PostMessageW(Some(hwnd), WM_SYNC_TRAY_STATE, WPARAM(0), LPARAM(0));
                    }
                    // Ownership of `handle` stays with `file` and closes on drop after disconnect.
                    // SAFETY: Detaches client side cleanly before handle closes.
                    unsafe {
                        let _ = DisconnectNamedPipe(handle);
                    }
                    if quit {
                        break;
                    }
                } else {
                    // SAFETY: Disconnect before closing handle via File drop.
                    unsafe {
                        let _ = DisconnectNamedPipe(handle);
                    }
                }
            } else {
                // SAFETY: Unconnected pipe handle is closed cleanly.
                unsafe {
                    let _ = CloseHandle(handle);
                }
            }
        }
    });
}

pub fn run(state: Arc<Mutex<TrayRuntimeState>>) -> i32 {
    // Harden DLL load paths against search-order hijacking.
    // SAFETY: Standard Win32 hardening API called before loading plugins or COM components.
    unsafe {
        let _ = SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32);
    }

    let mutex_name = to_wide_nul(r"Local\SenKeyTrayMutex_v1");
    // SAFETY: Named mutex guards against duplicate tray instances.
    let mutex_handle = unsafe { CreateMutexW(None, true, PCWSTR::from_raw(mutex_name.as_ptr())) };
    let Ok(mutex) = mutex_handle else {
        return 1;
    };
    // SAFETY: Checks `GetLastError` immediately after `CreateMutexW`.
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        // SAFETY: Releases duplicate mutex handle before exiting.
        unsafe {
            let _ = CloseHandle(mutex);
        }
        return 0;
    }

    // SAFETY: Retrieves EXE HINSTANCE for hidden window registration.
    let hinst: HINSTANCE = unsafe { GetModuleHandleW(None).unwrap_or_default().into() };
    let class_name = to_wide_nul("SenKeyTrayHiddenWindow");
    let wc = WNDCLASSEXW {
        cbSize: core::mem::size_of::<WNDCLASSEXW>() as u32,
        lpfnWndProc: Some(tray_wnd_proc),
        hInstance: hinst,
        lpszClassName: PCWSTR::from_raw(class_name.as_ptr()),
        ..Default::default()
    };
    // SAFETY: `wc` is fully initialized with a static NUL-terminated class name.
    unsafe {
        RegisterClassExW(&wc);
    }

    let title = to_wide_nul("SenKey Tray Host");
    // SAFETY: Hidden top-level window receives Shell_NotifyIcon, hotkey, and quit messages.
    let hwnd = match unsafe {
        CreateWindowExW(
            Default::default(),
            PCWSTR::from_raw(class_name.as_ptr()),
            PCWSTR::from_raw(title.as_ptr()),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            0,
            0,
            None,
            None,
            Some(hinst),
            None,
        )
    } {
        Ok(h) => h,
        Err(_) => {
            // SAFETY: Close mutex on failure.
            unsafe {
                let _ = CloseHandle(mutex);
            }
            return 1;
        }
    };

    let boxed = Box::into_raw(Box::new(WindowUserData {
        state: Arc::clone(&state),
    }));
    // SAFETY: Stores heap pointer freed explicitly in `WM_DESTROY`.
    unsafe {
        windows::Win32::UI::WindowsAndMessaging::SetWindowLongPtrW(
            hwnd,
            windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA,
            boxed as isize,
        );
        // Default toggle hotkey Ctrl+Shift+Alt+V (unless disabled) as safe non-conflicting fallback.
        let _ = RegisterHotKey(
            Some(hwnd),
            HOTKEY_TOGGLE_ID,
            HOT_KEY_MODIFIERS((MOD_CONTROL | MOD_SHIFT | MOD_ALT).0),
            0x56, // 'V'
        );
    }

    if let Ok(guard) = state.lock() {
        update_tray_icon(hwnd, &guard, true);
    }

    spawn_pipe_server(Arc::clone(&state), hwnd.0 as isize);

    let mut msg = MSG::default();
    loop {
        // SAFETY: Blocking `GetMessageW` keeps idle tray CPU usage ~0%.
        let ret = unsafe { GetMessageW(&mut msg, None, 0, 0) }.0;
        if ret <= 0 {
            break;
        }
        // SAFETY: Standard Win32 message dispatch.
        unsafe {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    // SAFETY: Releases single-instance mutex upon clean process exit.
    unsafe {
        let _ = CloseHandle(mutex);
    }
    0
}
