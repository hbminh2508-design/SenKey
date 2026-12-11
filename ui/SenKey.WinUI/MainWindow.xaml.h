#pragma once
#include "MainWindow.g.h"
#include <string>

namespace winrt::SenKey::WinUI::implementation {

struct MainWindow : MainWindowT<MainWindow> {
    MainWindow();
    void NavView_SelectionChanged(
        Microsoft::UI::Xaml::Controls::NavigationView const& sender,
        Microsoft::UI::Xaml::Controls::NavigationViewSelectionChangedEventArgs const& args);
    static void ApplyRootTheme(const std::string& themeName);
};

} // namespace winrt::SenKey::WinUI::implementation

namespace winrt::SenKey::WinUI::factory_implementation {
struct MainWindow : MainWindowT<MainWindow, implementation::MainWindow> {};
}
