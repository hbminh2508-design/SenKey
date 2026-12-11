#pragma once
#include "UpdatesPage.xaml.g.h"

namespace winrt::SenKey::WinUI::implementation {
struct UpdatesPage : UpdatesPageT<UpdatesPage> {
    UpdatesPage();
    void VerifyRelease_Click(winrt::Windows::Foundation::IInspectable const&, winrt::Microsoft::UI::Xaml::RoutedEventArgs const&);
    void VerifyFile_Click(winrt::Windows::Foundation::IInspectable const&, winrt::Microsoft::UI::Xaml::RoutedEventArgs const&);
};
}

namespace winrt::SenKey::WinUI::factory_implementation {
struct UpdatesPage : UpdatesPageT<UpdatesPage, implementation::UpdatesPage> {};
}
