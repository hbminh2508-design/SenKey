# SenKey Roadmap (`docs/ROADMAP.md`)

## v0.1.0 — Rust-First Core, TSF Foundation, Smart Gaming & Verification Harness (Current Milestone)
- [x] Research `x-unikey-1.0.4`, `Uk362`, `uvconv-1.1.3b`, and Windows 10/11 SourceForge bug reports
- [x] Per-file license audit (`docs/LICENSES.md`) and verbatim upstream isolation (`upstream/`)
- [ ] **Phase 1 — Rust Native Engine & C++ Reference**:
  - `crates/senkey-engine` (Telex, VNI, Simple Telex, VIQR, MsVi, Custom keymaps; NFC & NFD; classic/modern tone; spell check; English restore; dynamic macro table)
  - `tests/cpp-ref` (unmodified C++ X-UniKey & UVConverter reference wrappers)
- [ ] **Phase 2 — Encoding Converter & Differential Verification**:
  - `crates/senkey-converter` (all 18 charsets from UVConverter)
  - `tests/differential` (Rust vs C++ engine & converter parity + round-trip verification)
- [ ] **Phase 3 — Smart Gaming Mode, Settings, IPC, Regression & Fuzzing**:
  - `crates/senkey-gaming` (non-invasive context & key-hold guard, built-in Valorant/LoL/Roblox/Minecraft/CS2/GTA V profiles)
  - `crates/senkey-settings` (TOML config, per-app persistence, backup/restore, conflict detector, GitHub Releases SHA-256 updater, Named Pipe IPC, panic-safe C ABI `senkey_ffi.h`)
  - `tests/regression` & `tests/fuzz`
- [ ] **Phase 4 — Native TSF COM DLL, Tray Host & Windows Cross-Compile**:
  - `crates/senkey-tsf` (`ITfTextInputProcessorEx`, `ITfKeyEventSink`, `ITfEditSession`, `ITfLangBarItemButton`, `DllRegisterServer`)
  - `crates/senkey-tray` (event-driven tray host, hotkeys, IPC server, crash recovery)
  - Verify `x86_64-pc-windows-gnu` PE compilation & export/import table audit
- [ ] **Phase 5 — Native WinUI 3 UI, Installer & CI**:
  - `ui/SenKey.WinUI/` (C++/WinRT + WinUI 3, Mica, Light/Dark, 10 Windows 11 Settings pages)
  - `installer/` (WiX v4 MSI, Inno Setup, safe TSF PowerShell scripts, x64 + ARM64 build pipeline)
  - `.github/workflows/ci.yml`
- [ ] **Phase 6 — Benchmarks & v0.1 Release Docs**:
  - `benchmarks/` (Criterion Rust vs C++ engine & converter benchmarks)
  - `README.md`, `CHANGELOG.md`, `docs/USER_GUIDE.md`

---

## v0.2.0 — Windows 11 Hardware Compatibility Matrix & Live Game Verification
- [ ] Native `windows-latest` CI & manual testing on physical Windows 11 x64 (24H2) and Snapdragon X ARM64 devices
- [ ] Live TSF verification across all 13 priority targets: WinUI 3, UWP, Win32, WPF, WinForms, Windows Settings, New Notepad, File Explorer, Windows Search, Windows Terminal, Microsoft Office, Chrome/Edge/Firefox, VS Code/Antigravity, Discord
- [ ] Live Smart Gaming Mode verification in Valorant, League of Legends, Roblox, Minecraft, CS2, GTA V
- [ ] Live ETW / Windows Performance Analyzer profiling (< 15 MB RAM, < 0.1% idle CPU)
- [ ] UI Automation / TSF context telemetry integration for automatic in-game chat box detection

---

## v0.3.0 — Advanced Ergonomics & Ecosystem
- [ ] Candidate/tooltip popup via TSF UIElement (`ITfUIElement`) for macro & spell-hint preview
- [ ] Rich clipboard / document conversion UI tools (plain text & RTF-safe Rust parser — clean-room, zero proprietary DLLs)
- [ ] User dictionary & per-language word frequency auto-restore tuning
- [ ] Code signing pipeline for MSI, `senkey_tsf.dll`, `senkey-tray.exe`, and `SenKey.WinUI.exe`

---

## v1.0.0 — Production Release
- [ ] Signed Windows 11 x64 + ARM64 installers & WinGet manifest
- [ ] Automated GitHub Releases delta/SHA-256 updates verified end-to-end on Windows 11
- [ ] Full accessibility (Narrator / High Contrast) audit of `SenKey.WinUI`
