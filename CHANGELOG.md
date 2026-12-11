# Changelog

Tất cả các thay đổi đáng chú ý của dự án **SenKey** đều được ghi nhận tại đây theo quy chuẩn [Keep a Changelog](https://keepachangelog.com/) và [Semantic Versioning](https://semver.org/).

## [0.1.1] - 2026-12-11

- Áp dụng kiểu gõ đã lưu khi quay lại ứng dụng đang mở. Nếu đang nhập dở, từ tiếp theo sẽ dùng kiểu gõ mới.
- Tôn trọng thiết lập ghi nhớ theo ứng dụng và hiển thị kiểu gõ riêng đã lưu.
- Làm gọn Tổng quan, gom tùy chọn nhập liệu nâng cao và thêm câu mẫu để thử Telex hoặc VNI.
- Cập nhật logo SenKey trên cửa sổ, biểu tượng ứng dụng và tài liệu.

## [0.1.2] - 2026-12-11

- Khôi phục phím tắt `Ctrl+Shift` để chuyển ENG/VIE ngay trong TSF của SenKey, dùng engine UniKey của SenKey.
- Lưu trạng thái ENG/VIE khi đổi bằng phím tắt, biểu tượng khay hoặc menu khay và đồng bộ lại với cấu hình.
- Đồng bộ số phiên bản ứng dụng và bộ cài lên 0.1.2.

## [0.1.0] - 2026-12-11

### Đã thêm mới (Added)
- **Kiến trúc Rust-first Workspace**:
  - `senkey-engine`: Chuyển thể toàn bộ thuật toán bỏ dấu tiếng Việt X-UniKey 1.0.4 sang Rust an toàn bộ nhớ (`#![forbid(unsafe_code)]`), hỗ trợ Telex, VNI, Simple Telex, VIQR, MS-VI, Custom KeyMap, Unicode dựng sẵn (NFC) và tổ hợp (NFD), quy tắc dấu kiểu mới/cũ, kiểm tra chính tả, tự động khôi phục từ tiếng Anh, và bảng gõ tắt `MacroTable` linh hoạt kèm `smart_case`.
  - `senkey-converter`: Chuyển thể 19 bảng mã tiếng Việt từ UVConverter 1.1.3b sang Rust an toàn bộ nhớ (`#![forbid(unsafe_code)]`), bổ sung kiểm thử round-trip cho các bảng mã không mất dữ liệu.
  - `senkey-gaming`: Smart Gaming Mode bảo toàn trạng thái VIE mà không biến đổi phím WASD, phím kỹ năng, phím giữ (`KeyHoldGuard`), và tổ hợp phím; cấu hình mặc định cho Valorant, League of Legends, Roblox, Minecraft, CS2, GTA V và cho phép tùy biến theo tiến trình.
  - `senkey-settings`: Quản lý cấu hình TOML ghi nguyên tử, lưu trạng thái theo từng ứng dụng (`per_app`), sao lưu/khôi phục kèm SHA-256, phát hiện xung đột bộ gõ cũ và bàn phím tiếng Việt mặc định của Windows, kiểm tra cập nhật GitHub Releases kèm xác minh SHA-256 (offline mặc định), tự khởi động HKCU không cần Admin, giao thức IPC Named Pipe (`\\.\pipe\SenKey.Control.v1`), và tầng C ABI chống panic (`senkey_ffi.h`).
  - `senkey-tsf`: Máy chủ COM TSF (`senkey_tsf.dll`) triển khai `ITfTextInputProcessorEx`, `ITfKeyEventSink`, `ITfThreadMgrEventSink`, `ITfCompositionSink`, `ITfEditSession`, và `ITfLangBarItemButton`, tách biệt hoàn toàn khỏi WinUI/WebView/clipboard.
  - `senkey-tray`: Tiến trình nền System Tray (`senkey-tray.exe`) thuần sự kiện (`GetMessageW`), hotkey chuyển nhanh, bảo vệ đơn thực thể, IPC server, và watchdog khôi phục lỗi (`crash.json`).
- **Giao diện WinUI 3 & Bộ cài đặt**:
  - `ui/SenKey.WinUI/`: Ứng dụng C++20 / C++/WinRT + WinUI 3 hỗ trợ x64 & ARM64 với nền Mica, chủ đề Sáng/Tối, màu xanh dương Fluent, và 10 trang cài đặt hoàn chỉnh.
  - `installer/`: Kịch bản WiX v4 MSI (`SenKey.wxs`), Inno Setup (`SenKey.iss`), PowerShell đăng ký/gỡ bỏ TSF an toàn (`register-tsf.ps1`, `unregister-tsf.ps1`), và script build Windows (`build-windows.ps1`).
- **Hệ thống kiểm thử & Benchmark**:
  - `tests/cpp-ref`, `tests/differential`, `tests/regression` (16 ca lỗi Windows 10/11), `tests/fuzz` (`proptest`), và `benchmarks/` (Criterion Rust vs C++).
  - Tài liệu kiểm toán giấy phép `docs/LICENSES.md`, kiến trúc `docs/ARCHITECTURE.md`, phân tích lỗi `docs/BUGS.md`, và hướng dẫn sử dụng `docs/USER_GUIDE.md`.

### Đã sửa từ kiến trúc gốc (Fixed vs Legacy)
- Loại bỏ lỗi biến tĩnh `usedAsMapChar` dùng chung gây nhiễu ký tự `w` giữa các cửa sổ khác nhau trong `x-unikey 1.0.4`.
- Sửa lỗi trùng mã `0xC2` (thay bằng `0xC3 -> A4`) và bổ sung nhánh `UkSimpleTelex` bị bỏ sót trong `inputproc.cpp`.
- Loại bỏ hoàn toàn cơ chế hook `WH_GETMESSAGE`, chèn Backspace giả lập và chiếm dụng clipboard khỏi đường dẫn nhập liệu chính.
