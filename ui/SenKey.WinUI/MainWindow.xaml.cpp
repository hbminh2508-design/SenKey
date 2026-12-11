#include "pch.h"
#include "MainWindow.xaml.h"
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

namespace winrt::SenKey::WinUI::implementation {

MainWindow::MainWindow() {
    InitializeComponent();
    ExtendsContentIntoTitleBar(true);
    SetTitleBar(AppTitleBar());

    if (auto items = NavView().MenuItems(); items.Size() > 0) {
        NavView().SelectedItem(items.GetAt(0));
    }
    ContentFrame().Navigate(xaml_typename<SenKey::WinUI::OverviewPage>());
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
