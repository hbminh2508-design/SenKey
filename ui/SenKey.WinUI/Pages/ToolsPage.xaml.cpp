#include "pch.h"
#include "ToolsPage.xaml.h"
#if __has_include("ToolsPage.g.cpp")
#include "ToolsPage.g.cpp"
#endif
#include "Bridge/SenKeyBridge.h"

using namespace winrt;
using namespace Microsoft::UI::Xaml;
using namespace Microsoft::UI::Xaml::Controls;
using Bridge = ::SenKey::WinUI::SenKeyBridge;

namespace winrt::SenKey::WinUI::implementation {

namespace {
std::string SelectedComboContent(ComboBox const& combo) {
    if (auto item = combo.SelectedItem().try_as<ComboBoxItem>()) {
        return Bridge::ToUtf8(unbox_value_or<hstring>(item.Content(), L"UTF-8"));
    }
    return "UTF-8";
}
} // namespace

ToolsPage::ToolsPage() {
    InitializeComponent();
}

void ToolsPage::Convert_Click(IInspectable const&, RoutedEventArgs const&) {
    auto checked = [](CheckBox const& cb) -> bool {
        auto v = cb.IsChecked();
        return v ? v.Value() : false;
    };
    std::string out, err;
    const bool ok = Bridge::ConvertText(
        Bridge::ToUtf8(ConvertInputBox().Text()),
        SelectedComboContent(FromCharsetCombo()),
        SelectedComboContent(ToCharsetCombo()),
        checked(ToUpperCheck()),
        checked(ToLowerCheck()),
        checked(RemoveToneCheck()),
        out,
        err);
    ConvertOutputBox().Text(Bridge::ToHString(ok ? out : err));
}

void ToolsPage::ExportBackup_Click(IInspectable const&, RoutedEventArgs const&) {
    const std::string path = Bridge::ToUtf8(BackupPathBox().Text());
    if (path.empty()) {
        BackupStatusText().Text(L"Vui lòng nhập đường dẫn tệp sao lưu trước.");
        return;
    }
    std::string err;
    if (Bridge::ExportBackup(Bridge::LoadConfigJson(), path, err)) {
        BackupStatusText().Text(L"Đã xuất bản sao lưu và mã băm SHA-256 thành công.");
    } else {
        BackupStatusText().Text(L"Lỗi xuất bản sao lưu: " + Bridge::ToHString(err));
    }
}

void ToolsPage::ImportBackup_Click(IInspectable const&, RoutedEventArgs const&) {
    const std::string path = Bridge::ToUtf8(BackupPathBox().Text());
    if (path.empty()) {
        BackupStatusText().Text(L"Vui lòng nhập đường dẫn tệp để khôi phục.");
        return;
    }
    std::string restored, err;
    if (Bridge::ImportBackup(path, restored, err)) {
        if (Bridge::SaveConfigJson(restored, err)) {
            BackupStatusText().Text(L"Khôi phục cấu hình thành công (đã kiểm tra tính toàn vẹn SHA-256).");
        } else {
            BackupStatusText().Text(L"Tệp hợp lệ nhưng lỗi lưu cấu hình: " + Bridge::ToHString(err));
        }
    } else {
        BackupStatusText().Text(L"Từ chối khôi phục: " + Bridge::ToHString(err));
    }
}

} // namespace winrt::SenKey::WinUI::implementation
