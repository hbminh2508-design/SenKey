#include "pch.h"
#include "UpdatesPage.xaml.h"
#if __has_include("UpdatesPage.g.cpp")
#include "UpdatesPage.g.cpp"
#endif
#include "Bridge/SenKeyBridge.h"

using namespace winrt;
using namespace Microsoft::UI::Xaml;
using namespace Windows::Data::Json;
using Bridge = ::SenKey::WinUI::SenKeyBridge;

namespace winrt::SenKey::WinUI::implementation {

UpdatesPage::UpdatesPage() {
    InitializeComponent();
    CurrentVerText().Text(L"Phiên bản hiện tại: " + Bridge::ToHString(Bridge::Version()));
}

void UpdatesPage::VerifyRelease_Click(IInspectable const&, RoutedEventArgs const&) {
    std::string resJson, err;
    if (!Bridge::VerifyUpdateRelease(Bridge::Version(), Bridge::ToUtf8(ReleaseJsonBox().Text()), resJson, err)) {
        UpdateResultText().Text(L"Lỗi phân tích Release JSON: " + Bridge::ToHString(err));
        return;
    }
    JsonObject obj;
    if (JsonObject::TryParse(Bridge::ToHString(resJson), obj)) {
        const bool avail = obj.GetNamedBoolean(L"update_available", false);
        const hstring latest = obj.GetNamedString(L"latest_version", L"");
        if (avail) {
            UpdateResultText().Text(L"Có bản cập nhật mới: v" + latest + L" — Gói: " + obj.GetNamedString(L"asset_name", L"N/A"));
            if (obj.HasKey(L"expected_sha256")) {
                ExpectedShaBox().Text(obj.GetNamedString(L"expected_sha256", L""));
            }
        } else {
            UpdateResultText().Text(L"Bạn đang dùng phiên bản mới nhất (mới nhất: v" + latest + L").");
        }
    }
}

void UpdatesPage::VerifyFile_Click(IInspectable const&, RoutedEventArgs const&) {
    const int32_t rc = Bridge::VerifyFileSha256(
        Bridge::ToUtf8(InstallerPathBox().Text()),
        Bridge::ToUtf8(ExpectedShaBox().Text()));
    if (rc == 1) {
        FileVerifyText().Text(L"Hợp lệ: SHA-256 trùng khớp chính xác.");
    } else if (rc == 0) {
        FileVerifyText().Text(L"CẢNH BÁO: SHA-256 KHÔNG KHỚP! Không chạy tệp cài đặt này.");
    } else {
        FileVerifyText().Text(L"Không đọc được tệp hoặc chuỗi SHA-256 không hợp lệ.");
    }
}

} // namespace winrt::SenKey::WinUI::implementation
