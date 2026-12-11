#include "pch.h"
#include "OverviewPage.xaml.h"
#if __has_include("OverviewPage.g.cpp")
#include "OverviewPage.g.cpp"
#endif
#include "Bridge/SenKeyBridge.h"

using namespace winrt;
using namespace Microsoft::UI::Xaml;
using namespace Microsoft::UI::Xaml::Controls;
using namespace Microsoft::UI::Xaml::Media::Imaging;
using namespace Windows::Data::Json;
using Bridge = ::SenKey::WinUI::SenKeyBridge;

namespace winrt::SenKey::WinUI::implementation {

OverviewPage::OverviewPage() {
    InitializeComponent();
    RefreshStatus();
    RefreshTsfStatus();
    RunPreview();
}

void OverviewPage::RefreshStatus() {
    auto cfg = Bridge::LoadConfigObject();
    auto input = cfg.GetNamedObject(L"input");
    bool vie = input.GetNamedBoolean(L"viet_enabled_by_default", true);
    hstring method = input.GetNamedString(L"method", L"Telex");
    if (method == L"Vni") method = L"VNI";
    else if (method == L"SimpleTelex") method = L"Simple Telex";
    else if (method == L"Viqr") method = L"VIQR";
    else if (method == L"MsVi") method = L"MS-VI";
    else if (method == L"Custom") method = L"Tùy chỉnh";

    std::string ipcResp;
    if (Bridge::SendTrayIpcJson("\"GetStatus\"", ipcResp)) {
        JsonObject statusRoot;
        if (JsonObject::TryParse(Bridge::ToHString(ipcResp), statusRoot) && statusRoot.HasKey(L"Status")) {
            auto snap = statusRoot.GetNamedObject(L"Status");
            vie = snap.GetNamedBoolean(L"viet_enabled", vie);
            method = snap.GetNamedString(L"input_method", method);
        }
    }

    try {
        const auto badgePath = Bridge::ResolveAssetUriW(vie ? L"TrayVie.png" : L"TrayEng.png");
        ModeTrayBadge().Source(BitmapImage(Windows::Foundation::Uri(hstring(badgePath))));
    } catch (...) {
    }

    StatusTitle().Text(vie ? L"Tiếng Việt" : L"Tiếng Anh");
    StatusSubtitle().Text(L"Kiểu gõ mặc định: " + method);
}

void OverviewPage::RefreshTsfStatus() {
    TsfBanner().IsOpen(!Bridge::IsTsfRegistered());
}

void OverviewPage::RegisterTsf_Click(IInspectable const&, RoutedEventArgs const&) {
    uint32_t exitCode = 1;
    const bool ok = Bridge::RunRegisterTsfElevated(exitCode);
    RefreshTsfStatus();
    if (!ok) {
        TsfBanner().Severity(InfoBarSeverity::Warning);
        TsfBanner().Title(L"Đăng ký chưa hoàn tất");
        TsfBanner().Message(L"Hãy thử lại và xác nhận yêu cầu quyền quản trị của Windows.");
        TsfBanner().IsOpen(true);
    }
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
        ConflictBanner().Severity(InfoBarSeverity::Warning);
        ConflictBanner().Title(L"Phát hiện xung đột bộ gõ");
        ConflictBanner().IsOpen(true);
    } else {
        ConflictBanner().Message(L"");
        ConflictBanner().Severity(InfoBarSeverity::Success);
        ConflictBanner().Title(L"Không phát hiện xung đột bộ gõ");
        ConflictBanner().IsOpen(true);
    }
}

void OverviewPage::RawKeysBox_TextChanged(IInspectable const&, Controls::TextChangedEventArgs const&) {
    RunPreview();
}

void OverviewPage::LoadSample_Click(IInspectable const&, RoutedEventArgs const&) {
    const auto input = Bridge::LoadConfigObject().GetNamedObject(L"input");
    const auto method = input.GetNamedString(L"method", L"Telex");
    RawKeysBox().Text(method == L"Vni" ? L"Tie61ng Vie65t" : L"Tieesng Vieejt");
}

void OverviewPage::RunPreview() {
    if (!RawKeysBox() || !RenderedBox() || !SampleButton()) return;
    const auto cfg = Bridge::LoadConfigObject();
    const auto input = cfg.GetNamedObject(L"input");
    const std::string method = Bridge::ToUtf8(input.GetNamedString(L"method", L"Telex"));
    SampleButton().Visibility(method == "Telex" || method == "SimpleTelex" || method == "Vni"
        ? Visibility::Visible : Visibility::Collapsed);
    if (method == "Custom") {
        RenderedBox().Text(L"Hãy thử bảng phím tùy chỉnh trong ứng dụng đang dùng.");
        return;
    }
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
