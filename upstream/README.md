# Upstream Reference Sources (Read-Only)

This directory holds verbatim copies of the three upstream reference archives supplied for SenKey v0.1 research, differential testing, and C++ reference benchmarking. **Do not modify files inside these subdirectories** and **never redistribute proprietary binaries from `Uk362/`**.

| Directory | Source Archive | Role in SenKey | License Summary |
|---|---|---|---|
| `x-unikey-1.0.4/` | `x-unikey-1.0.4.tar.bz2` | Core Vietnamese engine (`src/ukengine/`) ported to `crates/senkey-engine` and compiled unmodified into `tests/cpp-ref` for differential testing and benchmarks. | Mixed LGPL-2.0-or-later (`src/ukengine/`, `src/gui/`) and GPL-2.0-or-later (`keycons.h`, `src/vnconv/`). |
| `uvconv/` | `uvconv-src-1.1.3b.zip` | Vietnamese charset conversion library (`vnconv/`) ported to `crates/senkey-converter` and compiled into `tests/cpp-ref` for differential testing and benchmarks. | GPL-2.0-or-later (`vnconv/*.cpp`, `vnconv/*.h`, `uvconvert/*`). |
| `Uk362/` | `Uk362src.zip` | Architecture reference for legacy Windows `WH_GETMESSAGE` / `keybd_event` hook pitfalls (`keyhook/`) and user preferences (`newkey/userpref.h`). | **Mixed**: GPL-2.0-or-later C++ files, `license.txt` non-commercial notice, and **proprietary closed-source binaries (`rtfio/rtfio.dll`, `rtfio/rtfio.lib`, `release/rtfio.dll`, `urelease/rtfio.dll`) — strictly excluded from all builds and releases.** |

See `../docs/LICENSES.md` for the complete file-by-file license audit.
