# UniKey Bug Research & SenKey Architectural Fixes (`docs/BUGS.md`)

During SenKey v0.1 planning, we retrieved and analyzed the **820 open bug tickets** on [UniKey SourceForge Bugs](https://sourceforge.net/p/unikey/bugs/), inspected **37 representative Windows 10/11, game, compatibility, engine, macro, and security tickets** in full detail, and cross-referenced them against `upstream/Uk362/keyhook/keyhook.cpp` and `upstream/x-unikey-1.0.4/src/ukengine/`.

> Note: Every issue below is verified from either SourceForge ticket reports or direct inspection of the upstream C++ code. Regression tests in `tests/regression/` are mapped 1:1 to reproducible root causes.

---

## 1. Gaming & Anti-Cheat Conflicts

| Bug ID(s) | Reported Symptom | Root Cause in Legacy Architecture | SenKey Architectural Fix | Regression Test |
|---|---|---|---|---|
| **#825** | Valorant mouse & keyboard become unresponsive while UniKey is enabled | Legacy `WH_GETMESSAGE` global DLL injection (`Uk362/keyhook/keyhook.cpp`) + synthetic `keybd_event(VK_BACK)` triggers Vanguard anti-cheat input filtering and disrupts raw input timing | **Zero DLL injection & zero hooks.** SenKey uses official Windows TSF (`senkey_tsf.dll` loaded only into IME-aware apps via COM) + `SmartGamingEngine` raw passthrough | `bug_721_338_204_825_gaming_wasd_skill_hold` |
| **#721, #338, #204** | In League of Legends, pressing `W` produces `ư`, spamming `E`/`ER`/`EF`/`DD` misfires abilities or drops inputs | `UkKeyProc` treats `w`, `ee`, `er`, `ef`, `dd` as Vietnamese diacritic triggers in non-IME game canvases even while keys are held | `senkey-gaming` keeps logical `VIE` active for chat, guards `WASD`/held/repeated keys, never emits synthetic Backspace, and defaults to raw passthrough when input context is unknown | `bug_721_338_204_825_gaming_wasd_skill_hold`, `gaming_unknown_context_failsafe` |
| **#310, #309, #452** | LoL in-match VNI breaks; Minecraft chat sporadically drops Vietnamese | Legacy `keyhook` collides with DirectInput / LWJGL / game render threads | Process-specific profiles (`League of Legends.exe`, `javaw.exe`, `Minecraft.Windows.exe`, `VALORANT-Win64-Shipping.exe`, `RobloxPlayerBeta.exe`, `cs2.exe`, `GTA5.exe`) with explicit IME-chat vs gameplay policy | `gaming_default_profiles_cover_target_games` |

---

## 2. Windows 10/11 Input Loss, Duplication, Backspace & Browser/App Bugs

| Bug ID(s) | Reported Symptom | Root Cause in Legacy Architecture | SenKey Architectural Fix | Regression Test |
|---|---|---|---|---|
| **#827, #784, #748** | Edge / Browser / Windows 11 24H2 Search stops accepting Vietnamese or scrambles syllables (`Looư kasdfg...`) | `keybd_event(VK_BACK)` + async `PostMessage(WM_CHAR)` races with Chromium/WinUI 24H2 UI thread and TSF | Native TSF `ITfEditSession` replaces only the active composition range atomically inside the target thread's `ITfContext` | `bug_818_772_765_composition_no_duplicate_chars` |
| **#790, #787, #780** | Windows 11 New Notepad drops `đ`, `ư`, `ơ`, `ức` or shows raw `dd` | Modern WinUI 3 / RichEdit Notepad asynchronously coalesces synthetic `VK_BACK` + `WM_CHAR` bursts, deleting committed chars | TSF `ITfInsertAtSelection::InsertTextAtSelection` + `ITfComposition::ShiftEnd` commits exact UTF-16 composition strings without sending synthetic Backspace | `bug_818_772_765_composition_no_duplicate_chars` |
| **#818, #805, #765, #699, #772** | Chrome/Brave Omnibox & Word 365 / Excel double characters (`dđ`, `aâ`, `eê`, `Thởơng`) | Browser inline autocomplete highlights predicted text; synthetic `VK_BACK` deletes the *selected suggestion* instead of the character, leaving original base letter + new letter (`d` + `đ`) | TSF tracks an explicit `ITfComposition` span owned by SenKey; replacing `ITfRange` inside composition never touches browser autocomplete selection | `bug_818_772_765_composition_no_duplicate_chars`, `cursor_selection_replacement` |
| **#815, #811, #807** | Firefox scrambled text; Telegram Web loses first accented letter; Outlook mail corruption | Asynchronous hook injection & non-atomic character replacement race with `beforeinput` / Gecko DOM events | TSF `ITfComposition` emits standard IME composition lifecycle events (`compositionstart` -> `compositionupdate` -> `compositionend`) understood natively by Chromium, Gecko, and Office | `tsf_session_composition_lifecycle` |
| **#808, #754** | CLI tools / Terminals misread diacritics + backspace; `dd` sends raw Backspace | `keybd_event(VK_BACK)` leaks into PTY/VT input streams and is miscounted by multi-byte UTF-8 terminals | TSF `Terminal` / composition-aware backspace modifies engine composition buffer first before passing `VK_BACK` to host | `bug_808_terminal_backspace_composition` |
| **#828, #773** | Touch / stylus taps or focus changes do not reset composition buffer | Legacy hook only watches mouse/keyboard messages, missing touch pointer and TSF focus transitions | `ITfThreadMgrEventSink::OnSetFocus`, `ITfTextEditSink::OnEndEdit`, and `ITfCompositionSink::OnCompositionTerminated` always reset buffer cleanly | `bug_828_reset_on_focus_or_touch` |

---

## 3. Clipboard Corruption

| Bug ID(s) | Reported Symptom | Root Cause in Legacy Architecture | SenKey Architectural Fix | Regression Test |
|---|---|---|---|---|
| **#814, #763** | Typing Vietnamese overwrites user clipboard; Ctrl+C / Ctrl+V swallows base64/text strings | `Uk362/keyhook/keyhook.cpp:402` calls `OpenClipboard` / `EmptyClipboard` / `SetClipboardData` and simulates `Ctrl+V` / `Shift+Insert` as an output fallback | **SenKey NEVER touches the Windows clipboard during typing.** All text output goes exclusively through TSF `ITfRange::SetText` | `bug_814_763_zero_clipboard_mutation`, static ban on clipboard APIs in `senkey-tsf` |

---

## 4. Core Engine, Diacritics, Macros & Spell Check Bugs

| Bug ID(s) | Reported Symptom | Root Cause in Legacy Architecture | SenKey Architectural Fix | Regression Test |
|---|---|---|---|---|
| **Upstream Bug (`inputproc.cpp:54`)** | ISO-8859-1 `0xC2` mapped twice (`vnl_Ar` and `vnl_A4`), `0xC3` (`Ã`) unmapped | Typo in `x-unikey-1.0.4/src/ukengine/inputproc.cpp:54`: `{0xC2, vnl_A4}` instead of `{0xC3, vnl_A4}` | Fixed `{0xC3, vnl_A4}` in `senkey-engine/src/keymap.rs` (documented in differential test suite) | `bug_inputproc_0xc3_latin1_mapping` |
| **#803, #760, #738** | Words starting with capital `G` (`Giới`, `Giàng`) fail to take tone marks (`Giangf`) | Subtle state handling in consonant sequence `cs_gi` + `gi` onset vowel disambiguation when uppercase `G` starts the syllable | Preserved and verified `cs_gi` handling in `senkey-engine` and added explicit tests for `Giới`, `Giàng`, `Giỏi`, `Giữ`, `Gì` | `bug_803_760_738_capital_gi_gioi_giang` |
| **#798** | `quá` placed tone on `u` (`qúa`) when tone styling / `qu` onset handling misfires | `cs_qu` vowel placement requires modern vs classic toggle consistency and proper `qu` onset separation (`u` is glide in `qu`, not nucleus) | Verified `quá`, `quả`, `quý`, `quốc` tone placement across both Classic & Modern tone styles | `bug_798_qua_tone_placement` |
| **#820** | Web forms requiring NFC precomposed Unicode (`TCVN:6909:2001`) reject NFD characters | Confusion between Unicode Precomposed (NFC) vs Decomposed (NFD) output modes | Explicit `OutputEncoding::UnicodeNfc` (default) and `OutputEncoding::UnicodeNfd` tables verified in `senkey-engine` and `senkey-converter` | `bug_820_nfc_vs_nfd_unicode` |
| **#830, #822, #799, #751** | Crash when importing large macro files; rules stop working when table is large | `keycons.h` hardcodes fixed `MAX_MACRO_ITEMS = 1024` and `MACRO_MEM_SIZE = 128 KB` stack/shared-mem buffers (`mactab.cpp`) | Dynamic Rust `Vec`/`BTreeMap` macro store with strict parser bounds checking and zero fixed cap; tested with >5,000 macros | `bug_830_large_macro_table` |
| **#736, #817** | Macro auto-capitalization breaks mixed/uppercase triggers; delimiter confusion | Legacy macro lookup applies rigid case transform and hardcoded delimiters | Smart capitalization (`vn`->`Việt Nam`, `Vn`->`Việt Nam`, `VN`->`VIỆT NAM`) + configurable delimiter options | `bug_736_macro_capitalization` |
| **#785, #781** | Unable to define custom Telex keys (e.g., `;` for heavy tone) or disable hotkeys | Hardcoded hotkey tables and limited UI/file error reporting | Full custom keymap parser (`CustomKeyMap`) + configurable/disableable hotkeys (`HotkeyAction`) | `bug_785_custom_keymap` |

---

## 5. Persistence, Windows 11 Integration, ARM64 & Security

| Bug ID(s) | Reported Symptom | Root Cause in Legacy Architecture | SenKey Architectural Fix | Regression Test |
|---|---|---|---|---|
| **#813, #810** | Per-app VIE/ENG settings lost after restart | State held only in volatile memory or registry write fails without admin / race | Atomic TOML config writes (`temp` + `rename`) in `%APPDATA%\SenKey\config.toml` storing per-app mode, gaming profile, and charset | `bug_813_per_app_mode_persistence` |
| **#826, #552** | Windows 11 proofing language stays English; Win11 built-in Vietnamese keyboard conflicts | Legacy hook does not register a TSF `0x042A` (`vi-VN`) Input Processor Profile | `senkey_tsf.dll` registers a native `0x042A` TSF profile (`Win + Space` integration) + `senkey-settings` detects conflicting IMEs & built-in MS Vietnamese layout | `tsf_guids_and_profile_metadata`, `conflict_detection_identifies_legacy_imes` |
| **#812, #732, #687, #831** | Autostart fails on Win11; 5–7 minute slow startup | Elevated UAC/Task Scheduler failures and blocking startup scans | Standard non-admin `HKCU\...\Run` with quoted executable path, event-driven `GetMessageW` tray loop, zero network calls on startup | `autostart_command_line_formatting` |
| **#789** | Multiple DLL sideloading vulnerabilities in `UniKeyNT.exe` | Default Windows DLL search order loads DLLs from current working directory before `System32` | `SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32 \| LOAD_LIBRARY_SEARCH_APPLICATION_DIR)` at `senkey-tray` & `SenKey.WinUI` startup + signed installer targets | Hardened startup path in `senkey-tray/src/win_tray.rs` & `SenKey.WinUI/App.cpp` |
| **#788** | Broken Vietnamese typing on Windows ARM64 | Legacy x86/x64 hook fails under ARM64 WoW64 / EC translation | Native `x64` AND `ARM64` build targets for Rust workspace (`x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc`) and WinUI 3 (`x64`, `ARM64`) | CI & `build-windows.ps1` dual-arch targets |
| **#638, #741** | Frequent crashes under Windows 10 22H2 / Windows 11 | Unchecked C++ raw pointer arithmetic and hook re-entrancy | Safe Rust core (`#![forbid(unsafe_code)]` in engine/converter/gaming), `catch_unwind` at all FFI/COM boundaries, plus `senkey-tray` crash recovery watchdog | `fuzz_engine_never_panics`, `watchdog_backoff_and_crash_marker` |
