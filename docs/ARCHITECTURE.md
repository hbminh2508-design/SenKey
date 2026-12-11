# SenKey Architecture (`docs/ARCHITECTURE.md`)

**SenKey v0.1** is a modern, open-source Vietnamese Input Method Editor (IME) for **Windows 11 (x64 & ARM64)**. It preserves the proven Vietnamese syllable, tone, macro, and encoding rules of **X-UniKey 1.0.4** and **UVConverter 1.1.3b**, re-engineered into a **Rust-first**, memory-safe, process-isolated **Text Services Framework (TSF)** architecture paired with a native **C++/WinRT + WinUI 3** settings application.

---

## 1. Core Architectural Principles

1. **Rust-First Safety**: `senkey-engine`, `senkey-converter`, `senkey-gaming`, `senkey-settings`, `senkey-tsf`, and `senkey-tray` are written in Stable Rust (`edition = "2021"`, MSRV `1.82`). Pure logic crates (`senkey-engine`, `senkey-converter`, `senkey-gaming`, and TSF session state) enforce `#![forbid(unsafe_code)]`.
2. **TSF-First Input (No Global Hooks, No Fake Backspaces, No Clipboard Hijack)**:
   - Legacy UniKey injected a global `WH_GETMESSAGE` DLL (`keyhook.dll`), simulated `VK_BACK` via `keybd_event()`, and hijacked the Windows clipboard.
   - SenKey replaces this entirely with a native COM in-process TSF Text Input Processor (`senkey_tsf.dll`) registered under Vietnamese (`vi-VN`, `0x042A`), integrated natively into `Win + Space` and the Windows 11 language bar.
   - Active syllables live inside an `ITfComposition` span owned by SenKey and are updated atomically via `ITfEditSession`, eliminating lost/duplicated characters in Notepad, Chrome/Edge/Brave Omnibox, Firefox, Terminal, Office, and Electron/WebView apps.
3. **Strict UI / TSF Process Isolation**:
   - `senkey_tsf.dll` **never** loads WinUI 3, Windows App SDK, XAML, WebView2, or any GUI toolkit.
   - `SenKey.WinUI.exe` runs as an independent on-demand settings executable communicating with Rust via a panic-safe C ABI (`senkey_settings.dll`, `senkey_ffi.h`) and with the background `senkey-tray.exe` via Named Pipe IPC (`\\.\pipe\SenKey.Control.v1`).
   - Closing `SenKey.WinUI.exe` unloads 100% of UI memory without interrupting typing or system tray operation.
4. **Panic-Safe FFI & COM Boundaries**:
   - All `extern "C"` (C ABI) and `extern "system"` (COM/Win32) entry points wrap execution inside `std::panic::catch_unwind` and return error codes / `E_FAIL` rather than unwinding across ABI boundaries.
5. **Fail-Safe Smart Gaming Mode**:
   - Never injects into game processes and never hooks or bypasses anti-cheat drivers (e.g., Riot Vanguard, EAC, VAC).
   - Evaluates foreground process policy, key-hold state (`KeyHoldGuard`), and available TSF/UI text-input context (`EditableIme` vs `Gameplay` vs `Unknown`).
   - When context is unknown or gameplay movement keys (`WASD`, held skills, modifier combos) are active, raw hardware scancodes pass straight through untouched while preserving logical `VIE` state for chat.
6. **100% Offline & Zero Telemetry**:
   - Never logs, transmits, or persists typed user text.
   - Update checks against GitHub Releases are strictly user-initiated or explicitly opted-in and verify SHA-256 digests before applying.

---

## 2. System Topology & Process Isolation

```
┌───────────────────────────────────────────────────────────────────────────┐
│ Target Windows 11 Applications (x64 / ARM64)                              │
│  Notepad · Edge · Chrome · Firefox · Office · Terminal · VS Code · Games  │
│                                                                           │
│   ┌───────────────────────────────────────────────────────────────────┐   │
│   │ senkey_tsf.dll (In-Process COM TSF TIP — Rust + windows-rs)       │   │
│   │  • ITfTextInputProcessorEx / ITfKeyEventSink / ITfEditSession     │   │
│   │  • senkey-engine (Telex/VNI/SimpleTelex/VIQR, NFC/NFD, Macros)    │   │
│   │  • senkey-gaming (Smart Gaming Mode & KeyHoldGuard)               │   │
│   │  • ZERO WinUI / XAML / WebView dependencies                       │   │
│   └───────────────────────────────▲───────────────────────────────────┘   │
└───────────────────────────────────┼───────────────────────────────────────┘
                                    │ Read config / Named Pipe updates
┌───────────────────────────────────▼───────────────────────────────────────┐
│ senkey-tray.exe (Lightweight Background Host — Rust + Win32)             │
│  • Event-driven GetMessageW loop (~0% idle CPU, <15 MB RAM target)        │
│  • Shell_NotifyIconW Tray + Non-hook RegisterHotKey shortcuts             │
│  • Named Pipe IPC Server (\\.\pipe\SenKey.Control.v1, user-SID ACL)       │
│  • Crash recovery watchdog + per-app config persistence                   │
└───────────────────────────────────▲───────────────────────────────────────┘
                                    │ Named Pipe IPC + senkey_settings.dll
┌───────────────────────────────────▼───────────────────────────────────────┐
│ SenKey.WinUI.exe (On-Demand Settings UI — C++/WinRT + WinUI 3)            │
│  • Native Fluent Design / Mica / Light & Dark Mode / Blue Accent #0078D4  │
│  • 10 Windows 11 Settings pages (Overview -> About)                       │
│  • Can be closed completely at any time without affecting typing          │
└───────────────────────────────────────────────────────────────────────────┘
```

---

## 3. Cargo Workspace Crates

| Crate | Purpose | `unsafe` Policy | Key Dependencies |
|---|---|---|---|
| `crates/senkey-engine` | Core Vietnamese processor (Telex, VNI, Simple Telex, VIQR, MsVi, custom keymaps), NFC/NFD output, spell checker, English restore, dynamic macro engine | `#![forbid(unsafe_code)]` | `std` only |
| `crates/senkey-converter` | Full 18-charset Vietnamese text & file encoding converter ported from `uvconv` | `#![forbid(unsafe_code)]` | `std`, `thiserror` |
| `crates/senkey-gaming` | Smart Gaming Mode policy engine, `KeyHoldGuard`, per-game profiles | `#![forbid(unsafe_code)]` | `serde`, `senkey-engine` |
| `crates/senkey-settings` | TOML config persistence, per-app state, backup/restore, conflict detector, GitHub updater (SHA-256), Named Pipe IPC codec, panic-safe C ABI (`senkey_ffi.h`) | Strictly audited FFI boundary (`catch_unwind`) | `serde`, `toml`, `serde_json`, `sha2`, `semver`, `windows` (Win32 cfg) |
| `crates/senkey-tsf` | Windows TSF COM DLL (`cdylib`) implementing `ITfTextInputProcessorEx`, `ITfKeyEventSink`, `ITfThreadMgrEventSink`, `ITfEditSession`, `ITfLangBarItemButton`, `DllRegisterServer`; `session.rs` is pure safe Rust | Audited COM/FFI boundary only (`session.rs` forbids `unsafe`) | `senkey-engine`, `senkey-gaming`, `senkey-settings`, `windows`, `windows-core` |
| `crates/senkey-tray` | Lightweight Windows tray host, Named Pipe IPC server, hotkey manager, crash watchdog (`senkey-tray.exe`) | Audited Win32 tray/pipe boundary | `senkey-settings`, `senkey-converter`, `windows` |

---

## 4. Verification & Reference Architecture

- **`tests/cpp-ref`**: Compiles unmodified `upstream/x-unikey-1.0.4` (`ukengine`) and `upstream/uvconv` (`vnconv` in an isolated namespace) via `cc` to serve as live ground-truth oracles.
- **`tests/differential`**: Compares Rust `SenKeyEngine` vs C++ `UkEngine` and Rust `senkey-converter` vs C++ `VnConvert` across hundreds of syllables, sentences, charsets, and edge cases.
- **`tests/regression`**: Dedicated regression suite for every reproducible UniKey Windows 10/11, game, backspace, clipboard, macro, and diacritic bug documented in `docs/BUGS.md`.
- **`tests/fuzz`**: `proptest`-driven property/fuzz testing over arbitrary Unicode/emoji/control streams and malformed configs/IPC frames.
- **`benchmarks`**: Criterion microbenchmarks comparing Rust vs C++ engine and converter latency.

---

## 5. Performance, Memory & Security Budgets

| Metric | Target | Architectural Enforcer |
|---|---|---|
| Idle CPU (`senkey-tray.exe`) | `~0%` | Blocking `GetMessageW` event loop & blocking Named Pipe wait; zero polling timers |
| Background RAM (`senkey-tray.exe`) | `< 15 MB` | No WebView, no Chromium, no .NET CLR, `lto = "thin"`, `strip = "symbols"` |
| In-app footprint (`senkey_tsf.dll`) | Minimal (< 1 MB target) | Zero GUI/WinUI libs linked; stack/small-vec syllable buffers |
| Keystroke engine latency | `< 5 µs` / keystroke | Pure lookup tables (`VnLexiName`, `VowelSeq`, `ConSeq`), zero regex, zero heap churn per key |
| Privilege requirement | Standard User | Non-admin `HKCU` autostart; per-user TSF registration option + safe MSI install |
| DLL Sideloading protection | Hardened | `SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32 \| LOAD_LIBRARY_SEARCH_APPLICATION_DIR)` |
| Crash recovery | Automatic backoff | Crash state recorded to `%LOCALAPPDATA%\SenKey\crash.json`; watchdog restarts tray with backoff cap |
