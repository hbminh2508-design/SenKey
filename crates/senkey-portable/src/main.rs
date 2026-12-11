// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Entry point for the self-contained Windows x64 SenKey Portable launcher.

#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

mod bundle;
#[cfg(windows)]
mod win_runner;

mod embedded {
    include!(concat!(env!("OUT_DIR"), "/embedded_payload.rs"));
}

const REGISTER_PS1: &str = include_str!("../../../installer/register-tsf.ps1");
const UNREGISTER_PS1: &str = include_str!("../../../installer/unregister-tsf.ps1");

fn current_payload() -> Option<bundle::BundlePayload<'static>> {
    if embedded::HAS_EMBEDDED_PAYLOAD
        && !embedded::TSF_DLL.is_empty()
        && !embedded::SETTINGS_DLL.is_empty()
        && !embedded::TRAY_EXE.is_empty()
    {
        Some(bundle::BundlePayload {
            tsf_dll: embedded::TSF_DLL,
            settings_dll: embedded::SETTINGS_DLL,
            tray_exe: embedded::TRAY_EXE,
            register_ps1: REGISTER_PS1,
            unregister_ps1: UNREGISTER_PS1,
        })
    } else {
        None
    }
}

fn main() {
    let cmd = match bundle::parse_args(std::env::args()) {
        Ok(c) => c,
        Err(msg) => {
            eprintln!("SenKey Portable error: {msg}");
            std::process::exit(2);
        }
    };

    #[cfg(windows)]
    {
        let code = win_runner::run(cmd, current_payload());
        if code != 0 {
            std::process::exit(code);
        }
    }

    #[cfg(not(windows))]
    {
        let has_payload = current_payload().is_some();
        println!(
            "SenKey Portable v{} (cmd={cmd:?}, embedded_payload={has_payload}) - Windows launcher runs on Windows 11 x64.",
            env!("CARGO_PKG_VERSION")
        );
    }
}
