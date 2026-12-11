#pragma once
#include "AppearancePage.xaml.g.h"

namespace winrt::SenKey::WinUI::implementation {
struct AppearancePage : AppearancePageT<AppearancePage> {
    AppearancePage();
    void SaveAppearance_Click(winrt::Windows::Foundation::IInspectable const&, winrt::Microsoft::UI::Xaml::RoutedEventArgs const&);
};
}

namespace winrt::SenKey::WinUI::factory_implementation {
struct AppearancePage : AppearancePageT<AppearancePage, implementation::AppearancePage> {};
}
