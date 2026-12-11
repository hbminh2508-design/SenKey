#pragma once
#include "App.xaml.g.h"

namespace winrt::SenKey::WinUI::implementation {

struct App : AppT<App> {
    App();
    void OnLaunched(Microsoft::UI::Xaml::LaunchActivatedEventArgs const&);
    static void ApplyThemeFromConfig(const std::string& themeName);

private:
    winrt::Microsoft::UI::Xaml::Window m_window{nullptr};
};

} // namespace winrt::SenKey::WinUI::implementation
