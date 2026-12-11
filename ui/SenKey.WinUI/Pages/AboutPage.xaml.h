#pragma once
#include "AboutPage.xaml.g.h"

namespace winrt::SenKey::WinUI::implementation {
struct AboutPage : AboutPageT<AboutPage> {
    AboutPage();
};
}

namespace winrt::SenKey::WinUI::factory_implementation {
struct AboutPage : AboutPageT<AboutPage, implementation::AboutPage> {};
}
