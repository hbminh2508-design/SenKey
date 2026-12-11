// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=../../assets/senkey-app.ico");

    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        let manifest_dir = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?);
        let icon_path = manifest_dir.join("../../assets/senkey-app.ico");
        if icon_path.exists() {
            let mut res = winresource::WindowsResource::new();
            res.set_icon(&icon_path.to_string_lossy());
            res.compile()?;
        }
    }

    Ok(())
}
