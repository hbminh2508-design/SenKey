// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Non-invasive conflict detector for legacy Vietnamese IMEs and conflicting keyboard layouts.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConflictKind {
    LegacyHookProcess,
    BuiltInWindowsVietnameseLayout,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConflictReport {
    pub kind: ConflictKind,
    pub identifier: String,
    pub severity: String,
    pub recommendation: String,
}

const KNOWN_LEGACY_PROCESSES: &[(&str, &str)] = &[
    ("unikeynt.exe", "UniKeyNT (global WH_GETMESSAGE hook)"),
    ("unikey.exe", "UniKey legacy process"),
    ("evkey64.exe", "EVKey 64-bit hook IME"),
    ("evkey32.exe", "EVKey 32-bit hook IME"),
    ("openkey64.exe", "OpenKey 64-bit hook IME"),
    ("openkey.exe", "OpenKey hook IME"),
    ("gotiengviet.exe", "GoTiengViet hook IME"),
];

pub fn analyze_conflicts(
    running_processes: &[&str],
    preload_klids: &[&str],
) -> Vec<ConflictReport> {
    let mut out = Vec::new();
    for proc_name in running_processes {
        let base = proc_name
            .rsplit(['\\', '/'])
            .next()
            .unwrap_or(proc_name)
            .trim()
            .to_ascii_lowercase();
        if let Some((_, label)) = KNOWN_LEGACY_PROCESSES.iter().find(|(p, _)| *p == base) {
            out.push(ConflictReport {
                kind: ConflictKind::LegacyHookProcess,
                identifier: (*label).to_string(),
                severity: "high".into(),
                recommendation: format!(
                    "Đóng {proc_name} để tránh đụng độ hook bàn phím và lặp chữ."
                ),
            });
        }
    }

    for klid in preload_klids {
        let norm = klid.trim().to_ascii_lowercase();
        // Legacy built-in Windows Vietnamese Telex/VNI/Number-key layout KLIDs (`0000042a` / `0002042a`)
        if norm == "0000042a" || norm == "0002042a" || norm == "0003042a" {
            out.push(ConflictReport {
                kind: ConflictKind::BuiltInWindowsVietnameseLayout,
                identifier: format!("Windows Vietnamese Layout ({norm})"),
                severity: "medium".into(),
                recommendation: "Dùng Win + Space chuyển sang SenKey hoặc gỡ bàn phím Telex/VNI mặc định trong Windows Settings để tránh gõ đúp dấu.".into(),
            });
        }
    }
    out
}

#[cfg(not(windows))]
pub fn detect_system_conflicts() -> Vec<ConflictReport> {
    Vec::new()
}

#[cfg(windows)]
pub fn detect_system_conflicts() -> Vec<ConflictReport> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };
    use windows::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ,
    };

    let mut procs: Vec<String> = Vec::new();
    // SAFETY: Read-only ToolHelp process snapshot over user-visible processes; handle is closed cleanly.
    unsafe {
        if let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) {
            let mut pe = PROCESSENTRY32W {
                dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };
            if Process32FirstW(snap, &mut pe).is_ok() {
                loop {
                    let len = pe
                        .szExeFile
                        .iter()
                        .position(|&c| c == 0)
                        .unwrap_or(pe.szExeFile.len());
                    procs.push(String::from_utf16_lossy(&pe.szExeFile[..len]));
                    if Process32NextW(snap, &mut pe).is_err() {
                        break;
                    }
                }
            }
            let _ = CloseHandle(snap);
        }
    }

    let mut klids: Vec<String> = Vec::new();
    // SAFETY: Read-only HKCU\Keyboard Layout\Preload registry enumeration.
    unsafe {
        let subkey: Vec<u16> = "Keyboard Layout\\Preload\0".encode_utf16().collect();
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            windows::core::PCWSTR(subkey.as_ptr()),
            Some(0),
            KEY_READ,
            &mut hkey,
        )
        .is_ok()
        {
            for idx in 1..=16 {
                let val_name: Vec<u16> = format!("{idx}\0").encode_utf16().collect();
                let mut buf = [0u16; 32];
                let mut byte_len = (buf.len() * 2) as u32;
                if RegQueryValueExW(
                    hkey,
                    windows::core::PCWSTR(val_name.as_ptr()),
                    None,
                    None,
                    Some(buf.as_mut_ptr() as *mut u8),
                    Some(&mut byte_len),
                )
                .is_ok()
                {
                    let units = (byte_len as usize) / 2;
                    let s = String::from_utf16_lossy(&buf[..units]);
                    klids.push(s.trim_end_matches('\0').to_string());
                }
            }
            let _ = RegCloseKey(hkey);
        }
    }

    let proc_refs: Vec<&str> = procs.iter().map(String::as_str).collect();
    let klid_refs: Vec<&str> = klids.iter().map(String::as_str).collect();
    analyze_conflicts(&proc_refs, &klid_refs)
}
