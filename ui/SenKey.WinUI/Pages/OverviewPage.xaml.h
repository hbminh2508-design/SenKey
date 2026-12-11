#pragma once
#include "OverviewPage.xaml.g.h"

namespace winrt::SenKey::WinUI::implementation {
struct OverviewPage : OverviewPageT<OverviewPage> {
    OverviewPage();
    void ToggleMode_Click(winrt::Windows::Foundation::IInspectable const&, winrt::Microsoft::UI::Xaml::RoutedEventArgs const&);
    void ScanConflicts_Click(winrt::Windows::Foundation::IInspectable const&, winrt::Microsoft::UI::Xaml::RoutedEventArgs const&);
    void RawKeysBox_TextChanged(winrt::Windows::Foundation::IInspectable const&, winrt::Microsoft::UI::Xaml::Controls::TextChangedEventArgs const&);
private:
    void RefreshStatus();
    void RefreshConflicts();
    void RunPreview();
};
}

namespace winrt::SenKey::WinUI::factory_implementation {
struct OverviewPage : OverviewPageT<OverviewPage, implementation::OverviewPage> {};
}
