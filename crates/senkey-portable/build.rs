// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use std::env;
use std::fs;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-env-changed=SENKEY_EMBED_BUNDLE_ZIP");
    println!("cargo:rerun-if-changed=../../assets/senkey-app.ico");

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);
    if env::var_os("CARGO_CFG_WINDOWS").is_some() {
        let icon_path = manifest_dir.join("../../assets/senkey-app.ico");
        if icon_path.exists() {
            let mut res = winresource::WindowsResource::new();
            res.set_icon(&icon_path.to_string_lossy());
            res.compile()?;
        }
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR")?);
    let dest = out_dir.join("embedded_payload.rs");

    let bundle_zip = env::var_os("SENKEY_EMBED_BUNDLE_ZIP").map(PathBuf::from);
    let code = match bundle_zip {
        Some(path) if path.is_file() => {
            println!("cargo:rerun-if-changed={}", path.display());
            format!(
                "pub const HAS_EMBEDDED_BUNDLE: bool = true;\n\
                 pub const BUNDLE_ZIP: &[u8] = include_bytes!(r#\"{}\"#);\n",
                path.display()
            )
        }
        _ => String::from(
            "pub const HAS_EMBEDDED_BUNDLE: bool = false;\n\
             pub const BUNDLE_ZIP: &[u8] = &[];\n",
        ),
    };

    fs::write(&dest, code)?;
    Ok(())
}
