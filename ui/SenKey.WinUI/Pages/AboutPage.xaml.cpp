#include "pch.h"
#include "AboutPage.xaml.h"
#if __has_include("AboutPage.g.cpp")
#include "AboutPage.g.cpp"
#endif
#include "Bridge/SenKeyBridge.h"

using namespace winrt;
using namespace Microsoft::UI::Xaml::Media::Imaging;

namespace winrt::SenKey::WinUI::implementation {

AboutPage::AboutPage() {
    InitializeComponent();
    AboutVersionTitle().Text(L"SenKey v" + ::SenKey::WinUI::SenKeyBridge::ToHString(::SenKey::WinUI::SenKeyBridge::Version()));
    try {
        const auto logoPath = ::SenKey::WinUI::SenKeyBridge::ResolveAssetUriW(L"SenKeyLogo.png");
        AboutLogoImage().Source(BitmapImage(Windows::Foundation::Uri(hstring(logoPath))));
    } catch (...) {
    }
}

} // namespace winrt::SenKey::WinUI::implementation
