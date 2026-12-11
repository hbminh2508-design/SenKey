#include "pch.h"
#include "GamingModePage.xaml.h"
#if __has_include("GamingModePage.g.cpp")
#include "GamingModePage.g.cpp"
#endif
#include "Bridge/SenKeyBridge.h"

#include <cstdlib>

using namespace winrt;
using namespace Microsoft::UI::Xaml;
using namespace Microsoft::UI::Xaml::Controls;
using namespace Windows::Data::Json;
using Bridge = ::SenKey::WinUI::SenKeyBridge;

namespace winrt::SenKey::WinUI::implementation {

GamingModePage::GamingModePage() {
    InitializeComponent();
    ReloadList();
}

void GamingModePage::ReloadList() {
    const auto cfg = Bridge::LoadConfigObject();
    const auto gaming = cfg.GetNamedObject(L"gaming");
    GamingGlobalSwitch().IsOn(gaming.GetNamedBoolean(L"enabled", true));

    const auto defPolicy = gaming.GetNamedString(L"default_policy", L"SmartAuto");
    for (uint32_t i = 0; i < DefaultPolicyCombo().Items().Size(); ++i) {
        if (auto item = DefaultPolicyCombo().Items().GetAt(i).try_as<ComboBoxItem>()) {
            if (unbox_value_or<hstring>(item.Tag(), L"") == defPolicy) {
                DefaultPolicyCombo().SelectedIndex(static_cast<int32_t>(i));
                break;
            }
        }
    }

    ProfilesList().Items().Clear();
    if (gaming.HasKey(L"profiles")) {
        auto arr = gaming.GetNamedArray(L"profiles");
        for (uint32_t i = 0; i < arr.Size(); ++i) {
            auto p = arr.GetObjectAt(i);
            const hstring line = p.GetNamedString(L"display_name", L"") + L" (" +
                p.GetNamedString(L"process_name", L"") + L") — " +
                p.GetNamedString(L"policy", L"SmartAuto");
            ProfilesList().Items().Append(box_value(line));
        }
    }
}

void GamingModePage::AddProfile_Click(IInspectable const&, RoutedEventArgs const&) {
    const std::string proc = Bridge::ToUtf8(NewProcessBox().Text());
    if (proc.empty()) return;

    auto cfg = Bridge::LoadConfigObject();
    auto gaming = cfg.GetNamedObject(L"gaming");
    auto profiles = gaming.GetNamedArray(L"profiles");

    JsonObject p;
    p.SetNamedValue(L"process_name", JsonValue::CreateStringValue(Bridge::ToHString(proc)));
    p.SetNamedValue(L"display_name", JsonValue::CreateStringValue(Bridge::ToHString(proc)));
    p.SetNamedValue(L"policy", JsonValue::CreateStringValue(L"SmartAuto"));
    p.SetNamedValue(L"keep_vie_state", JsonValue::CreateBooleanValue(true));
    p.SetNamedValue(L"protect_wasd", JsonValue::CreateBooleanValue(true));
    p.SetNamedValue(L"chat_open_vks", JsonArray());
    p.SetNamedValue(L"chat_close_vks", JsonArray());
    p.SetNamedValue(L"notes", JsonValue::CreateStringValue(L"Cấu hình tùy chỉnh người dùng"));
    profiles.Append(p);

    std::string err;
    Bridge::SaveConfigObject(cfg, err);
    NewProcessBox().Text(L"");
    ReloadList();
}

void GamingModePage::RemoveProfile_Click(IInspectable const&, RoutedEventArgs const&) {
    const int32_t idx = ProfilesList().SelectedIndex();
    if (idx < 0) return;

    auto cfg = Bridge::LoadConfigObject();
    auto gaming = cfg.GetNamedObject(L"gaming");
    auto profiles = gaming.GetNamedArray(L"profiles");
    if (static_cast<uint32_t>(idx) < profiles.Size()) {
        profiles.RemoveAt(static_cast<uint32_t>(idx));
        std::string err;
        Bridge::SaveConfigObject(cfg, err);
        ReloadList();
    }
}

void GamingModePage::SaveGaming_Click(IInspectable const&, RoutedEventArgs const&) {
    auto cfg = Bridge::LoadConfigObject();
    auto gaming = cfg.GetNamedObject(L"gaming");
    gaming.SetNamedValue(L"enabled", JsonValue::CreateBooleanValue(GamingGlobalSwitch().IsOn()));
    if (auto item = DefaultPolicyCombo().SelectedItem().try_as<ComboBoxItem>()) {
        gaming.SetNamedValue(L"default_policy", JsonValue::CreateStringValue(unbox_value_or<hstring>(item.Tag(), L"SmartAuto")));
    }
    std::string err;
    Bridge::SaveConfigObject(cfg, err);
}

void GamingModePage::EvaluateSim_Click(IInspectable const&, RoutedEventArgs const&) {
    const std::string proc = Bridge::ToUtf8(SimProcessBox().Text());
    const uint16_t vk = static_cast<uint16_t>(std::strtoul(Bridge::ToUtf8(SimVkBox().Text()).c_str(), nullptr, 10));
    const int32_t ctx = SimCtxCombo().SelectedIndex();
    const int32_t decision = Bridge::EvaluateGamingKey(proc, vk, false, 0, ctx);
    if (decision == 0) {
        SimResultText().Text(L"Quyết định: PassthroughRaw (Bảo toàn phím điều khiển, không chỉnh sửa / không gửi Backspace)");
    } else if (decision == 1) {
        SimResultText().Text(L"Quyết định: AllowVietnamese (An toàn xử lý tiếng Việt qua TSF)");
    } else {
        SimResultText().Text(L"Lỗi tham số kiểm tra");
    }
}

} // namespace winrt::SenKey::WinUI::implementation
