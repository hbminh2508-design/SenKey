#include "pch.h"
#include "InputPage.xaml.h"
#if __has_include("InputPage.g.cpp")
#include "InputPage.g.cpp"
#endif
#include "Bridge/SenKeyBridge.h"

using namespace winrt;
using namespace Microsoft::UI::Xaml;
using namespace Microsoft::UI::Xaml::Controls;
using namespace Windows::Data::Json;
using Bridge = ::SenKey::WinUI::SenKeyBridge;

namespace winrt::SenKey::WinUI::implementation {

namespace {
void SelectComboByTag(ComboBox const& combo, hstring const& tag) {
    for (uint32_t i = 0; i < combo.Items().Size(); ++i) {
        if (auto item = combo.Items().GetAt(i).try_as<ComboBoxItem>()) {
            if (unbox_value_or<hstring>(item.Tag(), L"") == tag) {
                combo.SelectedIndex(static_cast<int32_t>(i));
                return;
            }
        }
    }
    if (combo.Items().Size() > 0) combo.SelectedIndex(0);
}

hstring SelectedTag(ComboBox const& combo, hstring const& fallback) {
    if (auto item = combo.SelectedItem().try_as<ComboBoxItem>()) {
        return unbox_value_or<hstring>(item.Tag(), fallback);
    }
    return fallback;
}
} // namespace

InputPage::InputPage() {
    InitializeComponent();
    LoadFromConfig();
}

void InputPage::LoadFromConfig() {
    const auto cfg = Bridge::LoadConfigObject();
    const auto input = cfg.GetNamedObject(L"input");
    SelectComboByTag(MethodCombo(), input.GetNamedString(L"method", L"Telex"));
    SelectComboByTag(EncodingCombo(), input.GetNamedString(L"encoding", L"UnicodeNfc"));
    SelectComboByTag(ToneStyleCombo(), input.GetNamedString(L"tone_style", L"Classic"));
    SpellCheckSwitch().IsOn(input.GetNamedBoolean(L"spell_check", true));
    AutoRestoreSwitch().IsOn(input.GetNamedBoolean(L"auto_restore_english", true));
    FreeMarkingSwitch().IsOn(input.GetNamedBoolean(L"free_marking", true));
    AutoCapSwitch().IsOn(input.GetNamedBoolean(L"auto_capitalize_sentence", false));
    CustomKeyMapBox().Text(input.GetNamedString(L"custom_keymap_text", L""));
}

void InputPage::SaveInput_Click(IInspectable const&, RoutedEventArgs const&) {
    auto cfg = Bridge::LoadConfigObject();
    auto input = cfg.GetNamedObject(L"input");
    input.SetNamedValue(L"method", JsonValue::CreateStringValue(SelectedTag(MethodCombo(), L"Telex")));
    input.SetNamedValue(L"encoding", JsonValue::CreateStringValue(SelectedTag(EncodingCombo(), L"UnicodeNfc")));
    input.SetNamedValue(L"tone_style", JsonValue::CreateStringValue(SelectedTag(ToneStyleCombo(), L"Classic")));
    input.SetNamedValue(L"spell_check", JsonValue::CreateBooleanValue(SpellCheckSwitch().IsOn()));
    input.SetNamedValue(L"auto_restore_english", JsonValue::CreateBooleanValue(AutoRestoreSwitch().IsOn()));
    input.SetNamedValue(L"free_marking", JsonValue::CreateBooleanValue(FreeMarkingSwitch().IsOn()));
    input.SetNamedValue(L"auto_capitalize_sentence", JsonValue::CreateBooleanValue(AutoCapSwitch().IsOn()));
    input.SetNamedValue(L"custom_keymap_text", JsonValue::CreateStringValue(CustomKeyMapBox().Text()));

    std::string err;
    if (Bridge::SaveConfigObject(cfg, err)) {
        SaveStatusBar().Severity(InfoBarSeverity::Success);
        SaveStatusBar().Title(L"Đã lưu kiểu gõ: " + unbox_value_or<hstring>(MethodCombo().SelectionBoxItem(), L"Telex"));
        SaveStatusBar().Message(L"");
    } else {
        SaveStatusBar().Severity(InfoBarSeverity::Error);
        SaveStatusBar().Title(L"Lỗi lưu cấu hình");
        SaveStatusBar().Message(Bridge::ToHString(err));
    }
    SaveStatusBar().IsOpen(true);
}

} // namespace winrt::SenKey::WinUI::implementation
