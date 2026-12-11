#include "pch.h"
#include "OverviewPage.xaml.h"
#include "Bridge/SenKeyBridge.h"

using namespace winrt;
using namespace Microsoft::UI::Xaml;
using namespace Windows::Data::Json;
using Bridge = ::SenKey::WinUI::SenKeyBridge;

namespace winrt::SenKey::WinUI::implementation {

OverviewPage::OverviewPage() {
    InitializeComponent();
    RefreshStatus();
    RunPreview();
    RefreshConflicts();
}

void OverviewPage::RefreshStatus() {
    auto cfg = Bridge::LoadConfigObject();
    auto input = cfg.GetNamedObject(L"input");
    auto gaming = cfg.GetNamedObject(L"gaming");
    bool vie = input.GetNamedBoolean(L"viet_enabled_by_default", true);
    hstring method = input.GetNamedString(L"method", L"Telex");
    bool gamingOn = gaming.GetNamedBoolean(L"enabled", true);

    std::string ipcResp;
    if (Bridge::SendTrayIpcJson("\"GetStatus\"", ipcResp)) {
        JsonObject statusRoot;
        if (JsonObject::TryParse(Bridge::ToHString(ipcResp), statusRoot) && statusRoot.HasKey(L"Status")) {
            auto snap = statusRoot.GetNamedObject(L"Status");
            vie = snap.GetNamedBoolean(L"viet_enabled", vie);
            method = snap.GetNamedString(L"input_method", method);
        }
    }

    StatusTitle().Text(vie ? L"Trạng thái bộ gõ: Tiếng Việt (VIE)" : L"Trạng thái bộ gõ: Tiếng Anh (ENG)");
    StatusSubtitle().Text(
        L"Kiểu gõ: " + method + L" • Gaming Mode: " + (gamingOn ? L"Bật" : L"Tắt"));
}

void OverviewPage::ToggleMode_Click(IInspectable const&, RoutedEventArgs const&) {
    std::string resp;
    if (!Bridge::NotifyTrayToggleMode(resp)) {
        auto cfg = Bridge::LoadConfigObject();
        auto input = cfg.GetNamedObject(L"input");
        const bool cur = input.GetNamedBoolean(L"viet_enabled_by_default", true);
        input.SetNamedValue(L"viet_enabled_by_default", JsonValue::CreateBooleanValue(!cur));
        std::string err;
        Bridge::SaveConfigObject(cfg, err);
    }
    RefreshStatus();
}

void OverviewPage::ScanConflicts_Click(IInspectable const&, RoutedEventArgs const&) {
    RefreshConflicts();
}

void OverviewPage::RefreshConflicts() {
    const std::string json = Bridge::DetectConflictsJson();
    JsonArray arr;
    if (JsonArray::TryParse(Bridge::ToHString(json), arr) && arr.Size() > 0) {
        std::wstring msg;
        for (uint32_t i = 0; i < arr.Size(); ++i) {
            auto item = arr.GetObjectAt(i);
            msg += item.GetNamedString(L"identifier", L"Unknown").c_str();
            msg += L" — ";
            msg += item.GetNamedString(L"recommendation", L"").c_str();
            if (i + 1 < arr.Size()) msg += L"\n";
        }
        ConflictBanner().Message(hstring(msg));
        ConflictBanner().IsOpen(true);
    } else {
        ConflictBanner().IsOpen(false);
    }
}

void OverviewPage::RawKeysBox_TextChanged(IInspectable const&, Controls::TextChangedEventArgs const&) {
    RunPreview();
}

void OverviewPage::RunPreview() {
    const auto cfg = Bridge::LoadConfigObject();
    const auto input = cfg.GetNamedObject(L"input");
    const std::string method = Bridge::ToUtf8(input.GetNamedString(L"method", L"Telex"));
    int32_t methodId = 0;
    if (method == "Vni") methodId = 1;
    else if (method == "SimpleTelex") methodId = 2;
    else if (method == "Viqr") methodId = 3;
    else if (method == "MsVi") methodId = 4;

    const bool modern = Bridge::ToUtf8(input.GetNamedString(L"tone_style", L"Classic")) == "Modern";
    const bool nfd = Bridge::ToUtf8(input.GetNamedString(L"encoding", L"UnicodeNfc")) == "UnicodeNfd";
    const bool autoRestore = input.GetNamedBoolean(L"auto_restore_english", true);
    const bool spellCheck = input.GetNamedBoolean(L"spell_check", true);

    const std::string raw = Bridge::ToUtf8(RawKeysBox().Text());
    RenderedBox().Text(Bridge::ToHString(Bridge::TestTyping(raw, methodId, modern, nfd, autoRestore, spellCheck)));
}

} // namespace winrt::SenKey::WinUI::implementation
