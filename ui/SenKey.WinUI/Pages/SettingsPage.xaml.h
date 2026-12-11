#pragma once
#include "SettingsPage.xaml.g.h"

namespace winrt::SenKey::WinUI::implementation {
struct SettingsPage : SettingsPageT<SettingsPage> {
    SettingsPage();
    void SaveSettings_Click(winrt::Windows::Foundation::IInspectable const&, winrt::Microsoft::UI::Xaml::RoutedEventArgs const&);
};
}

namespace winrt::SenKey::WinUI::factory_implementation {
struct SettingsPage : SettingsPageT<SettingsPage, implementation::SettingsPage> {};
}
