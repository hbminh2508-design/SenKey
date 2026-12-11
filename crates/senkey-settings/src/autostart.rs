// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Non-admin Windows HKCU\...\Run autostart manager (#812, #732, #687).

use std::path::Path;
use thiserror::Error;

pub const AUTOSTART_VALUE_NAME: &str = "SenKey";

#[derive(Debug, Error)]
pub enum AutostartError {
    #[error("Windows registry error: {0}")]
    Registry(String),
    #[error("autostart is only supported on Windows")]
    UnsupportedPlatform,
}

/// Formats a properly quoted command line for `HKCU\...\Run` so paths with spaces never break.
pub fn format_autostart_command(exe_path: &Path) -> String {
    let raw = exe_path.to_string_lossy();
    let cleaned = raw.trim().trim_matches('"');
    format!("\"{cleaned}\" --background")
}

#[cfg(not(windows))]
pub fn set_autostart(_enabled: bool, _exe_path: &Path) -> Result<(), AutostartError> {
    Err(AutostartError::UnsupportedPlatform)
}

#[cfg(not(windows))]
pub fn is_autostart_enabled() -> Result<bool, AutostartError> {
    Ok(false)
}

#[cfg(windows)]
pub fn set_autostart(enabled: bool, exe_path: &Path) -> Result<(), AutostartError> {
    use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
    use windows::Win32::System::Registry::{
        RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY,
        HKEY_CURRENT_USER, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ,
    };

    let subkey: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Run\0"
        .encode_utf16()
        .collect();
    let value_name: Vec<u16> = format!("{AUTOSTART_VALUE_NAME}\0").encode_utf16().collect();

    if enabled {
        let cmd = format_autostart_command(exe_path);
        let cmd_utf16: Vec<u16> = format!("{cmd}\0").encode_utf16().collect();
        // SAFETY: Valid UTF-16 registry subkey & value buffers; HKEY closed before returning.
        unsafe {
            let mut hkey = HKEY::default();
            let rc = RegCreateKeyExW(
                HKEY_CURRENT_USER,
                windows::core::PCWSTR(subkey.as_ptr()),
                Some(0),
                None,
                REG_OPTION_NON_VOLATILE,
                KEY_SET_VALUE,
                None,
                &mut hkey,
                None,
            );
            if rc != ERROR_SUCCESS {
                return Err(AutostartError::Registry(format!("RegCreateKeyExW: {rc:?}")));
            }
            let bytes = std::slice::from_raw_parts(
                cmd_utf16.as_ptr() as *const u8,
                cmd_utf16.len() * 2,
            );
            let wr = RegSetValueExW(
                hkey,
                windows::core::PCWSTR(value_name.as_ptr()),
                Some(0),
                REG_SZ,
                Some(bytes),
            );
            let _ = RegCloseKey(hkey);
            if wr != ERROR_SUCCESS {
                return Err(AutostartError::Registry(format!("RegSetValueExW: {wr:?}")));
            }
        }
    } else {
        // SAFETY: Standard HKCU Run value removal when present.
        unsafe {
            let mut hkey = HKEY::default();
            let rc = RegOpenKeyExW(
                HKEY_CURRENT_USER,
                windows::core::PCWSTR(subkey.as_ptr()),
                Some(0),
                KEY_SET_VALUE,
                &mut hkey,
            );
            if rc == ERROR_SUCCESS {
                let dr = RegDeleteValueW(hkey, windows::core::PCWSTR(value_name.as_ptr()));
                let _ = RegCloseKey(hkey);
                if dr != ERROR_SUCCESS && dr != ERROR_FILE_NOT_FOUND {
                    return Err(AutostartError::Registry(format!("RegDeleteValueW: {dr:?}")));
                }
            }
        }
    }
    Ok(())
}

#[cfg(windows)]
pub fn is_autostart_enabled() -> Result<bool, AutostartError> {
    use windows::Win32::Foundation::ERROR_SUCCESS;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ,
    };

    let subkey: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Run\0"
        .encode_utf16()
        .collect();
    let value_name: Vec<u16> = format!("{AUTOSTART_VALUE_NAME}\0").encode_utf16().collect();

    // SAFETY: Read-only HKCU Run query.
    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            windows::core::PCWSTR(subkey.as_ptr()),
            Some(0),
            KEY_READ,
            &mut hkey,
        ) != ERROR_SUCCESS
        {
            return Ok(false);
        }
        let mut size = 0u32;
        let rc = RegQueryValueExW(
            hkey,
            windows::core::PCWSTR(value_name.as_ptr()),
            None,
            None,
            None,
            Some(&mut size),
        );
        let _ = RegCloseKey(hkey);
        Ok(rc == ERROR_SUCCESS && size > 0)
    }
}
