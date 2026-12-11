#include "pch.h"
#include "AppCompatPage.xaml.h"
#if __has_include("AppCompatPage.g.cpp")
#include "AppCompatPage.g.cpp"
#endif
#include "Bridge/SenKeyBridge.h"

using namespace winrt;
using namespace Microsoft::UI::Xaml;
using namespace Microsoft::UI::Xaml::Controls;
using namespace Windows::Data::Json;
using Bridge = ::SenKey::WinUI::SenKeyBridge;

namespace winrt::SenKey::WinUI::implementation {

AppCompatPage::AppCompatPage() {
    InitializeComponent();
    Reload();
}

void AppCompatPage::Reload() {
    const auto cfg = Bridge::LoadConfigObject();
    const auto sys = cfg.GetNamedObject(L"system");
    RememberPerAppSwitch().IsOn(sys.GetNamedBoolean(L"remember_per_app_state", true));

    PerAppList().Items().Clear();
    if (cfg.HasKey(L"per_app")) {
        auto map = cfg.GetNamedObject(L"per_app");
        for (auto const& kv : map) {
            auto pref = kv.Value().GetObject();
            hstring line = kv.Key() + L" -> " +
                (pref.GetNamedBoolean(L"viet_mode", true) ? L"VIE" : L"ENG") +
                L" (" + pref.GetNamedString(L"charset", L"UTF-8") + L")";
            if (const auto method = pref.GetNamedValue(L"input_method", nullptr);
                method && method.ValueType() == JsonValueType::String) {
                const auto name = method.GetString();
                line = line + L" · " + (name == L"Vni" ? hstring(L"VNI") : name);
            }
            PerAppList().Items().Append(box_value(line));
        }
    }
}

void AppCompatPage::SaveAppPref_Click(IInspectable const&, RoutedEventArgs const&) {
    auto cfg = Bridge::LoadConfigObject();
    auto sys = cfg.GetNamedObject(L"system");
    sys.SetNamedValue(L"remember_per_app_state", JsonValue::CreateBooleanValue(RememberPerAppSwitch().IsOn()));

    std::string proc = Bridge::ToUtf8(AppExeBox().Text());
    for (auto& c : proc) c = static_cast<char>(std::tolower(static_cast<unsigned char>(c)));
    if (!proc.empty()) {
        auto perApp = cfg.GetNamedObject(L"per_app");
        JsonObject pref;
        pref.SetNamedValue(L"process_name", JsonValue::CreateStringValue(Bridge::ToHString(proc)));
        pref.SetNamedValue(L"viet_mode", JsonValue::CreateBooleanValue(AppModeCombo().SelectedIndex() == 0));
        pref.SetNamedValue(L"charset", JsonValue::CreateStringValue(L"UTF-8"));
        const auto key = Bridge::ToHString(proc);
        const auto previous = perApp.GetNamedObject(key, JsonObject());
        pref.SetNamedValue(L"input_method", previous.GetNamedValue(L"input_method", JsonValue::CreateNullValue()));
        perApp.SetNamedValue(key, pref);
    }

    std::string err;
    Bridge::SaveConfigObject(cfg, err);
    AppExeBox().Text(L"");
    Reload();
}

void AppCompatPage::RemoveAppPref_Click(IInspectable const&, RoutedEventArgs const&) {
    const int32_t idx = PerAppList().SelectedIndex();
    if (idx < 0) return;

    const auto selected = unbox_value_or<hstring>(PerAppList().Items().GetAt(static_cast<uint32_t>(idx)), L"");
    const std::string line = Bridge::ToUtf8(selected);
    const auto sep = line.find(" -> ");
    if (sep == std::string::npos) return;
    const std::string key = line.substr(0, sep);

    auto cfg = Bridge::LoadConfigObject();
    auto perApp = cfg.GetNamedObject(L"per_app");
    if (perApp.HasKey(Bridge::ToHString(key))) {
        perApp.Remove(Bridge::ToHString(key));
        std::string err;
        Bridge::SaveConfigObject(cfg, err);
        Reload();
    }
}

void AppCompatPage::ScanConflicts_Click(IInspectable const&, RoutedEventArgs const&) {
    const std::string json = Bridge::DetectConflictsJson();
    JsonArray arr;
    if (JsonArray::TryParse(Bridge::ToHString(json), arr) && arr.Size() > 0) {
        std::wstring text;
        for (uint32_t i = 0; i < arr.Size(); ++i) {
            auto item = arr.GetObjectAt(i);
            text += L"• " + std::wstring(item.GetNamedString(L"identifier", L"").c_str()) +
                L": " + std::wstring(item.GetNamedString(L"recommendation", L"").c_str()) + L"\n";
        }
        ConflictsOutputText().Text(hstring(text));
    } else {
        ConflictsOutputText().Text(L"Không phát hiện tiến trình bộ gõ hook cũ hoặc bàn phím xung đột.");
    }
}

} // namespace winrt::SenKey::WinUI::implementation
