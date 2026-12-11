// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

#![forbid(unsafe_code)]
#![cfg_attr(not(windows), allow(dead_code))]

//! Cross-platform bundle extraction, SHA-256 idempotent writer, and CLI parsing
//! for the self-contained SenKey portable launcher.

use std::fmt::Write as _;
use std::fs::{self, OpenOptions};
use std::io::{self, Cursor, Read};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};
use zip::ZipArchive;

const REGISTER_PS1: &str = include_str!("../../../installer/register-tsf.ps1");
const UNREGISTER_PS1: &str = include_str!("../../../installer/unregister-tsf.ps1");

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PortableCommand {
    Launch {
        silent: bool,
    },
    Unregister {
        silent: bool,
    },
    ExtractOnly {
        target_dir: Option<PathBuf>,
        silent: bool,
    },
    Help,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractedPaths {
    pub base_dir: PathBuf,
    pub tsf_dll: PathBuf,
    pub settings_dll: PathBuf,
    pub tray_exe: PathBuf,
    pub winui_exe: Option<PathBuf>,
    pub register_ps1: PathBuf,
    pub unregister_ps1: PathBuf,
}

pub fn parse_args<I: IntoIterator<Item = String>>(args: I) -> Result<PortableCommand, String> {
    let mut silent = false;
    let mut unregister = false;
    let mut extract_only = false;
    let mut target_dir: Option<PathBuf> = None;

    let mut iter = args.into_iter().skip(1);
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-h" | "--help" | "/?" => return Ok(PortableCommand::Help),
            "-s" | "--silent" | "/S" => silent = true,
            "-u" | "--unregister" | "/u" => unregister = true,
            "-x" | "--extract" => {
                extract_only = true;
                if let Some(next) = iter.next() {
                    if !next.starts_with('-') {
                        target_dir = Some(PathBuf::from(next));
                    } else if next == "--silent" || next == "-s" {
                        silent = true;
                    } else {
                        return Err(format!("Unknown argument: {next}"));
                    }
                }
            }
            other => return Err(format!("Unknown argument: {other}")),
        }
    }

    if unregister {
        Ok(PortableCommand::Unregister { silent })
    } else if extract_only {
        Ok(PortableCommand::ExtractOnly { target_dir, silent })
    } else {
        Ok(PortableCommand::Launch { silent })
    }
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(digest.len() * 2);
    for b in digest {
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

/// Writes `data` to `path` atomically only when missing or content SHA-256 differs.
/// Returning `Ok(false)` avoids overwriting an active loaded DLL on re-launch.
pub fn write_if_changed(path: &Path, data: &[u8]) -> io::Result<bool> {
    if path.is_file() {
        if let Ok(existing) = fs::read(path) {
            if existing.len() == data.len() && sha256_hex(&existing) == sha256_hex(data) {
                return Ok(false);
            }
        }
    }
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, data)?;
    if path.exists() {
        let _ = fs::remove_file(path);
    }
    fs::rename(&tmp, path)?;
    Ok(true)
}

fn dir_is_writable(dir: &Path) -> bool {
    if fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(format!(".senkey_probe_{}", std::process::id()));
    let created = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)
        .is_ok();
    if created {
        let _ = fs::remove_file(&probe);
    }
    created
}

/// Chooses `<exe_dir>/SenKeyData` if writable (true folder/USB portable mode),
/// falling back cleanly to `<local_app_data>/SenKey/portable-<version>` or temp dir.
pub fn resolve_portable_dir(exe_dir: Option<&Path>, local_app_data: Option<&Path>) -> PathBuf {
    if let Some(ed) = exe_dir {
        let candidate = ed.join("SenKeyData");
        if dir_is_writable(&candidate) {
            return candidate;
        }
    }
    if let Some(lad) = local_app_data {
        return lad
            .join("SenKey")
            .join(format!("portable-{}", env!("CARGO_PKG_VERSION")));
    }
    std::env::temp_dir()
        .join("SenKey")
        .join(format!("portable-{}", env!("CARGO_PKG_VERSION")))
}

pub fn extract_zip_bundle(dir: &Path, zip_bytes: &[u8]) -> io::Result<ExtractedPaths> {
    fs::create_dir_all(dir)?;
    let mut archive = ZipArchive::new(Cursor::new(zip_bytes))
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;

    for idx in 0..archive.len() {
        let mut entry = archive
            .by_index(idx)
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
        let Some(rel_path) = entry.enclosed_name() else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "unsafe path inside portable bundle archive",
            ));
        };
        let target = dir.join(&rel_path);
        if entry.is_dir() {
            fs::create_dir_all(&target)?;
            continue;
        }
        let mut data = Vec::with_capacity(entry.size() as usize);
        entry.read_to_end(&mut data)?;
        write_if_changed(&target, &data)?;
    }

    let register_ps1 = dir.join("register-tsf.ps1");
    let unregister_ps1 = dir.join("unregister-tsf.ps1");
    if !register_ps1.is_file() {
        write_if_changed(&register_ps1, REGISTER_PS1.as_bytes())?;
    }
    if !unregister_ps1.is_file() {
        write_if_changed(&unregister_ps1, UNREGISTER_PS1.as_bytes())?;
    }

    let tsf_dll = dir.join("senkey_tsf.dll");
    let settings_dll = dir.join("senkey_settings.dll");
    let tray_exe = dir.join("senkey-tray.exe");
    let winui_candidate = dir.join("SenKey.WinUI.exe");
    let winui_exe = if winui_candidate.is_file() {
        Some(winui_candidate)
    } else {
        None
    };

    Ok(ExtractedPaths {
        base_dir: dir.to_path_buf(),
        tsf_dll,
        settings_dll,
        tray_exe,
        winui_exe,
        register_ps1,
        unregister_ps1,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    #[test]
    fn parse_cli_flags_cleanly() {
        assert_eq!(
            parse_args(["senkey-portable.exe".into()]).unwrap(),
            PortableCommand::Launch { silent: false }
        );
        assert_eq!(
            parse_args(["senkey-portable.exe".into(), "--silent".into()]).unwrap(),
            PortableCommand::Launch { silent: true }
        );
        assert_eq!(
            parse_args([
                "senkey-portable.exe".into(),
                "--unregister".into(),
                "--silent".into()
            ])
            .unwrap(),
            PortableCommand::Unregister { silent: true }
        );
        assert_eq!(
            parse_args([
                "senkey-portable.exe".into(),
                "--extract".into(),
                "C:\\SenKey".into()
            ])
            .unwrap(),
            PortableCommand::ExtractOnly {
                target_dir: Some(PathBuf::from("C:\\SenKey")),
                silent: false,
            }
        );
        assert_eq!(
            parse_args([
                "senkey-portable.exe".into(),
                "--extract".into(),
                "C:\\SenKey".into(),
                "--silent".into()
            ])
            .unwrap(),
            PortableCommand::ExtractOnly {
                target_dir: Some(PathBuf::from("C:\\SenKey")),
                silent: true,
            }
        );
        assert_eq!(
            parse_args(["senkey-portable.exe".into(), "--help".into()]).unwrap(),
            PortableCommand::Help
        );
    }

    #[test]
    fn zip_bundle_extracts_idempotently_and_finds_winui_exe() {
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut writer = ZipWriter::new(&mut cursor);
            let opts = SimpleFileOptions::default();
            writer.start_file("senkey_tsf.dll", opts).unwrap();
            writer.write_all(b"tsf-bytes-v1").unwrap();
            writer.start_file("senkey_settings.dll", opts).unwrap();
            writer.write_all(b"settings-bytes-v1").unwrap();
            writer.start_file("senkey-tray.exe", opts).unwrap();
            writer.write_all(b"tray-bytes-v1").unwrap();
            writer.start_file("SenKey.WinUI.exe", opts).unwrap();
            writer.write_all(b"winui-bytes-v1").unwrap();
            writer.add_directory("Assets", opts).unwrap();
            writer.start_file("Assets/SenKeyLogo.png", opts).unwrap();
            writer.write_all(b"png-bytes").unwrap();
            writer.finish().unwrap();
        }
        let zip_bytes = cursor.into_inner();

        let root = std::env::temp_dir().join(format!("senkey_zip_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);

        let out = extract_zip_bundle(&root, &zip_bytes).unwrap();
        assert!(out.tsf_dll.is_file());
        assert!(out.settings_dll.is_file());
        assert!(out.tray_exe.is_file());
        assert_eq!(out.winui_exe, Some(root.join("SenKey.WinUI.exe")));
        assert!(root.join("Assets/SenKeyLogo.png").is_file());
        assert!(out.register_ps1.is_file());
        assert!(out.unregister_ps1.is_file());

        // Idempotent check returns Ok(false) on identical bytes.
        assert!(!write_if_changed(&out.tsf_dll, b"tsf-bytes-v1").unwrap());
        assert!(write_if_changed(&out.tsf_dll, b"tsf-bytes-v2").unwrap());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn portable_dir_prefers_writable_exe_folder_and_falls_back() {
        let writable = std::env::temp_dir().join(format!("senkey_port_dir_{}", std::process::id()));
        let _ = fs::remove_dir_all(&writable);
        fs::create_dir_all(&writable).unwrap();
        let chosen = resolve_portable_dir(Some(&writable), Some(Path::new("/tmp/fallback")));
        assert_eq!(chosen, writable.join("SenKeyData"));
        let _ = fs::remove_dir_all(&writable);

        let fallback = resolve_portable_dir(None, Some(Path::new("/tmp/local_app_data")));
        assert_eq!(
            fallback,
            PathBuf::from("/tmp/local_app_data/SenKey")
                .join(concat!("portable-", env!("CARGO_PKG_VERSION")))
        );
    }
}
