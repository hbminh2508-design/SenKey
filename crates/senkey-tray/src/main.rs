// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Lightweight system tray host binary for SenKey.

#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

mod state;
mod watchdog;
#[cfg(windows)]
mod win_tray;

use std::sync::{Arc, Mutex};

use crate::state::TrayRuntimeState;
use crate::watchdog::{
    default_crash_log_path, install_panic_hook, now_unix_secs, read_crash_record, RestartGuard,
};

fn main() {
    let mut guard = RestartGuard::default();
    if let Some(crash_path) = default_crash_log_path() {
        if let Ok(Some(prev)) = read_crash_record(&crash_path) {
            for _ in 0..prev.restart_count {
                let _ = guard.record_restart(prev.timestamp_secs);
            }
            if !guard.can_restart(now_unix_secs()) {
                eprintln!(
                    "SenKey Tray detected repeated crashes (last: {}). Starting in safe default state.",
                    prev.message
                );
            }
        }
        install_panic_hook(crash_path);
    }

    let state = Arc::new(Mutex::new(TrayRuntimeState::load_default()));

    #[cfg(windows)]
    {
        let code = win_tray::run(state);
        if code != 0 {
            std::process::exit(code);
        }
    }

    #[cfg(not(windows))]
    {
        if let Ok(mut guard_state) = state.lock() {
            let _ = guard_state.handle_ipc_request(senkey_settings::ipc::IpcRequest::Ping);
            let snap = guard_state.status_snapshot();
            println!(
                "SenKey Tray Host v{} (VIE={}, method={}, gaming={}) - Windows tray UI runs only on Windows 11",
                snap.version, snap.viet_enabled, snap.input_method, snap.gaming_mode_enabled
            );
        };
    }
}
