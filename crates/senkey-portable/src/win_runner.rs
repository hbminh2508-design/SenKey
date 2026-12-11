// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Windows runtime execution for the SenKey portable launcher.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use windows::Win32::Foundation::{CloseHandle, ERROR_SUCCESS};
use windows::Win32::System::LibraryLoader::{
    GetModuleFileNameW, SetDefaultDllDirectories, LOAD_LIBRARY_SEARCH_SYSTEM32,
};
use windows::Win32::System::Registry::{
    RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ, REG_SZ,
    REG_VALUE_TYPE,
};
use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject, INFINITE};
use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
use windows::Win32::UI::WindowsAndMessaging::{
    MessageBoxW, MB_ICONERROR, MB_ICONINFORMATION, MB_ICONWARNING, MB_OK, SW_HIDE,
};
use windows_core::PCWSTR;

use crate::bundle::{extract_zip_bundle, resolve_portable_dir, PortableCommand};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const CLSID_SENKEY_TIP_STR: &str = "{A7C49B12-4F8E-4D1B-9A36-5E71F082D419}";

fn to_wide_nul(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn show_box(
    title: &str,
    msg: &str,
    icon_flags: windows::Win32::UI::WindowsAndMessaging::MESSAGEBOX_STYLE,
) {
    let t = to_wide_nul(title);
    let m = to_wide_nul(msg);
    let flags = MB_OK | icon_flags;
    // SAFETY: Valid NUL-terminated UTF-16 buffers passed to modal Win32 MessageBoxW.
    unsafe {
        let _ = MessageBoxW(
            None,
            PCWSTR::from_raw(m.as_ptr()),
            PCWSTR::from_raw(t.as_ptr()),
            flags,
        );
    }
}

fn current_exe_dir() -> Option<PathBuf> {
    let mut buf = [0u16; 1024];
    // SAFETY: Passing `None` retrieves the executable's own full path safely into `buf`.
    let len = unsafe { GetModuleFileNameW(None, &mut buf) } as usize;
    if len == 0 || len >= buf.len() {
        return None;
    }
    PathBuf::from(String::from_utf16_lossy(&buf[..len]))
        .parent()
        .map(Path::to_path_buf)
}

fn run_hidden(exe: &str, args: &[&str]) -> std::io::Result<i32> {
    let status = Command::new(exe)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .status()?;
    Ok(status.code().unwrap_or(-1))
}

fn read_hklm_default_sz(subkey: &str) -> Option<String> {
    let sub_w = to_wide_nul(subkey);
    let mut hkey = HKEY::default();
    // SAFETY: `sub_w` is NUL-terminated UTF-16; opens read-only HKLM key if present.
    let open_err = unsafe {
        RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR::from_raw(sub_w.as_ptr()),
            None,
            KEY_READ,
            &mut hkey,
        )
    };
    if open_err != ERROR_SUCCESS {
        return None;
    }

    let mut reg_type = REG_VALUE_TYPE::default();
    let mut buf = vec![0u8; 2048];
    let mut byte_len = buf.len() as u32;
    // SAFETY: Queries default (`NULL`) value into stack-owned byte buffer, then closes key.
    let query_err = unsafe {
        RegQueryValueExW(
            hkey,
            PCWSTR::null(),
            None,
            Some(&mut reg_type),
            Some(buf.as_mut_ptr()),
            Some(&mut byte_len),
        )
    };
    // SAFETY: `hkey` was successfully opened by `RegOpenKeyExW`.
    unsafe {
        let _ = RegCloseKey(hkey);
    }

    if query_err != ERROR_SUCCESS || reg_type != REG_SZ || byte_len < 2 {
        return None;
    }

    let u16_count = (byte_len as usize) / 2;
    let mut wide = Vec::with_capacity(u16_count);
    for chunk in buf[..u16_count * 2].chunks_exact(2) {
        let ch = u16::from_le_bytes([chunk[0], chunk[1]]);
        if ch == 0 {
            break;
        }
        wide.push(ch);
    }
    Some(String::from_utf16_lossy(&wide))
}

fn hklm_key_exists(subkey: &str) -> bool {
    let sub_w = to_wide_nul(subkey);
    let mut hkey = HKEY::default();
    // SAFETY: `sub_w` is NUL-terminated UTF-16; checks read-only existence of HKLM key.
    let err = unsafe {
        RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR::from_raw(sub_w.as_ptr()),
            None,
            KEY_READ,
            &mut hkey,
        )
    };
    if err == ERROR_SUCCESS {
        // SAFETY: `hkey` opened successfully above.
        unsafe {
            let _ = RegCloseKey(hkey);
        }
        true
    } else {
        false
    }
}

fn is_tsf_registered_at(dll_path: &Path) -> bool {
    let clsid_key = format!("Software\\Classes\\CLSID\\{CLSID_SENKEY_TIP_STR}\\InprocServer32");
    let tip_key = format!("SOFTWARE\\Microsoft\\CTF\\TIP\\{CLSID_SENKEY_TIP_STR}");
    let Some(registered_dll) = read_hklm_default_sz(&clsid_key) else {
        return false;
    };
    if !hklm_key_exists(&tip_key) {
        return false;
    }
    let norm_reg = registered_dll.trim().to_ascii_lowercase();
    let norm_cur = dll_path.to_string_lossy().trim().to_ascii_lowercase();
    norm_reg == norm_cur
}

fn run_elevated_cmd(cmdline: &str) -> Result<u32, windows_core::Error> {
    let verb_w = to_wide_nul("runas");
    let file_w = to_wide_nul("cmd.exe");
    let params_w = to_wide_nul(cmdline);
    let mut sei = SHELLEXECUTEINFOW {
        cbSize: core::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: PCWSTR::from_raw(verb_w.as_ptr()),
        lpFile: PCWSTR::from_raw(file_w.as_ptr()),
        lpParameters: PCWSTR::from_raw(params_w.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    // SAFETY: Passes valid NUL-terminated UTF-16 verb/file/params buffers to ShellExecuteExW.
    unsafe { ShellExecuteExW(&mut sei) }?;
    if sei.hProcess.is_invalid() {
        return Ok(1);
    }
    let mut exit_code: u32 = 1;
    // SAFETY: Waits cleanly on child process handle owned via `SEE_MASK_NOCLOSEPROCESS`, then closes.
    unsafe {
        let _ = WaitForSingleObject(sei.hProcess, INFINITE);
        let _ = GetExitCodeProcess(sei.hProcess, &mut exit_code);
        let _ = CloseHandle(sei.hProcess);
    }
    Ok(exit_code)
}

pub fn run(cmd: PortableCommand, bundle_zip: Option<&[u8]>) -> i32 {
    // Harden DLL lookup directories before loading system libraries or spawning processes.
    // SAFETY: Standard Win32 process-wide search order hardening.
    unsafe {
        let _ = SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32);
    }

    let exe_dir = current_exe_dir();
    let local_app = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let portable_dir = resolve_portable_dir(exe_dir.as_deref(), local_app.as_deref());

    match cmd {
        PortableCommand::Help => {
            show_box(
                concat!("SenKey Portable v", env!("CARGO_PKG_VERSION")),
                "Cách dùng:\n\
                 • Chạy trực tiếp: Giải nén, đăng ký TSF, bật System Tray & giao diện WinUI 3.\n\
                 • --silent: Chạy ngầm không mở giao diện hoặc hộp thoại.\n\
                 • --unregister: Dừng ứng dụng và gỡ đăng ký senkey_tsf.dll.\n\
                 • --extract [thư mục]: Chỉ giải nén tệp.\n\n\
                 Nhấn Win + Space để chuyển sang bộ gõ SenKey Vietnamese.",
                MB_ICONINFORMATION,
            );
            0
        }
        PortableCommand::Unregister { silent } => {
            let _ = run_hidden("taskkill.exe", &["/F", "/IM", "SenKey.WinUI.exe"]);
            let _ = run_hidden("taskkill.exe", &["/F", "/IM", "senkey-tray.exe"]);
            let candidates = [
                portable_dir.join("senkey_tsf.dll"),
                exe_dir.as_ref().map_or_else(
                    || PathBuf::from("senkey_tsf.dll"),
                    |d| d.join("senkey_tsf.dll"),
                ),
            ];
            let mut unregistered = false;
            for dll in &candidates {
                if dll.is_file() {
                    let dll_arg = dll.to_string_lossy().into_owned();
                    let cmd = format!("/C regsvr32 /s /u \"{dll_arg}\"");
                    if matches!(run_elevated_cmd(&cmd), Ok(0)) {
                        unregistered = true;
                    }
                }
            }
            if !silent {
                let msg = if unregistered {
                    "Đã dừng SenKey và gỡ đăng ký bộ gõ TSF khỏi Windows an toàn."
                } else {
                    "Đã dừng SenKey (gỡ TSF chưa thực hiện hoặc đã hủy quyền Administrator)."
                };
                show_box("SenKey Portable", msg, MB_ICONINFORMATION);
            }
            0
        }
        PortableCommand::ExtractOnly { target_dir, silent } => {
            let Some(zip_bytes) = bundle_zip else {
                if !silent {
                    show_box(
                        "SenKey Portable",
                        "Bản dựng này chưa nhúng payload. Hãy sử dụng bản phát hành chính thức.",
                        MB_ICONERROR,
                    );
                }
                return 1;
            };
            let dest = target_dir.unwrap_or(portable_dir);
            match extract_zip_bundle(&dest, zip_bytes) {
                Ok(paths) => {
                    if !silent {
                        show_box(
                            "SenKey Portable",
                            &format!("Đã giải nén thành công vào:\n{}", paths.base_dir.display()),
                            MB_ICONINFORMATION,
                        );
                    }
                    0
                }
                Err(err) => {
                    if !silent {
                        show_box(
                            "SenKey Portable — Lỗi giải nén",
                            &format!("Không thể giải nén vào {}: {err}", dest.display()),
                            MB_ICONERROR,
                        );
                    }
                    1
                }
            }
        }
        PortableCommand::Launch { silent } => {
            let (tsf_dll, tray_exe, winui_exe, dir_display) = if let Some(zip_bytes) = bundle_zip {
                match extract_zip_bundle(&portable_dir, zip_bytes) {
                    Ok(paths) => (
                        paths.tsf_dll,
                        paths.tray_exe,
                        paths.winui_exe,
                        paths.base_dir,
                    ),
                    Err(err) => {
                        if !silent {
                            show_box(
                                "SenKey Portable — Lỗi",
                                &format!(
                                    "Không thể giải nén tệp SenKey vào {}:\n{err}\n\nHãy đảm bảo senkey-tray.exe / SenKey.WinUI.exe chưa bị khóa hoặc chạy --unregister trước.",
                                    portable_dir.display()
                                ),
                                MB_ICONERROR,
                            );
                        }
                        return 1;
                    }
                }
            } else if let Some(ed) = exe_dir.as_ref() {
                let w = ed.join("SenKey.WinUI.exe");
                (
                    ed.join("senkey_tsf.dll"),
                    ed.join("senkey-tray.exe"),
                    if w.is_file() { Some(w) } else { None },
                    ed.clone(),
                )
            } else {
                if !silent {
                    show_box(
                        "SenKey Portable — Lỗi",
                        "Không tìm thấy thư mục chứa bộ gõ SenKey.",
                        MB_ICONERROR,
                    );
                }
                return 1;
            };

            if !tsf_dll.is_file() || !tray_exe.is_file() {
                if !silent {
                    show_box(
                        "SenKey Portable — Thiếu tệp",
                        "Không tìm thấy senkey_tsf.dll hoặc senkey-tray.exe.",
                        MB_ICONERROR,
                    );
                }
                return 1;
            }

            let cfg_path = senkey_settings::config::SenKeyConfig::default_config_path();
            if !cfg_path.exists() {
                let _ = senkey_settings::config::SenKeyConfig::default().save_atomic(&cfg_path);
            }

            let mut tsf_notice: Option<String> = None;
            if !is_tsf_registered_at(&tsf_dll) {
                let dir_str = dir_display.to_string_lossy();
                let dll_str = tsf_dll.to_string_lossy();
                let reg_cmd = format!(
                    "/C icacls \"{dir_str}\" /grant \"*S-1-15-2-1:(OI)(CI)(RX)\" /T >nul & regsvr32 /s \"{dll_str}\""
                );
                match run_elevated_cmd(&reg_cmd) {
                    Ok(0) => {}
                    Ok(code) => {
                        tsf_notice = Some(format!(
                            "Đăng ký TSF trả về mã {code}. System Tray và giao diện vẫn khởi chạy; bạn có thể nhấn \"Đăng ký TSF (Admin)\" sau để bật Win + Space."
                        ));
                    }
                    Err(_) => {
                        tsf_notice = Some(
                            "Bạn đã hủy cấp quyền Administrator để đăng ký TSF hệ thống. System Tray và giao diện vẫn mở bình thường; bạn có thể đăng ký TSF lại bất kỳ lúc nào từ khay hệ thống hoặc trang Tổng quan."
                                .to_string(),
                        );
                    }
                }
            }

            if let Err(err) = Command::new(&tray_exe).spawn() {
                if !silent {
                    show_box(
                        "SenKey Portable — Lỗi khởi chạy Tray",
                        &format!("Không thể khởi chạy {}: {err}", tray_exe.display()),
                        MB_ICONERROR,
                    );
                }
                return 1;
            }

            let mut launched_winui = false;
            if !silent {
                if let Some(ui) = winui_exe.as_ref() {
                    if Command::new(ui).spawn().is_ok() {
                        launched_winui = true;
                    }
                }
            }

            if !silent {
                if let Some(note) = tsf_notice {
                    show_box("SenKey Portable — Lưu ý đăng ký TSF", &note, MB_ICONWARNING);
                } else if !launched_winui {
                    show_box(
                        concat!("SenKey v", env!("CARGO_PKG_VERSION"), " Portable đã sẵn sàng"),
                        &format!(
                            "SenKey đang chạy ở khay hệ thống (System Tray) và đã đăng ký TSF.\n\n\
                             • Nhấn Win + Space để chọn 'SenKey Vietnamese'.\n\
                             • Thư mục dữ liệu Portable: {}\n\
                             • Cấu hình TOML: {}",
                            dir_display.display(),
                            cfg_path.display()
                        ),
                        MB_ICONINFORMATION,
                    );
                }
            }
            0
        }
    }
}
