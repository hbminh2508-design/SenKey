#pragma once
#include "MacrosPage.xaml.g.h"

namespace winrt::SenKey::WinUI::implementation {
struct MacrosPage : MacrosPageT<MacrosPage> {
    MacrosPage();
    void AddMacro_Click(winrt::Windows::Foundation::IInspectable const&, winrt::Microsoft::UI::Xaml::RoutedEventArgs const&);
    void RemoveMacro_Click(winrt::Windows::Foundation::IInspectable const&, winrt::Microsoft::UI::Xaml::RoutedEventArgs const&);
    void SaveOptions_Click(winrt::Windows::Foundation::IInspectable const&, winrt::Microsoft::UI::Xaml::RoutedEventArgs const&);
private:
    void Reload();
};
}

namespace winrt::SenKey::WinUI::factory_implementation {
struct MacrosPage : MacrosPageT<MacrosPage, implementation::MacrosPage> {};
}
