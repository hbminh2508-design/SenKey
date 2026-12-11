<p align="center">
  <img src="assets/senkey-logo.png" alt="SenKey Logo" width="140" />
</p>

<h1 align="center">SenKey (v0.1.2)</h1>

**Bộ gõ tiếng Việt mã nguồn mở thế hệ mới dành cho Windows 11**, xây dựng theo kiến trúc **Rust-first**, sử dụng **Windows Text Services Framework (TSF)** nguyên bản, **Smart Gaming Mode** không xâm lấn, và giao diện cài đặt **C++/WinRT + WinUI 3** theo phong cách Windows 11 Settings.

SenKey kế thừa thuật toán bỏ dấu và bảng chuyển mã đã được kiểm chứng từ **X-UniKey 1.0.4** và **UVConverter 1.1.3b** (tác giả Phạm Kim Long), nhưng viết lại hoàn toàn lõi xử lý bằng **Rust ổn định an toàn bộ nhớ (`#![forbid(unsafe_code)]`)**, loại bỏ cơ chế global `WH_GETMESSAGE` hook, `keybd_event(VK_BACK)` giả lập và ép clipboard truyền thống.

---

## Điểm nổi bật về kiến trúc

1. **Rust-first Core (`#![forbid(unsafe_code)]`)**:
   - `crates/senkey-engine`: Động cơ Telex, VNI, Simple Telex, VIQR, MS-VI, Custom KeyMap; xuất Unicode dựng sẵn (NFC) và tổ hợp (NFD); quy tắc dấu mới/cũ; kiểm tra chính tả; tự động khôi phục từ tiếng Anh; bảng gõ tắt không giới hạn 1024 mục với `smart_case`. Đã sửa các lỗi gốc của X-UniKey 1.0.4 (xung đột biến `static usedAsMapChar` giữa các cửa sổ, lỗi bảng ISO `0xC3`, và thiếu case `UkSimpleTelex`).
   - `crates/senkey-converter`: Chuyển đổi 19 bảng mã tiếng Việt tương thích từng byte với UVConverter 1.1.3b (UTF-8, UTF-16LE, UNI-COMP, WinCP-1258, VIQR, UVIQR, TCVN3, VNI-Win, VISCII, VPS, BKHCM1/2, Vietware-F/X, ISC, VNI-Mac, NCR-DEC/HEX, UNI-CSTRING).
   - `crates/senkey-gaming`: **Smart Gaming Mode** bảo toàn trạng thái VIE khi chơi game, không biến đổi WASD/phím kỹ năng/trạng thái giữ phím, không hook hay inject tiến trình game, fail-safe về passthrough khi không xác định được ngữ cảnh TSF.
2. **Native Windows TSF (`crates/senkey-tsf` -> `senkey_tsf.dll`)**:
   - Thực thi `ITfTextInputProcessorEx`, `ITfKeyEventSink`, `ITfThreadMgrEventSink`, `ITfCompositionSink`, `ITfEditSession`, và `ITfLangBarItemButton` (`VIE`/`ENG`) thông qua `windows-rs`.
   - Hỗ trợ `Win + Space` và đăng ký trực tiếp vào danh sách bộ gõ Windows (`LANGID 0x042A`).
   - Mọi hàm export COM (`DllMain`, `DllGetClassObject`, `DllCanUnloadNow`, `DllRegisterServer`, `DllUnregisterServer`) đều bọc `catch_unwind` — tuyệt đối không để panic vượt biên giới COM/FFI.
   - **Tách biệt hoàn toàn khỏi UI**: Bảng import của `senkey_tsf.dll` chứa **0** thư viện WinUI, XAML hay WebView2.
3. **Background Tray & IPC (`crates/senkey-tray` -> `senkey-tray.exe`)**:
   - Vòng lặp `GetMessageW` thụ động (~0% CPU khi nhàn rỗi), đơn thực thể (`Local\SenKeyTrayMutex_v1`), hệ thống khôi phục crash `crash.json` giới hạn vòng lặp khởi động, Named Pipe IPC `\\.\pipe\SenKey.Control.v1`, khởi chạy `SenKey.WinUI.exe` theo yêu cầu.
4. **Native WinUI 3 Settings UI (`ui/SenKey.WinUI/`)**:
   - Giao diện C++20 / C++/WinRT + WinUI 3 nguyên bản (Mica backdrop, chủ đề Light/Dark, màu xanh dương Fluent `#0067C0` / `#4CC2FF`), 10 trang tiếng Việt kết nối trực tiếp với `senkey_settings.dll` qua C ABI (`crates/senkey-settings/include/senkey_ffi.h`) và `SenKey.Control.v1`.
   - Đóng hoàn toàn cửa sổ cài đặt không làm gián đoạn bộ gõ hay Tray.
5. **Ngoại tuyến & Riêng tư tuyệt đối**:
   - Không telemetry, không thu thập dữ liệu gõ phím, tự khởi động qua HKCU không yêu cầu quyền Administrator, cập nhật GitHub Releases chỉ kiểm tra thủ công kèm xác minh SHA-256.

---

## Kết quả đo đạc thực tế (Linux x86_64 + MinGW-w64)

### 1. Bộ kiểm thử tự động (`cargo test --workspace`)
- **`senkey-engine`**: 8 unit tests (Telex, VNI, Simple Telex, VIQR, kiểu dấu, NFC/NFD, khôi phục tiếng Anh, composition + backspace, gõ tắt `smart_case`, custom keymap).
- **`senkey-converter`**: 3 unit tests (round-trip 186 chữ cái tiếng Việt trên các bảng mã lossless, TCVN3 lowercase/uppercase, options hoa/thường/bỏ dấu).
- **`senkey-cpp-ref`**: 2 smoke tests đối chiếu wrapper C++ X-UniKey 1.0.4 & UVConverter 1.1.3b gốc.
- **`senkey-differential`**: 6 differential tests so khớp từng phím với C++ `ukengine` và từng byte trên toàn bộ 19 bảng mã với C++ `uvconv`.
- **`senkey-gaming`**: 5 unit tests (WASD, skill `w/e/r/f/d`, key-hold guard, tổ hợp phím, fail-safe ngữ cảnh `Unknown`, đủ 6 game ưu tiên).
- **`senkey-settings`**: 7 unit tests (atomic TOML save/reload, per-app persistence, SHA-256 backup/tamper check, conflict analysis, SemVer + SHA-256 updater, HKCU command quoting, Named Pipe framing, FFI `catch_unwind`).
- **`senkey-tsf`**: 4 unit tests cho state machine `TsfSessionController` (TSF composition không gửi Backspace giả lập, Backspace trong/ngoài composition, Ctrl+Z/macro/per-app, Smart Gaming Mode).
- **`senkey-tray`**: 3 unit tests (IPC state dispatch + TOML reload, `crash.json`, `RestartGuard`).
- **`senkey-regression`**: 16 regression tests ánh xạ trực tiếp tới các lỗi Windows 10/11 trong `docs/BUGS.md`.
- **`senkey-fuzz`**: 4 `proptest` fuzz suites (chuỗi Unicode bất kỳ, byte ngẫu nhiên converter, lossless round-trip, parser gõ tắt/TOML/IPC & gaming).
- **Tổng cộng**: **58/58 test passed, 0 failed**.

### 2. Benchmark Rust vs C++ gốc (`cargo bench -p senkey-benchmarks`)
Đo bằng Criterion 0.8 (`--sample-size 20 --warm-up-time 1 --measurement-time 2`, cùng bản biên dịch tối ưu hóa trên máy chủ Linux x86_64):

| Bài đo | Rust (`senkey-*`) | C++ gốc (`upstream`) | Tỷ lệ |
| :--- | :---: | :---: | :---: |
| Gõ chuỗi Telex 155 byte (`engine_telex_corpus`) | **16.604 µs** (8.90 MiB/s) | 18.959 µs (7.80 MiB/s) | **1.14x nhanh hơn** |
| Chuyển UTF-8 → VNI-Win (`converter_throughput`) | **71.550 µs** (36.25 MiB/s) | 91.181 µs (28.45 MiB/s) | **1.27x nhanh hơn** |
| Chuyển UTF-8 → TCVN3 (`converter_throughput`) | **59.191 µs** (43.82 MiB/s) | 87.497 µs (29.65 MiB/s) | **1.48x nhanh hơn** |
| Chuyển UTF-8 → VIQR (`converter_throughput`) | **108.76 µs** (23.85 MiB/s) | 203.28 µs (12.76 MiB/s) | **1.87x nhanh hơn** |

### 3. Kích thước binary PE Windows x64 (`x86_64-pc-windows-gnu`, `release`, stripped)
- `senkey_tsf.dll`: **2,342,400 bytes** (~2.23 MiB)
- `senkey_settings.dll`: **2,052,608 bytes** (~1.96 MiB)
- `senkey-tray.exe`: **1,344,512 bytes** (~1.28 MiB)

---

## Ma trận trạng thái kiểm chứng (Verification Status Matrix)

| Hạng mục | Trạng thái | Ghi chú thực tế |
| :--- | :---: | :--- |
| Lõi Rust engine, converter, gaming, settings, IPC, FFI, TSF session & tray logic | **Đã kiểm thử (Verified)** | 58/58 test, differential parity với C++, 16 regression tests, 4 proptest fuzz suites, Clippy `-D warnings` trên host & target Windows x64 |
| Biên dịch PE x64 (`senkey_tsf.dll`, `senkey-tray.exe`, `senkey_settings.dll`) | **Đã kiểm thử (Verified)** | Cross-compile thành công qua `x86_64-pc-windows-gnu`; `objdump -p` xác nhận đủ 4 COM exports và 0 import WinUI/WebView |
| Benchmark hiệu năng Rust vs C++ gốc | **Đã kiểm thử (Verified)** | Criterion 0.8 đo trực tiếp trên Linux x86_64 |
| Kiểm tra tĩnh dự án WinUI 3, WiX `.wxs`, Manifest, C FFI & CI YAML | **Đã kiểm thử (Verified)** | 16/16 tệp XML/XAML hợp lệ, 15/15 ký hiệu `senkey_*` khớp `senkey_ffi.h`, `gcc -Wall -Wextra -Werror` sạch |
| Biên dịch MSBuild C++/WinRT `SenKey.WinUI.exe` (x64 & ARM64) | **Chưa kiểm thử thực tế trên Windows** | Cần môi trường Windows 11 + Visual Studio 2022 + Windows App SDK 1.6 |
| Đăng ký `regsvr32 senkey_tsf.dll` & chuyển đổi `Win + Space` trên Windows 11 | **Chưa kiểm thử thực tế trên Windows** | Cần kiểm chứng trực tiếp trên hệ điều hành Windows 11 |
| Tương thích 13 nhóm ứng dụng (WinUI 3, UWP, Win32, WPF, WinForms, Settings, Notepad, Explorer, Search, Terminal, Office, Chrome/Edge/Firefox, VS Code/Antigravity, Discord) | **Chưa kiểm thử thực tế trên Windows** | Mới kiểm thử logic TSF qua mô phỏng `MockTsfDoc`; cần kiểm thử tay trên từng ứng dụng Windows 11 |
| Kiểm thử trực tiếp game (Valorant, LoL, Roblox, Minecraft, CS2, GTA V) & đo RAM/CPU thực tế (< 15 MB) | **Chưa kiểm thử thực tế trên Windows** | Smart Gaming Mode mới kiểm chứng qua unit/regression tests; cần máy Windows 11 có GPU & game/anti-cheat thực tế |

---

## Hướng dẫn build & chạy kiểm thử

### Trên Linux (Kiểm thử, Benchmark & Cross-compile PE x64)
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo bench -p senkey-benchmarks -- --sample-size 20 --warm-up-time 1 --measurement-time 2
cargo build --release --target x86_64-pc-windows-gnu -p senkey-tsf -p senkey-tray -p senkey-settings
```

### Trên Windows 11 (x64 hoặc ARM64 — Rust + WinUI 3 + Installer)
```powershell
# Mở Developer PowerShell for VS 2022
.\installer\build-windows.ps1 -Arch x64
# Hoặc ARM64:
.\installer\build-windows.ps1 -Arch ARM64

# Đăng ký TSF & khởi chạy Tray từ gói dist:
.\installer\dist\x64\register-tsf.ps1
Start-Process .\installer\dist\x64\senkey-tray.exe
```

## Giấy phép & Tài liệu liên quan
- Phát hành theo giấy phép **GNU General Public License v3.0 or later ([LICENSE](LICENSE))**.
- Tham khảo kiểm toán giấy phép từng tệp gốc tại [`docs/LICENSES.md`](docs/LICENSES.md), kiến trúc tại [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md), bảng lỗi tại [`docs/BUGS.md`](docs/BUGS.md), và hướng dẫn sử dụng tại [`docs/USER_GUIDE.md`](docs/USER_GUIDE.md).
