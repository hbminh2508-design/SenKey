// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Windows runtime execution for the SenKey portable launcher.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use windows::Win32::System::LibraryLoader::{
    GetModuleFileNameW, SetDefaultDllDirectories, LOAD_LIBRARY_SEARCH_SYSTEM32,
};
use windows::Win32::UI::WindowsAndMessaging::{
    MessageBoxW, MB_ICONERROR, MB_ICONINFORMATION, MB_OK,
};
use windows_core::PCWSTR;

use crate::bundle::{extract_bundle, resolve_portable_dir, BundlePayload, PortableCommand};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn to_wide_nul(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn show_box(title: &str, msg: &str, is_error: bool) {
    let t = to_wide_nul(title);
    let m = to_wide_nul(msg);
    let flags = MB_OK
        | if is_error {
            MB_ICONERROR
        } else {
            MB_ICONINFORMATION
        };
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

pub fn run(cmd: PortableCommand, payload: Option<BundlePayload<'_>>) -> i32 {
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
                "SenKey Portable v0.1.0",
                "Cách dùng:\n\
                 • Chạy trực tiếp: Giải nén, đăng ký TSF & bật System Tray.\n\
                 • --silent: Chạy ngầm không hiện thông báo.\n\
                 • --unregister: Dừng Tray và gỡ đăng ký senkey_tsf.dll.\n\
                 • --extract [thư mục]: Chỉ giải nén tệp.\n\n\
                 Nhấn Win + Space để chuyển sang bộ gõ SenKey Vietnamese.",
                false,
            );
            0
        }
        PortableCommand::Unregister { silent } => {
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
                    let _ = run_hidden("regsvr32.exe", &["/s", "/u", &dll_arg]);
                    unregistered = true;
                }
            }
            if !silent {
                let msg = if unregistered {
                    "Đã dừng SenKey Tray và gỡ đăng ký bộ gõ TSF khỏi Windows an toàn."
                } else {
                    "Đã dừng SenKey Tray (không tìm thấy senkey_tsf.dll để gỡ đăng ký)."
                };
                show_box("SenKey Portable", msg, false);
            }
            0
        }
        PortableCommand::ExtractOnly { target_dir, silent } => {
            let Some(bundle) = payload else {
                if !silent {
                    show_box(
                        "SenKey Portable",
                        "Bản dựng này chưa nhúng payload. Hãy sử dụng bản phát hành chính thức hoặc đặt DLL cạnh tệp thực thi.",
                        true,
                    );
                }
                return 1;
            };
            let dest = target_dir.unwrap_or(portable_dir);
            match extract_bundle(&dest, &bundle) {
                Ok(paths) => {
                    if !silent {
                        show_box(
                            "SenKey Portable",
                            &format!("Đã giải nén thành công vào:\n{}", paths.base_dir.display()),
                            false,
                        );
                    }
                    0
                }
                Err(err) => {
                    if !silent {
                        show_box(
                            "SenKey Portable — Lỗi giải nén",
                            &format!("Không thể giải nén vào {}: {err}", dest.display()),
                            true,
                        );
                    }
                    1
                }
            }
        }
        PortableCommand::Launch { silent } => {
            let (tsf_dll, tray_exe, dir_display) = if let Some(bundle) = payload {
                match extract_bundle(&portable_dir, &bundle) {
                    Ok(paths) => (paths.tsf_dll, paths.tray_exe, paths.base_dir),
                    Err(err) => {
                        if !silent {
                            show_box(
                                "SenKey Portable — Lỗi",
                                &format!(
                                    "Không thể giải nén tệp SenKey vào {}:\n{err}\n\nHãy đảm bảo senkey-tray.exe chưa bị khóa hoặc chạy --unregister trước.",
                                    portable_dir.display()
                                ),
                                true,
                            );
                        }
                        return 1;
                    }
                }
            } else if let Some(ed) = exe_dir.as_ref() {
                (
                    ed.join("senkey_tsf.dll"),
                    ed.join("senkey-tray.exe"),
                    ed.clone(),
                )
            } else {
                if !silent {
                    show_box(
                        "SenKey Portable — Lỗi",
                        "Không tìm thấy thư mục chứa bộ gõ SenKey.",
                        true,
                    );
                }
                return 1;
            };

            if !tsf_dll.is_file() || !tray_exe.is_file() {
                if !silent {
                    show_box(
                        "SenKey Portable — Thiếu tệp",
                        "Không tìm thấy senkey_tsf.dll hoặc senkey-tray.exe.",
                        true,
                    );
                }
                return 1;
            }

            let cfg_path = senkey_settings::config::SenKeyConfig::default_config_path();
            if !cfg_path.exists() {
                let _ = senkey_settings::config::SenKeyConfig::default().save_atomic(&cfg_path);
            }

            let tsf_arg = tsf_dll.to_string_lossy().into_owned();
            match run_hidden("regsvr32.exe", &["/s", &tsf_arg]) {
                Ok(0) => {}
                Ok(code) => {
                    if !silent {
                        show_box(
                            "SenKey Portable — Lỗi đăng ký TSF",
                            &format!("regsvr32.exe trả về mã lỗi {code} khi đăng ký {tsf_arg}."),
                            true,
                        );
                    }
                    return 1;
                }
                Err(err) => {
                    if !silent {
                        show_box(
                            "SenKey Portable — Lỗi đăng ký TSF",
                            &format!("Không thể chạy regsvr32.exe: {err}"),
                            true,
                        );
                    }
                    return 1;
                }
            }

            if let Err(err) = Command::new(&tray_exe).spawn() {
                if !silent {
                    show_box(
                        "SenKey Portable — Lỗi khởi chạy Tray",
                        &format!("Không thể khởi chạy {}: {err}", tray_exe.display()),
                        true,
                    );
                }
                return 1;
            }

            if !silent {
                show_box(
                    "SenKey v0.1.0 Portable đã sẵn sàng",
                    &format!(
                        "SenKey đang chạy ở khay hệ thống (System Tray) và đã đăng ký TSF.\n\n\
                         • Nhấn Win + Space để chọn 'SenKey Vietnamese'.\n\
                         • Thư mục dữ liệu Portable: {}\n\
                         • Cấu hình TOML: {}\n\
                         • Gỡ đăng ký sạch sẽ bằng tham số: --unregister",
                        dir_display.display(),
                        cfg_path.display()
                    ),
                    false,
                );
            }
            0
        }
    }
}
