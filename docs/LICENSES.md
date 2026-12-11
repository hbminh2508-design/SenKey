# SenKey Per-File License Audit & Compliance Guide

SenKey is licensed under the **GNU General Public License v3.0 or later (`GPL-3.0-or-later`)** (see [LICENSE](../LICENSE)).

Because SenKey derives its Vietnamese syllable/diacritic engine algorithms from `x-unikey-1.0.4` and its charset conversion tables/algorithms from `uvconv-1.1.3b`, every upstream source file was audited individually before any code or algorithm was ported into Rust.

---

## 1. Upstream File-Level Audit

### 1.1 `upstream/x-unikey-1.0.4/`

| Path / Module | Upstream Header License | Copyright | Usage in SenKey |
|---|---|---|---|
| `COPYING` | GNU Library General Public License v2 | FSF (1991) | Reference license text |
| `src/ukengine/ukengine.cpp`, `ukengine.h` | LGPL-2.0-or-later | Pham Kim Long (2000–2005) | Core algorithm ported to `senkey-engine` (GPL-3.0-or-later); unmodified in `tests/cpp-ref` |
| `src/ukengine/inputproc.cpp`, `inputproc.h` | LGPL-2.0-or-later | Pham Kim Long (2000–2005) | Keymap classifier ported to `senkey-engine` (fixing `0xC3` Latin-1 bug) |
| `src/ukengine/vnlexi.h` | LGPL-2.0-or-later | Pham Kim Long (2000–2005) | Symbol enum & sequences ported to `senkey-engine` |
| `src/ukengine/mactab.cpp`, `mactab.h` | LGPL-2.0-or-later | Pham Kim Long (2000–2005) | Macro format compatibility ported to `senkey-engine` (unbounded Vec/BTreeMap) |
| `src/ukengine/usrkeymap.cpp`, `usrkeymap.h` | LGPL-2.0-or-later | Pham Kim Long (2000–2005) | Custom keymap file parser ported to `senkey-engine` |
| `src/ukengine/keycons.h` | **GPL-2.0-or-later** | Pham Kim Long (1998–2004) | Triggers GPL compatibility obligation for derived works |
| `src/ukengine/stdafx.cpp`, `stdafx.h` | No header | — | Stub precompiled header (not ported) |
| `src/vnconv/*.cpp`, `*.h` (except `data.h`) | **GPL-2.0-or-later** | Pham Kim Long (1998–2002) | Compiled into `tests/cpp-ref` for `UkEngine` dependency |
| `src/vnconv/data.h` | No header (bundled in GPL package) | — | Compiled only inside `tests/cpp-ref` |
| `src/byteio/*` | No header | — | Not ported to Rust (`senkey-converter` uses Rust slices & `std::io`); compiled only in `tests/cpp-ref` |
| `src/gui/*`, `src/unikey-gtk/*`, `src/xim/*` | LGPL-2.0-or-later (Sun `IC.c`/`IC.h` have Sun copyright without explicit license) | Pham Kim Long / Sun Microsystems | **Not used or compiled** in SenKey |
| `src/IMdkit/*` | X Consortium / MIT-style | Various (1994) | **Not used or compiled** in SenKey |

### 1.2 `upstream/uvconv/` (UVConverter 1.1.3b)

| Path / Module | Upstream Header License | Copyright | Usage in SenKey |
|---|---|---|---|
| `gpl.txt`, `readme.txt` | GPL-2.0-or-later | Pham Kim Long | Top-level license notice |
| `vnconv/vnconv.h`, `charset.cpp`, `charset.h`, `convert.cpp`, `data.cpp`, `error.cpp`, `pattern.cpp`, `pattern.h`, `stdafx.cpp`, `stdafx.h` | **GPL-2.0-or-later** | Pham Kim Long (1998–2002) | Tables & conversion algorithm ported to `crates/senkey-converter`; compiled in `tests/cpp-ref` for differential testing |
| `vnconv/data.h` | No header (part of GPL `vnconv`) | — | Tables audited and implemented cleanly in Rust |
| `vnconv/byteio/*` | No header (`AppWizard` template) | — | **Not ported to Rust** |
| `uvconvert/uvconvert.cpp`, `prehdr.*` | GPL-2.0-or-later | Pham Kim Long (1998–2002) | Reference CLI behavior only |

### 1.3 `upstream/Uk362/` (UniKey 3.62 for Windows)

**IMPORTANT COMPLIANCE WARNING**: `Uk362/` contains **mixed licenses** and **proprietary closed-source binaries**. SenKey **never** assumes all files in `Uk362/` are GPL and **never** compiles, links, or ships any binary from `Uk362/`.

| Path / File | Status / License | Decision |
|---|---|---|
| `Uk362/license.txt` | Freeware non-commercial redistribution clause | Reference notice only; do not redistribute `Uk362` binaries |
| `Uk362/readme.txt` | States GPL for UniKey/UVConverter/vnconv EXCEPT `rtfio` | Reference only |
| `Uk362/rtfio/rtfio.dll`, `rtfio/rtfio.lib`, `release/rtfio.dll`, `urelease/rtfio.dll`, `rtfio/intrtfio.h` | **PROPRIETARY CLOSED-SOURCE BINARY** (explicitly excluded by author in `readme.txt`) | **STRICTLY FORBIDDEN** in builds, tests, or installers |
| `Uk362/keyhook/*.cpp`, `*.h` | GPL-2.0-or-later | **Read-only architecture study only** (root cause of hook/keybd_event bugs; replaced by TSF) |
| `Uk362/newkey/*.cpp`, `*.h` (except `macro.cpp`, `resource.h`, `tooldlg-temp.cpp` which lack headers) | GPL-2.0-or-later (some missing headers) | **Read-only UX/feature study only** (replaced by WinUI 3 + Rust) |
| `Uk362/newkey/res/*.ico`, `.ncb`, `.suo` | Binary assets / IDE files | **Never used** in SenKey |

---

## 2. Rust & Windows Dependencies Compatibility

All dependencies chosen in `Cargo.toml` and `ui/SenKey.WinUI/` are compatible with `GPL-3.0-or-later`:

| Dependency | License | GPL-3.0-or-later Compatible? |
|---|---|---|
| `windows`, `windows-core` (`windows-rs`) | MIT OR Apache-2.0 | Yes |
| `serde`, `serde_json`, `toml` | MIT OR Apache-2.0 | Yes |
| `sha2` | MIT OR Apache-2.0 | Yes |
| `semver`, `thiserror`, `tracing` | MIT OR Apache-2.0 | Yes |
| `cc` (build dep), `proptest`, `criterion` (dev/bench dep) | MIT OR Apache-2.0 | Yes |
| Windows App SDK / C++/WinRT headers | Microsoft Software License / MIT (`cppwinrt`) | Yes (links against OS/runtime Windows App SDK system/framework packages) |

---

## 3. Licensing Rules for Contributors

1. **Upstream license preservation**: Derived files in `senkey-engine` and `senkey-converter` retain attribution to Pham Kim Long (`UniKey / x-unikey / UVConverter`) alongside GPL-3.0-or-later headers.
2. **GPLv2-or-later -> GPLv3-or-later**: All `x-unikey` and `uvconv` source files carry *"version 2 of the License, or (at your option) any later version"*, allowing clean combination under `GPL-3.0-or-later` and compatibility with Apache-2.0 Rust crates.
3. **Zero proprietary binaries**: CI and release packaging scripts verify that `rtfio.dll` / `rtfio.lib` never appear anywhere in build outputs or installers.
