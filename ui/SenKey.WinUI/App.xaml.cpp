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
    MainWindow::ApplyRootTheme(themeName);
}

void App::OnLaunched(LaunchActivatedEventArgs const&) {
    m_window = make<MainWindow>();
    m_window.Activate();
}

} // namespace winrt::SenKey::WinUI::implementation
