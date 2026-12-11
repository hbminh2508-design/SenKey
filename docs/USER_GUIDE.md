# Hướng dẫn sử dụng SenKey (`docs/USER_GUIDE.md`)

## 1. Cài đặt và kích hoạt trên Windows 11
1. Giải nén bản phát hành (x64 hoặc ARM64) hoặc chạy bộ cài đặt WiX MSI / Inno Setup.
2. Nếu cài thủ công từ thư mục `dist`, mở PowerShell và chạy:
   ```powershell
   .\register-tsf.ps1
   Start-Process .\senkey-tray.exe
   ```
   *(Nếu máy chưa chạy với quyền Administrator, `senkey_tsf.dll` sẽ tự động đăng ký vào nhánh `HKCU\Software\Classes\CLSID` cho người dùng hiện tại.)*
3. Nhấn tổ hợp **`Win + Space`** để chọn **SenKey Vietnamese** trong danh sách bộ gõ hệ thống Windows 11.

## 2. Chuyển chế độ & Kiểu gõ
- Nhấn vào biểu tượng **SenKey** ở khay hệ thống (System Tray) hoặc nút `VIE`/`ENG` trên Language Bar để chuyển đổi Tiếng Việt / Tiếng Anh.
- Trong ứng dụng **SenKey Cài đặt** (`SenKey.WinUI.exe`), vào mục **Nhập liệu** để chọn:
  - **Telex**, **VNI**, **Simple Telex**, **VIQR**, **MS-VI**, hoặc **Custom KeyMap**.
  - Bảng mã **Unicode dựng sẵn (NFC)** *(khuyên dùng cho mọi ứng dụng hiện đại)* hoặc **Unicode tổ hợp (NFD)**.
  - Quy tắc dấu **Kiểu cũ (`hòa, thủy`)** hoặc **Kiểu mới (`hoà, thuỷ`)**.
  - Kiểm tra chính tả tiếng Việt và tự động khôi phục từ tiếng Anh khi gõ tiếng Anh lẫn trong văn bản.

## 3. Smart Gaming Mode
- Mục đích: Cho phép bạn **giữ nguyên trạng thái `VIE`**, không cần tắt bộ gõ khi chơi game.
- Cơ chế bảo vệ:
  - Khi tiến trình trò chơi không cung cấp ngữ cảnh nhập văn bản (`Gameplay` hoặc `Unknown`), SenKey tự động **truyền thẳng phím thô** (`PassthroughRaw`) — không biến đổi `WASD`, phím kỹ năng (`W/E/R/F/D`), không cắt trạng thái giữ phím và **không gửi Backspace giả lập**.
  - Tuyệt đối không hook hay inject DLL vào tiến trình game và không can thiệp anti-cheat.
  - Khi mở khung chat hỗ trợ IME (TSF `EditableIme`), bạn gõ tiếng Việt bình thường; nếu giữ đè phím di chuyển hoặc bấm tổ hợp `Ctrl/Alt/Win`, cơ chế bảo vệ giữ phím lập tức trả về phím thô.
- Bạn có thể cấu hình riêng từng `.exe` (Valorant, League of Legends, Roblox, Minecraft, CS2, GTA V hoặc thêm game mới) tại trang **Gaming Mode**.

## 4. Ghi nhớ theo ứng dụng, Gõ tắt & Chuyển mã
- **Tương thích ứng dụng**: Gán riêng trạng thái `VIE` hoặc `ENG` cho từng ứng dụng (ví dụ `code.exe` -> `ENG`, `winword.exe` -> `VIE`) và quét xem có bộ gõ hook cũ (`UniKeyNT.exe`, `EVKey64.exe`,...) hoặc bàn phím Telex/VNI mặc định của Windows đang gây đúp dấu hay không.
- **Gõ tắt**: Thêm từ viết tắt không giới hạn số lượng với tùy chọn `smart_case` tự động khớp chữ thường / chữ hoa đầu từ / IN HOA toàn bộ.
- **Công cụ**: Chuyển đổi văn bản qua lại giữa 19 bảng mã tiếng Việt và sao lưu/khôi phục cấu hình có xác minh toàn vẹn **SHA-256**.

## 5. Đóng UI, Khôi phục lỗi & Quyền riêng tư
- **Đóng giao diện cài đặt (`SenKey.WinUI.exe`)** hoàn toàn không làm tắt bộ gõ TSF hoặc System Tray.
- Nếu tiến trình Tray gặp sự cố bất ngờ, thông tin được ghi tại `%APPDATA%\SenKey\crash.json` cùng giới hạn chống lặp khởi động (tối đa 3 lần trong 60 giây).
- **Offline 100%**: SenKey không chứa mã telemetry và không thu thập nội dung bạn nhập. Trang **Cập nhật** chỉ phân tích JSON/tệp khi bạn chủ động yêu cầu và luôn đối chiếu mã băm SHA-256.

## 6. Gỡ cài đặt an toàn
1. Mở PowerShell trong thư mục cài đặt và chạy:
   ```powershell
   .\unregister-tsf.ps1
   ```
   (Hoặc gỡ qua **Windows Settings -> Installed apps** nếu cài bằng MSI/Setup.)
2. Kịch bản sẽ dừng tiến trình `senkey-tray.exe` / `SenKey.WinUI.exe` và gọi `regsvr32 /s /u senkey_tsf.dll` để dọn sạch cấu hình COM và profile bàn phím khỏi Windows.
