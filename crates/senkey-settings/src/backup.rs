// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Configuration backup & restore bundles verified with SHA-256 digests.

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::config::SenKeyConfig;

#[derive(Debug, Error)]
pub enum BackupError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("backup checksum verification failed: expected {expected}, actual {actual}")]
    ChecksumMismatch { expected: String, actual: String },
    #[error("unsupported backup format version: {0}")]
    UnsupportedVersion(u32),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupBundle {
    pub bundle_version: u32,
    pub app_version: String,
    pub sha256_hex: String,
    pub config: SenKeyConfig,
}

impl BackupBundle {
    pub fn from_config(config: SenKeyConfig) -> Result<Self, BackupError> {
        let canonical = serde_json::to_vec(&config)?;
        let sha256_hex = hex_digest(&canonical);
        Ok(Self {
            bundle_version: 1,
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            sha256_hex,
            config,
        })
    }

    pub fn verify(&self) -> Result<(), BackupError> {
        if self.bundle_version != 1 {
            return Err(BackupError::UnsupportedVersion(self.bundle_version));
        }
        let canonical = serde_json::to_vec(&self.config)?;
        let actual = hex_digest(&canonical);
        if !actual.eq_ignore_ascii_case(&self.sha256_hex) {
            return Err(BackupError::ChecksumMismatch {
                expected: self.sha256_hex.clone(),
                actual,
            });
        }
        Ok(())
    }
}

pub fn export_backup(config: &SenKeyConfig, path: &Path) -> Result<(), BackupError> {
    let bundle = BackupBundle::from_config(config.clone())?;
    let json = serde_json::to_string_pretty(&bundle)?;
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    fs::write(path, json)?;
    Ok(())
}

pub fn import_backup(path: &Path) -> Result<SenKeyConfig, BackupError> {
    let data = fs::read_to_string(path)?;
    let bundle: BackupBundle = serde_json::from_str(&data)?;
    bundle.verify()?;
    Ok(bundle.config)
}

pub fn hex_digest(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(digest.len() * 2);
    for b in digest {
        out.push_str(&format!("{b:02x}"));
    }
    out
}
