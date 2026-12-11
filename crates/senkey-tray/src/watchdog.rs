// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Crash recovery logging and restart-loop protection for `senkey-tray`.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

pub const DEFAULT_MAX_RESTARTS: usize = 3;
pub const DEFAULT_WINDOW_SECS: u64 = 60;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrashRecord {
    pub timestamp_secs: u64,
    pub message: String,
    pub restart_count: u32,
}

#[derive(Debug, Clone)]
pub struct RestartGuard {
    max_restarts: usize,
    window_secs: u64,
    recent_timestamps: Vec<u64>,
}

impl Default for RestartGuard {
    fn default() -> Self {
        Self::new(DEFAULT_MAX_RESTARTS, DEFAULT_WINDOW_SECS)
    }
}

impl RestartGuard {
    pub fn new(max_restarts: usize, window_secs: u64) -> Self {
        Self {
            max_restarts,
            window_secs,
            recent_timestamps: Vec::new(),
        }
    }

    pub fn prune(&mut self, now_secs: u64) {
        self.recent_timestamps
            .retain(|&ts| now_secs.saturating_sub(ts) <= self.window_secs);
    }

    pub fn can_restart(&mut self, now_secs: u64) -> bool {
        self.prune(now_secs);
        self.recent_timestamps.len() < self.max_restarts
    }

    pub fn record_restart(&mut self, now_secs: u64) -> bool {
        if !self.can_restart(now_secs) {
            return false;
        }
        self.recent_timestamps.push(now_secs);
        true
    }
}

pub fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

pub fn default_crash_log_path() -> Option<PathBuf> {
    senkey_settings::config::SenKeyConfig::default_config_path()
        .parent()
        .map(|dir| dir.join("crash.json"))
}

pub fn write_crash_record(path: &Path, record: &CrashRecord) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(record)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    fs::write(&tmp, json)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

pub fn read_crash_record(path: &Path) -> std::io::Result<Option<CrashRecord>> {
    if !path.exists() {
        return Ok(None);
    }
    let data = fs::read_to_string(path)?;
    let rec = serde_json::from_str(&data)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    Ok(Some(rec))
}

pub fn install_panic_hook(crash_log: PathBuf) {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let count = read_crash_record(&crash_log)
            .ok()
            .flatten()
            .map_or(1, |r| r.restart_count.saturating_add(1));
        let rec = CrashRecord {
            timestamp_secs: now_unix_secs(),
            message: info.to_string(),
            restart_count: count,
        };
        let _ = write_crash_record(&crash_log, &rec);
        prev(info);
    }));
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn restart_guard_blocks_loop_and_recovers_after_window() {
        let mut guard = RestartGuard::new(3, 60);
        assert!(guard.record_restart(100));
        assert!(guard.record_restart(110));
        assert!(guard.record_restart(120));
        assert!(!guard.can_restart(130));
        assert!(!guard.record_restart(130));
        // Once window expires relative to earliest crash (100 + 61 = 161), slot opens up
        assert!(guard.can_restart(161));
        assert!(guard.record_restart(161));
    }

    #[test]
    fn crash_record_atomic_roundtrip() {
        let dir = std::env::temp_dir().join(format!("senkey_crash_test_{}", std::process::id()));
        let path = dir.join("crash.json");
        let rec = CrashRecord {
            timestamp_secs: 1_700_000_000,
            message: "test crash context".into(),
            restart_count: 2,
        };
        write_crash_record(&path, &rec).unwrap();
        let loaded = read_crash_record(&path).unwrap().unwrap();
        assert_eq!(loaded, rec);
        let _ = fs::remove_dir_all(&dir);
    }
}
