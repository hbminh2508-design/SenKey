// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Cross-platform runtime state & Named Pipe IPC dispatcher for `senkey-tray`.

use std::path::PathBuf;

use senkey_settings::config::{InputMethodConfig, SenKeyConfig};
use senkey_settings::ipc::{IpcRequest, IpcResponse, TrayStatusSnapshot};

#[derive(Debug, Clone)]
#[cfg_attr(not(windows), allow(dead_code))]
pub struct TrayRuntimeState {
    pub config_path: Option<PathBuf>,
    pub config: SenKeyConfig,
    pub viet_enabled: bool,
    pub active_process: String,
    pub should_quit: bool,
}

impl Default for TrayRuntimeState {
    fn default() -> Self {
        Self::new(None, SenKeyConfig::default())
    }
}

#[cfg_attr(not(windows), allow(dead_code))]
impl TrayRuntimeState {
    pub fn new(config_path: Option<PathBuf>, config: SenKeyConfig) -> Self {
        let viet_enabled = config.input.viet_enabled_by_default;
        Self {
            config_path,
            config,
            viet_enabled,
            active_process: String::new(),
            should_quit: false,
        }
    }

    pub fn load_default() -> Self {
        let path = SenKeyConfig::default_config_path();
        let config = SenKeyConfig::load_or_default(&path).unwrap_or_default();
        Self::new(Some(path), config)
    }

    #[allow(dead_code)]
    pub fn set_input_method(&mut self, method: InputMethodConfig) {
        self.config.input.method = method;
        if let Some(path) = self.config_path.as_deref() {
            let _ = self.config.save_atomic(path);
        }
    }

    pub fn set_viet_mode(&mut self, enabled: bool) {
        self.viet_enabled = enabled;
        self.config.input.viet_enabled_by_default = enabled;
        if let Some(path) = self.config_path.as_deref() {
            let _ = self.config.save_atomic(path);
        }
    }

    pub fn toggle_viet_mode(&mut self) {
        self.set_viet_mode(!self.viet_enabled);
    }

    pub fn reload_from_disk(&mut self) -> Result<(), String> {
        if let Some(path) = self.config_path.as_deref() {
            let loaded = SenKeyConfig::load_or_default(path).map_err(|e| e.to_string())?;
            self.viet_enabled = loaded.input.viet_enabled_by_default;
            self.config = loaded;
        }
        Ok(())
    }

    pub fn status_snapshot(&self) -> TrayStatusSnapshot {
        TrayStatusSnapshot {
            version: env!("CARGO_PKG_VERSION").to_string(),
            viet_enabled: self.viet_enabled,
            gaming_mode_enabled: self.config.gaming.enabled,
            active_process: self.active_process.clone(),
            input_method: input_method_label(self.config.input.method).to_string(),
        }
    }

    pub fn handle_ipc_request(&mut self, req: IpcRequest) -> IpcResponse {
        match req {
            IpcRequest::Ping => IpcResponse::Pong,
            IpcRequest::GetStatus => IpcResponse::Status(self.status_snapshot()),
            IpcRequest::SetVietMode { enabled } => {
                self.set_viet_mode(enabled);
                IpcResponse::Status(self.status_snapshot())
            }
            IpcRequest::ToggleVietMode => {
                self.toggle_viet_mode();
                IpcResponse::Status(self.status_snapshot())
            }
            IpcRequest::ReloadConfig => match self.reload_from_disk() {
                Ok(()) => IpcResponse::Ack,
                Err(message) => IpcResponse::Error { message },
            },
            IpcRequest::Shutdown => {
                self.should_quit = true;
                IpcResponse::Ack
            }
        }
    }
}

fn input_method_label(method: InputMethodConfig) -> &'static str {
    match method {
        InputMethodConfig::Telex => "Telex",
        InputMethodConfig::Vni => "VNI",
        InputMethodConfig::SimpleTelex => "Simple Telex",
        InputMethodConfig::Viqr => "VIQR",
        InputMethodConfig::MsVi => "MS-VI",
        InputMethodConfig::Custom => "Custom",
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn ipc_dispatch_handles_all_variants_and_reloads_toml() {
        let dir = std::env::temp_dir().join(format!("senkey_tray_state_{}", std::process::id()));
        let cfg_path = dir.join("config.toml");
        let init = SenKeyConfig::default();
        init.save_atomic(&cfg_path).unwrap();

        let mut state = TrayRuntimeState::new(Some(cfg_path.clone()), init);
        assert_eq!(
            state.handle_ipc_request(IpcRequest::Ping),
            IpcResponse::Pong
        );

        match state.handle_ipc_request(IpcRequest::ToggleVietMode) {
            IpcResponse::Status(snap) => assert!(!snap.viet_enabled),
            other => panic!("unexpected response: {other:?}"),
        }

        match state.handle_ipc_request(IpcRequest::SetVietMode { enabled: true }) {
            IpcResponse::Status(snap) => {
                assert!(snap.viet_enabled);
                assert_eq!(snap.input_method, "Telex");
            }
            other => panic!("unexpected response: {other:?}"),
        }

        let mut modified = SenKeyConfig::default();
        modified.input.method = InputMethodConfig::Vni;
        modified.save_atomic(&cfg_path).unwrap();
        assert_eq!(
            state.handle_ipc_request(IpcRequest::ReloadConfig),
            IpcResponse::Ack
        );
        assert_eq!(state.status_snapshot().input_method, "VNI");

        assert_eq!(
            state.handle_ipc_request(IpcRequest::Shutdown),
            IpcResponse::Ack
        );
        assert!(state.should_quit);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
