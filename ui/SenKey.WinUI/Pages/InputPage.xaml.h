#pragma once
#include "InputPage.xaml.g.h"

namespace winrt::SenKey::WinUI::implementation {
struct InputPage : InputPageT<InputPage> {
    InputPage();
    void SaveInput_Click(winrt::Windows::Foundation::IInspectable const&, winrt::Microsoft::UI::Xaml::RoutedEventArgs const&);
private:
    void LoadFromConfig();
};
}

namespace winrt::SenKey::WinUI::factory_implementation {
struct InputPage : InputPageT<InputPage, implementation::InputPage> {};
}
