#pragma once
#include "GamingModePage.xaml.g.h"

namespace winrt::SenKey::WinUI::implementation {
struct GamingModePage : GamingModePageT<GamingModePage> {
    GamingModePage();
    void SaveGaming_Click(winrt::Windows::Foundation::IInspectable const&, winrt::Microsoft::UI::Xaml::RoutedEventArgs const&);
    void AddProfile_Click(winrt::Windows::Foundation::IInspectable const&, winrt::Microsoft::UI::Xaml::RoutedEventArgs const&);
    void RemoveProfile_Click(winrt::Windows::Foundation::IInspectable const&, winrt::Microsoft::UI::Xaml::RoutedEventArgs const&);
    void EvaluateSim_Click(winrt::Windows::Foundation::IInspectable const&, winrt::Microsoft::UI::Xaml::RoutedEventArgs const&);
private:
    void ReloadList();
};
}

namespace winrt::SenKey::WinUI::factory_implementation {
struct GamingModePage : GamingModePageT<GamingModePage, implementation::GamingModePage> {};
}
