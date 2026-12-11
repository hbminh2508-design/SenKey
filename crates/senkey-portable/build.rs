// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-env-changed=SENKEY_EMBED_TSF_DLL");
    println!("cargo:rerun-if-env-changed=SENKEY_EMBED_SETTINGS_DLL");
    println!("cargo:rerun-if-env-changed=SENKEY_EMBED_TRAY_EXE");

    let out_dir = match env::var_os("OUT_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => std::process::exit(1),
    };
    let dest = out_dir.join("embedded_payload.rs");

    let tsf = env::var_os("SENKEY_EMBED_TSF_DLL").map(PathBuf::from);
    let settings = env::var_os("SENKEY_EMBED_SETTINGS_DLL").map(PathBuf::from);
    let tray = env::var_os("SENKEY_EMBED_TRAY_EXE").map(PathBuf::from);

    let code = match (tsf, settings, tray) {
        (Some(t), Some(s), Some(r)) if t.is_file() && s.is_file() && r.is_file() => {
            println!("cargo:rerun-if-changed={}", t.display());
            println!("cargo:rerun-if-changed={}", s.display());
            println!("cargo:rerun-if-changed={}", r.display());
            format!(
                "pub const HAS_EMBEDDED_PAYLOAD: bool = true;\n\
                 pub const TSF_DLL: &[u8] = include_bytes!(r#\"{}\"#);\n\
                 pub const SETTINGS_DLL: &[u8] = include_bytes!(r#\"{}\"#);\n\
                 pub const TRAY_EXE: &[u8] = include_bytes!(r#\"{}\"#);\n",
                t.display(),
                s.display(),
                r.display()
            )
        }
        _ => String::from(
            "pub const HAS_EMBEDDED_PAYLOAD: bool = false;\n\
             pub const TSF_DLL: &[u8] = &[];\n\
             pub const SETTINGS_DLL: &[u8] = &[];\n\
             pub const TRAY_EXE: &[u8] = &[];\n",
        ),
    };

    if let Err(err) = fs::write(&dest, code) {
        eprintln!("failed to write embedded_payload.rs: {err}");
        std::process::exit(1);
    }
}
