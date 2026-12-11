#include "pch.h"
#include "SettingsPage.xaml.h"
#if __has_include("SettingsPage.g.cpp")
#include "SettingsPage.g.cpp"
#endif
#include "Bridge/SenKeyBridge.h"

using namespace winrt;
using namespace Microsoft::UI::Xaml;
using namespace Windows::Data::Json;
using Bridge = ::SenKey::WinUI::SenKeyBridge;

namespace winrt::SenKey::WinUI::implementation {

SettingsPage::SettingsPage() {
    InitializeComponent();
    const auto cfg = Bridge::LoadConfigObject();
    const auto sys = cfg.GetNamedObject(L"system");
    const auto hk = cfg.GetNamedObject(L"hotkeys");

    const int32_t regState = Bridge::IsAutostartEnabled();
    AutostartSwitch().IsOn(regState == 1 || sys.GetNamedBoolean(L"start_with_windows", false));
    ShowTraySwitch().IsOn(sys.GetNamedBoolean(L"show_tray_icon", true));
    OfflineSwitch().IsOn(sys.GetNamedBoolean(L"offline_mode_only", true));
    HotkeyToggleBox().Text(hk.GetNamedString(L"toggle_vie_eng", L"Ctrl+Shift"));
}

void SettingsPage::SaveSettings_Click(IInspectable const&, RoutedEventArgs const&) {
    auto cfg = Bridge::LoadConfigObject();
    auto sys = cfg.GetNamedObject(L"system");
    auto hk = cfg.GetNamedObject(L"hotkeys");

    const bool autoOn = AutostartSwitch().IsOn();
    sys.SetNamedValue(L"start_with_windows", JsonValue::CreateBooleanValue(autoOn));
    sys.SetNamedValue(L"show_tray_icon", JsonValue::CreateBooleanValue(ShowTraySwitch().IsOn()));
    sys.SetNamedValue(L"offline_mode_only", JsonValue::CreateBooleanValue(OfflineSwitch().IsOn()));
    hk.SetNamedValue(L"toggle_vie_eng", JsonValue::CreateStringValue(HotkeyToggleBox().Text()));

    wchar_t exeBuf[MAX_PATH]{};
    GetModuleFileNameW(nullptr, exeBuf, MAX_PATH);
    std::wstring exeDir(exeBuf);
    const auto slash = exeDir.find_last_of(L"\\/");
    std::wstring trayPath = (slash != std::wstring::npos ? exeDir.substr(0, slash + 1) : L"") + L"senkey-tray.exe";

    std::string err;
    const bool regOk = Bridge::SetAutostart(autoOn, Bridge::ToUtf8(hstring(trayPath)), err);
    if (!regOk) {
        SettingsStatusText().Text(L"Lỗi ghi HKCU Run: " + Bridge::ToHString(err));
        return;
    }

    if (Bridge::SaveConfigObject(cfg, err)) {
        SettingsStatusText().Text(L"Đã lưu cài đặt hệ thống và cập nhật Registry HKCU Run.");
    } else {
        SettingsStatusText().Text(L"Lỗi lưu cấu hình: " + Bridge::ToHString(err));
    }
}

} // namespace winrt::SenKey::WinUI::implementation
