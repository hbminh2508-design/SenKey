#include "pch.h"
#include "AppearancePage.xaml.h"
#if __has_include("AppearancePage.g.cpp")
#include "AppearancePage.g.cpp"
#endif
#include "MainWindow.xaml.h"
#include "Bridge/SenKeyBridge.h"

using namespace winrt;
using namespace Microsoft::UI::Xaml;
using namespace Microsoft::UI::Xaml::Controls;
using namespace Windows::Data::Json;
using Bridge = ::SenKey::WinUI::SenKeyBridge;

namespace winrt::SenKey::WinUI::implementation {

AppearancePage::AppearancePage() {
    InitializeComponent();
    const auto cfg = Bridge::LoadConfigObject();
    const auto app = cfg.GetNamedObject(L"appearance");
    const auto theme = app.GetNamedString(L"theme", L"System");
    for (uint32_t i = 0; i < ThemeCombo().Items().Size(); ++i) {
        if (auto item = ThemeCombo().Items().GetAt(i).try_as<ComboBoxItem>()) {
            if (unbox_value_or<hstring>(item.Tag(), L"") == theme) {
                ThemeCombo().SelectedIndex(static_cast<int32_t>(i));
                break;
            }
        }
    }
    MicaSwitch().IsOn(app.GetNamedBoolean(L"use_mica", true));
    TrayBadgeSwitch().IsOn(app.GetNamedBoolean(L"tray_show_mode_badge", true));
}

void AppearancePage::SaveAppearance_Click(IInspectable const&, RoutedEventArgs const&) {
    auto cfg = Bridge::LoadConfigObject();
    auto app = cfg.GetNamedObject(L"appearance");
    hstring theme = L"System";
    if (auto item = ThemeCombo().SelectedItem().try_as<ComboBoxItem>()) {
        theme = unbox_value_or<hstring>(item.Tag(), L"System");
    }
    app.SetNamedValue(L"theme", JsonValue::CreateStringValue(theme));
    app.SetNamedValue(L"use_mica", JsonValue::CreateBooleanValue(MicaSwitch().IsOn()));
    app.SetNamedValue(L"tray_show_mode_badge", JsonValue::CreateBooleanValue(TrayBadgeSwitch().IsOn()));
    MainWindow::ApplyRootTheme(Bridge::ToUtf8(theme));

    std::string err;
    if (Bridge::SaveConfigObject(cfg, err)) {
        AppearanceSavedText().Text(L"Đã lưu tùy chọn giao diện.");
    } else {
        AppearanceSavedText().Text(L"Lỗi: " + Bridge::ToHString(err));
    }
}

} // namespace winrt::SenKey::WinUI::implementation
