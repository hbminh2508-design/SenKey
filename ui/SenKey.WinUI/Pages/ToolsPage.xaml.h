#pragma once
#include "ToolsPage.xaml.g.h"

namespace winrt::SenKey::WinUI::implementation {
struct ToolsPage : ToolsPageT<ToolsPage> {
    ToolsPage();
    void Convert_Click(winrt::Windows::Foundation::IInspectable const&, winrt::Microsoft::UI::Xaml::RoutedEventArgs const&);
    void ExportBackup_Click(winrt::Windows::Foundation::IInspectable const&, winrt::Microsoft::UI::Xaml::RoutedEventArgs const&);
    void ImportBackup_Click(winrt::Windows::Foundation::IInspectable const&, winrt::Microsoft::UI::Xaml::RoutedEventArgs const&);
};
}

namespace winrt::SenKey::WinUI::factory_implementation {
struct ToolsPage : ToolsPageT<ToolsPage, implementation::ToolsPage> {};
}
