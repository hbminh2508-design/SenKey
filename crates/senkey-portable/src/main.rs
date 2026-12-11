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

fn current_bundle_zip() -> Option<&'static [u8]> {
    if embedded::HAS_EMBEDDED_BUNDLE && !embedded::BUNDLE_ZIP.is_empty() {
        Some(embedded::BUNDLE_ZIP)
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
        let code = win_runner::run(cmd, current_bundle_zip());
        if code != 0 {
            std::process::exit(code);
        }
    }

    #[cfg(not(windows))]
    {
        let has_bundle = current_bundle_zip().is_some();
        println!(
            "SenKey Portable v{} (cmd={cmd:?}, embedded_bundle={has_bundle}) - Windows launcher runs on Windows 11 x64.",
            env!("CARGO_PKG_VERSION")
        );
    }
}
