// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Length-prefixed JSON IPC protocol for `senkey-tray`, `senkey_tsf.dll`, and `SenKey.WinUI.exe`.

use std::io::{Read, Write};

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const PIPE_NAME: &str = r"\\.\pipe\SenKey.Control.v1";
const MAX_FRAME_BYTES: usize = 1024 * 1024;

#[derive(Debug, Error)]
pub enum IpcError {
    #[error("IPC I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("IPC JSON codec error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("IPC frame size {0} exceeds maximum {MAX_FRAME_BYTES}")]
    FrameTooLarge(usize),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum IpcRequest {
    Ping,
    GetStatus,
    SetVietMode { enabled: bool },
    ToggleVietMode,
    ReloadConfig,
    Shutdown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrayStatusSnapshot {
    pub version: String,
    pub viet_enabled: bool,
    pub gaming_mode_enabled: bool,
    pub active_process: String,
    pub input_method: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum IpcResponse {
    Pong,
    Ack,
    Status(TrayStatusSnapshot),
    Error { message: String },
}

pub fn write_frame<W: Write, T: Serialize>(writer: &mut W, msg: &T) -> Result<(), IpcError> {
    let payload = serde_json::to_vec(msg)?;
    if payload.len() > MAX_FRAME_BYTES {
        return Err(IpcError::FrameTooLarge(payload.len()));
    }
    let len = (payload.len() as u32).to_le_bytes();
    writer.write_all(&len)?;
    writer.write_all(&payload)?;
    writer.flush()?;
    Ok(())
}

pub fn read_frame<R: Read, T: for<'de> Deserialize<'de>>(reader: &mut R) -> Result<T, IpcError> {
    let mut len_buf = [0u8; 4];
    reader.read_exact(&mut len_buf)?;
    let len = u32::from_le_bytes(len_buf) as usize;
    if len > MAX_FRAME_BYTES {
        return Err(IpcError::FrameTooLarge(len));
    }
    let mut buf = vec![0u8; len];
    reader.read_exact(&mut buf)?;
    Ok(serde_json::from_slice(&buf)?)
}

/// Sends a single request over Windows Named Pipe IPC (`\\.\pipe\SenKey.Control.v1`).
#[cfg(windows)]
pub fn send_named_pipe_request(req: &IpcRequest) -> Result<IpcResponse, IpcError> {
    use std::fs::OpenOptions;
    let mut pipe = OpenOptions::new().read(true).write(true).open(PIPE_NAME)?;
    write_frame(&mut pipe, req)?;
    read_frame(&mut pipe)
}

#[cfg(not(windows))]
pub fn send_named_pipe_request(_req: &IpcRequest) -> Result<IpcResponse, IpcError> {
    Err(IpcError::Io(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "Windows Named Pipes are only available on Windows",
    )))
}
