#pragma once
#include "MainWindow.xaml.g.h"

namespace winrt::SenKey::WinUI::implementation {

struct MainWindow : MainWindowT<MainWindow> {
    MainWindow();
    void NavView_SelectionChanged(
        Microsoft::UI::Xaml::Controls::NavigationView const& sender,
        Microsoft::UI::Xaml::Controls::NavigationViewSelectionChangedEventArgs const& args);
};

} // namespace winrt::SenKey::WinUI::implementation

namespace winrt::SenKey::WinUI::factory_implementation {
struct MainWindow : MainWindowT<MainWindow, implementation::MainWindow> {};
}
