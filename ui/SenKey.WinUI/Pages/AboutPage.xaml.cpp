#include "pch.h"
#include "AboutPage.xaml.h"
#include "Bridge/SenKeyBridge.h"

namespace winrt::SenKey::WinUI::implementation {

AboutPage::AboutPage() {
    InitializeComponent();
    AboutVersionTitle().Text(L"SenKey v" + ::SenKey::WinUI::SenKeyBridge::ToHString(::SenKey::WinUI::SenKeyBridge::Version()));
}

} // namespace winrt::SenKey::WinUI::implementation
