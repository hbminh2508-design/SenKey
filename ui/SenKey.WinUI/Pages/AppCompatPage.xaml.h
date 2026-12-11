#pragma once
#include "AppCompatPage.xaml.g.h"

namespace winrt::SenKey::WinUI::implementation {
struct AppCompatPage : AppCompatPageT<AppCompatPage> {
    AppCompatPage();
    void SaveAppPref_Click(winrt::Windows::Foundation::IInspectable const&, winrt::Microsoft::UI::Xaml::RoutedEventArgs const&);
    void RemoveAppPref_Click(winrt::Windows::Foundation::IInspectable const&, winrt::Microsoft::UI::Xaml::RoutedEventArgs const&);
    void ScanConflicts_Click(winrt::Windows::Foundation::IInspectable const&, winrt::Microsoft::UI::Xaml::RoutedEventArgs const&);
private:
    void Reload();
};
}

namespace winrt::SenKey::WinUI::factory_implementation {
struct AppCompatPage : AppCompatPageT<AppCompatPage, implementation::AppCompatPage> {};
}
