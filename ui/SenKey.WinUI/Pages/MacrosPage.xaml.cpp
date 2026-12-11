#include "pch.h"
#include "MacrosPage.xaml.h"
#if __has_include("MacrosPage.g.cpp")
#include "MacrosPage.g.cpp"
#endif
#include "Bridge/SenKeyBridge.h"

using namespace winrt;
using namespace Microsoft::UI::Xaml;
using namespace Windows::Data::Json;
using Bridge = ::SenKey::WinUI::SenKeyBridge;

namespace winrt::SenKey::WinUI::implementation {

MacrosPage::MacrosPage() {
    InitializeComponent();
    Reload();
}

void MacrosPage::Reload() {
    const auto cfg = Bridge::LoadConfigObject();
    const auto input = cfg.GetNamedObject(L"input");
    MacroEnabledSwitch().IsOn(input.GetNamedBoolean(L"macro_enabled", true));
    AlwaysMacroSwitch().IsOn(input.GetNamedBoolean(L"always_macro", false));
    SmartCaseSwitch().IsOn(input.GetNamedBoolean(L"smart_macro_case", true));

    MacrosList().Items().Clear();
    if (cfg.HasKey(L"macros")) {
        const auto arr = cfg.GetNamedArray(L"macros");
        for (uint32_t i = 0; i < arr.Size(); ++i) {
            const auto rule = arr.GetObjectAt(i);
            const hstring line = rule.GetNamedString(L"trigger", L"") + L" => " + rule.GetNamedString(L"expansion", L"");
            MacrosList().Items().Append(box_value(line));
        }
    }
}

void MacrosPage::AddMacro_Click(IInspectable const&, RoutedEventArgs const&) {
    if (TriggerBox().Text().empty() || ExpansionBox().Text().empty()) return;
    auto cfg = Bridge::LoadConfigObject();
    auto arr = cfg.GetNamedArray(L"macros");
    JsonObject rule;
    rule.SetNamedValue(L"trigger", JsonValue::CreateStringValue(TriggerBox().Text()));
    rule.SetNamedValue(L"expansion", JsonValue::CreateStringValue(ExpansionBox().Text()));
    arr.Append(rule);

    std::string err;
    Bridge::SaveConfigObject(cfg, err);
    TriggerBox().Text(L"");
    ExpansionBox().Text(L"");
    Reload();
}

void MacrosPage::RemoveMacro_Click(IInspectable const&, RoutedEventArgs const&) {
    const int32_t idx = MacrosList().SelectedIndex();
    if (idx < 0) return;
    auto cfg = Bridge::LoadConfigObject();
    auto arr = cfg.GetNamedArray(L"macros");
    if (static_cast<uint32_t>(idx) < arr.Size()) {
        arr.RemoveAt(static_cast<uint32_t>(idx));
        std::string err;
        Bridge::SaveConfigObject(cfg, err);
        Reload();
    }
}

void MacrosPage::SaveOptions_Click(IInspectable const&, RoutedEventArgs const&) {
    auto cfg = Bridge::LoadConfigObject();
    auto input = cfg.GetNamedObject(L"input");
    input.SetNamedValue(L"macro_enabled", JsonValue::CreateBooleanValue(MacroEnabledSwitch().IsOn()));
    input.SetNamedValue(L"always_macro", JsonValue::CreateBooleanValue(AlwaysMacroSwitch().IsOn()));
    input.SetNamedValue(L"smart_macro_case", JsonValue::CreateBooleanValue(SmartCaseSwitch().IsOn()));
    std::string err;
    Bridge::SaveConfigObject(cfg, err);
}

} // namespace winrt::SenKey::WinUI::implementation
