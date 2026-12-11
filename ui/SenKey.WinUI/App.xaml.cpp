#include "pch.h"
#include "App.xaml.h"
#include "MainWindow.xaml.h"
#include "Bridge/SenKeyBridge.h"

using namespace winrt;
using namespace Microsoft::UI::Xaml;

namespace winrt::SenKey::WinUI::implementation {

App::App() {
    InitializeComponent();
}

void App::ApplyThemeFromConfig(const std::string& themeName) {
    if (auto app = Application::Current()) {
        if (themeName == "Light") {
            app.RequestedTheme(ApplicationTheme::Light);
        } else if (themeName == "Dark") {
            app.RequestedTheme(ApplicationTheme::Dark);
        }
    }
}

void App::OnLaunched(LaunchActivatedEventArgs const&) {
    auto cfg = ::SenKey::WinUI::SenKeyBridge::LoadConfigObject();
    if (cfg.HasKey(L"appearance")) {
        auto appCfg = cfg.GetNamedObject(L"appearance");
        if (appCfg.HasKey(L"theme")) {
            ApplyThemeFromConfig(::SenKey::WinUI::SenKeyBridge::ToUtf8(appCfg.GetNamedString(L"theme")));
        }
    }
    m_window = make<MainWindow>();
    m_window.Activate();
}

} // namespace winrt::SenKey::WinUI::implementation
