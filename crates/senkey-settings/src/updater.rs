// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Offline-safe GitHub Releases updater parser & SHA-256 integrity verifier.
//! SenKey never performs background telemetry or unsolicited network calls.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use semver::Version;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum UpdaterError {
    #[error("invalid semantic version '{0}': {1}")]
    InvalidVersion(String, String),
    #[error("invalid GitHub release JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseAsset {
    pub name: String,
    pub browser_download_url: String,
    pub size: u64,
    #[serde(default)]
    pub digest: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitHubReleasePayload {
    pub tag_name: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub html_url: String,
    #[serde(default)]
    pub prerelease: bool,
    #[serde(default)]
    pub assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateCheckResult {
    pub update_available: bool,
    pub current_version: String,
    pub latest_version: String,
    pub release_url: String,
    pub asset_name: Option<String>,
    pub asset_url: Option<String>,
    pub expected_sha256: Option<String>,
}

/// Evaluates a GitHub Releases API JSON payload against `current_version` without making network calls.
pub fn evaluate_release_json(
    current_version: &str,
    release_json: &str,
    target_arch_hint: &str,
) -> Result<UpdateCheckResult, UpdaterError> {
    let cur = Version::parse(current_version.trim_start_matches('v'))
        .map_err(|e| UpdaterError::InvalidVersion(current_version.into(), e.to_string()))?;

    let payload: GitHubReleasePayload = serde_json::from_str(release_json)?;
    let latest_str = payload.tag_name.trim_start_matches('v');
    let latest = Version::parse(latest_str)
        .map_err(|e| UpdaterError::InvalidVersion(payload.tag_name.clone(), e.to_string()))?;

    let arch_lower = target_arch_hint.to_ascii_lowercase();
    let best_asset = payload
        .assets
        .iter()
        .find(|a| {
            let n = a.name.to_ascii_lowercase();
            (n.ends_with(".msi") || n.ends_with(".exe") || n.ends_with(".zip"))
                && n.contains(&arch_lower)
        })
        .or_else(|| {
            payload
                .assets
                .iter()
                .find(|a| a.name.to_ascii_lowercase().ends_with(".msi"))
        });

    let expected_sha256 = best_asset
        .and_then(|a| extract_sha256(a, &payload.body))
        .map(|s| s.to_ascii_lowercase());

    Ok(UpdateCheckResult {
        update_available: latest > cur,
        current_version: cur.to_string(),
        latest_version: latest.to_string(),
        release_url: payload.html_url,
        asset_name: best_asset.map(|a| a.name.clone()),
        asset_url: best_asset.map(|a| a.browser_download_url.clone()),
        expected_sha256,
    })
}

fn extract_sha256(asset: &ReleaseAsset, body: &str) -> Option<String> {
    if let Some(d) = &asset.digest {
        if let Some(hex) = d.strip_prefix("sha256:") {
            if is_valid_sha256_hex(hex) {
                return Some(hex.to_string());
            }
        }
        if is_valid_sha256_hex(d) {
            return Some(d.clone());
        }
    }
    // Also check SHA-256 lines inside release body (e.g. `<hex>  <asset_name>`)
    for line in body.lines() {
        if line.contains(&asset.name) {
            for tok in line.split_whitespace() {
                let candidate = tok.strip_prefix("sha256:").unwrap_or(tok);
                if is_valid_sha256_hex(candidate) {
                    return Some(candidate.to_string());
                }
            }
        }
    }
    None
}

pub fn is_valid_sha256_hex(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn verify_bytes_sha256(data: &[u8], expected_hex: &str) -> bool {
    if !is_valid_sha256_hex(expected_hex) {
        return false;
    }
    let mut hasher = Sha256::new();
    hasher.update(data);
    let actual = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for b in actual {
        hex.push_str(&format!("{b:02x}"));
    }
    hex.eq_ignore_ascii_case(expected_hex)
}

pub fn verify_file_sha256(path: &Path, expected_hex: &str) -> Result<bool, UpdaterError> {
    if !is_valid_sha256_hex(expected_hex) {
        return Ok(false);
    }
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 8192];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let actual = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for b in actual {
        hex.push_str(&format!("{b:02x}"));
    }
    Ok(hex.eq_ignore_ascii_case(expected_hex))
}
