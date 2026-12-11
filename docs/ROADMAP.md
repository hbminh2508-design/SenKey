# SenKey Roadmap (`docs/ROADMAP.md`)

## v0.1.0 — Rust-First Core, TSF Foundation, Smart Gaming & Verification Harness (Current Release)
- [x] Research `x-unikey-1.0.4`, `Uk362`, `uvconv-1.1.3b`, and Windows 10/11 SourceForge bug reports (`docs/BUGS.md`)
- [x] Per-file license audit (`docs/LICENSES.md`) and verbatim upstream isolation (`upstream/`)
- [x] **Phase 1 — Rust Native Engine & C++ Reference**:
  - `crates/senkey-engine` (`#![forbid(unsafe_code)]`; Telex, VNI, Simple Telex, VIQR, MsVi, Custom keymaps; NFC & NFD; classic/modern tone; spell check; English restore; dynamic macro table)
  - `tests/cpp-ref` (unmodified C++ X-UniKey 1.0.4 & UVConverter 1.1.3b reference wrappers)
- [x] **Phase 2 — Encoding Converter & Differential Verification**:
  - `crates/senkey-converter` (`#![forbid(unsafe_code)]`; all 19 charsets from UVConverter)
  - `tests/differential` (keystroke-by-keystroke Rust vs C++ engine & 19-charset converter parity + round-trip verification)
- [x] **Phase 3 — Smart Gaming Mode, Settings, IPC, Regression & Fuzzing**:
  - `crates/senkey-gaming` (`#![forbid(unsafe_code)]`; non-invasive context & key-hold guard, default profiles for Valorant, LoL, Roblox, Minecraft, CS2, GTA V, and additional titles)
  - `crates/senkey-settings` (atomic TOML config, per-app persistence, SHA-256 backup/restore, IME/layout conflict detector, GitHub Releases SemVer + SHA-256 updater verifier, Named Pipe IPC `\\.\pipe\SenKey.Control.v1`, non-admin HKCU autostart, panic-safe C ABI `senkey_ffi.h`)
  - `tests/regression` & `tests/fuzz` (`proptest` fuzzing)
- [x] **Phase 4 — Native TSF COM DLL, Tray Host & Windows Cross-Compile**:
  - `crates/senkey-tsf` (`ITfTextInputProcessorEx`, `ITfKeyEventSink`, `ITfThreadMgrEventSink`, `ITfCompositionSink`, `ITfEditSession`, `ITfLangBarItemButton`, `DllRegisterServer`/`DllUnregisterServer` with HKLM->HKCU fallback, zero WinUI/WebView/clipboard imports)
  - `crates/senkey-tray` (blocking `GetMessageW` tray host, hotkey, single-instance Mutex, Named Pipe IPC server, `crash.json` watchdog with restart-loop guard)
  - Cross-compiled `x86_64-pc-windows-gnu` PE binaries & audited export/import tables via `objdump`
- [x] **Phase 5 — Native WinUI 3 UI, Installer & CI (Code + Static Validation Complete)**:
  - `ui/SenKey.WinUI/` (C++/WinRT + WinUI 3, Mica backdrop, Fluent blue Light/Dark themes, 10 Vietnamese pages wired to `SenKeyBridge` & IPC, x64 & ARM64 `.sln`/`.vcxproj`)
  - `installer/` (WiX v4 MSI, Inno Setup, safe TSF PowerShell scripts, x64/ARM64 build pipeline)
  - `.github/workflows/ci.yml`
  - *Pending Windows host*: native MSBuild/CppWinRT compilation and runtime launch of `SenKey.WinUI.exe`
- [x] **Phase 6 — Benchmarks & v0.1 Release Docs**:
  - `benchmarks/` (Criterion Rust vs C++ engine & converter benchmarks)
  - `README.md`, `CHANGELOG.md`, `docs/USER_GUIDE.md`

---

## v0.2.0 — Windows 11 Hardware Compatibility Matrix & Live Game Verification
- [ ] Native `windows-latest` CI & manual testing on physical Windows 11 x64 and ARM64 devices
- [ ] MSBuild compilation & runtime UI walkthrough of `SenKey.WinUI.exe` (x64 & ARM64)
- [ ] Live TSF verification across priority targets: WinUI 3, UWP, Win32, WPF, WinForms, Windows Settings, New Notepad, File Explorer, Windows Search, Windows Terminal, Microsoft Office, Chrome/Edge/Firefox, VS Code/Antigravity, Discord
- [ ] Live Smart Gaming Mode verification in Valorant, League of Legends, Roblox, Minecraft, CS2, GTA V
- [ ] Live ETW / Windows Performance Analyzer profiling (< 15 MB working set RAM, ~0% idle CPU)
- [ ] UI Automation / TSF context telemetry tuning for automatic in-game chat box detection

---

## v0.3.0 — Advanced Ergonomics & Ecosystem
- [ ] Candidate/tooltip popup via TSF UIElement (`ITfUIElement`) for macro & spell-hint preview
- [ ] Rich clipboard / document conversion UI tools (clean-room Rust parsers, zero proprietary DLLs)
- [ ] User dictionary & per-language word frequency auto-restore tuning
- [ ] Code signing pipeline for MSI, `senkey_tsf.dll`, `senkey-tray.exe`, and `SenKey.WinUI.exe`

---

## v1.0.0 — Production Release
- [ ] Signed Windows 11 x64 + ARM64 installers & WinGet manifest
- [ ] Automated GitHub Releases SHA-256 updates verified end-to-end on Windows 11
- [ ] Full accessibility (Narrator / High Contrast) audit of `SenKey.WinUI`
