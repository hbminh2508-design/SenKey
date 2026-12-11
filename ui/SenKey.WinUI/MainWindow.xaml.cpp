#include "pch.h"
#include "MainWindow.xaml.h"
#if __has_include("MainWindow.g.cpp")
#include "MainWindow.g.cpp"
#endif
#include "Bridge/SenKeyBridge.h"
#include "Pages/OverviewPage.xaml.h"
#include "Pages/InputPage.xaml.h"
#include "Pages/GamingModePage.xaml.h"
#include "Pages/AppCompatPage.xaml.h"
#include "Pages/MacrosPage.xaml.h"
#include "Pages/ToolsPage.xaml.h"
#include "Pages/AppearancePage.xaml.h"
#include "Pages/SettingsPage.xaml.h"
#include "Pages/UpdatesPage.xaml.h"
#include "Pages/AboutPage.xaml.h"

using namespace winrt;
using namespace Microsoft::UI::Xaml;
using namespace Microsoft::UI::Xaml::Controls;
using namespace Microsoft::UI::Xaml::Media::Imaging;
using Bridge = ::SenKey::WinUI::SenKeyBridge;

namespace winrt::SenKey::WinUI::implementation {

namespace {
MainWindow* g_activeMainWindow{nullptr};
} // namespace

MainWindow::MainWindow() {
    InitializeComponent();
    g_activeMainWindow = this;
    Closed([](auto const&, auto const&) {
        g_activeMainWindow = nullptr;
    });

    ExtendsContentIntoTitleBar(true);
    SetTitleBar(AppTitleBar());

    try {
        if (auto appWin = this->AppWindow()) {
            appWin.Resize({900, 650});
            const auto icoPath = Bridge::ResolveAssetPathW(L"SenKeyApp.ico");
            if (icoPath.rfind(L"ms-appx://", 0) != 0) {
                appWin.SetIcon(hstring(icoPath));
            }
        }
    } catch (...) {
    }

    try {
        const auto titleIcon = Bridge::ResolveAssetUriW(L"SenKeyIcon.png");
        TitleBarIcon().Source(BitmapImage(Windows::Foundation::Uri(hstring(titleIcon))));
    } catch (...) {
    }

    auto cfg = Bridge::LoadConfigObject();
    if (cfg.HasKey(L"appearance")) {
        auto appCfg = cfg.GetNamedObject(L"appearance");
        if (appCfg.HasKey(L"theme")) {
            ApplyRootTheme(Bridge::ToUtf8(appCfg.GetNamedString(L"theme")));
        }
    }

    if (auto items = NavView().MenuItems(); items.Size() > 0) {
        NavView().SelectedItem(items.GetAt(0));
    }
}

void MainWindow::ApplyRootTheme(const std::string& themeName) {
    if (g_activeMainWindow == nullptr) {
        return;
    }
    ElementTheme target = ElementTheme::Default;
    if (themeName == "Light") {
        target = ElementTheme::Light;
    } else if (themeName == "Dark") {
        target = ElementTheme::Dark;
    }
    g_activeMainWindow->RootGrid().RequestedTheme(target);
}

void MainWindow::NavView_SelectionChanged(
    NavigationView const&,
    NavigationViewSelectionChangedEventArgs const& args) {
    auto item = args.SelectedItem().try_as<NavigationViewItem>();
    if (!item) {
        return;
    }
    const auto tag = unbox_value_or<hstring>(item.Tag(), L"");
    if (tag == L"Overview") {
        ContentFrame().Navigate(xaml_typename<SenKey::WinUI::OverviewPage>());
    } else if (tag == L"Input") {
        ContentFrame().Navigate(xaml_typename<SenKey::WinUI::InputPage>());
    } else if (tag == L"GamingMode") {
        ContentFrame().Navigate(xaml_typename<SenKey::WinUI::GamingModePage>());
    } else if (tag == L"AppCompat") {
        ContentFrame().Navigate(xaml_typename<SenKey::WinUI::AppCompatPage>());
    } else if (tag == L"Macros") {
        ContentFrame().Navigate(xaml_typename<SenKey::WinUI::MacrosPage>());
    } else if (tag == L"Tools") {
        ContentFrame().Navigate(xaml_typename<SenKey::WinUI::ToolsPage>());
    } else if (tag == L"Appearance") {
        ContentFrame().Navigate(xaml_typename<SenKey::WinUI::AppearancePage>());
    } else if (tag == L"Settings") {
        ContentFrame().Navigate(xaml_typename<SenKey::WinUI::SettingsPage>());
    } else if (tag == L"Updates") {
        ContentFrame().Navigate(xaml_typename<SenKey::WinUI::UpdatesPage>());
    } else if (tag == L"About") {
        ContentFrame().Navigate(xaml_typename<SenKey::WinUI::AboutPage>());
    }
}

} // namespace winrt::SenKey::WinUI::implementation
