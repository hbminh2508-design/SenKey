// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

#include "pch.h"
#include "SenKeyBridge.h"
#include "senkey_ffi.h"

#include <cstring>
#include <shlobj.h>

namespace SenKey::WinUI {

namespace {

struct UniqueFfiStr {
    char* ptr{nullptr};
    explicit UniqueFfiStr(char* p) noexcept : ptr(p) {}
    ~UniqueFfiStr() {
        if (ptr != nullptr) {
            senkey_string_free(ptr);
        }
    }
    UniqueFfiStr(const UniqueFfiStr&) = delete;
    UniqueFfiStr& operator=(const UniqueFfiStr&) = delete;
};

std::string ConsumeFfi(char* p) {
    UniqueFfiStr guard(p);
    return p != nullptr ? std::string(p) : std::string();
}

} // namespace

std::string SenKeyBridge::DefaultConfigPathUtf8() {
    wchar_t* appData = nullptr;
    if (SUCCEEDED(SHGetKnownFolderPath(FOLDERID_RoamingAppData, 0, nullptr, &appData)) && appData != nullptr) {
        std::wstring path(appData);
        CoTaskMemFree(appData);
        path += L"\\SenKey\\config.toml";
        return ToUtf8(winrt::hstring(path));
    }
    return "SenKey\\config.toml";
}

std::string SenKeyBridge::Version() {
    const char* v = senkey_version();
    return v != nullptr ? std::string(v) : std::string();
}

std::string SenKeyBridge::DefaultConfigJson() {
    return ConsumeFfi(senkey_default_config_json());
}

std::string SenKeyBridge::LoadConfigJson() {
    const std::string path = DefaultConfigPathUtf8();
    return ConsumeFfi(senkey_config_load_json(path.c_str()));
}

bool SenKeyBridge::SaveConfigJson(const std::string& json, std::string& errOut) {
    char* rawErr = nullptr;
    const std::string path = DefaultConfigPathUtf8();
    const int32_t rc = senkey_config_save_json(path.c_str(), json.c_str(), &rawErr);
    errOut = ConsumeFfi(rawErr);
    if (rc == 0) {
        NotifyTrayReloadConfig();
        return true;
    }
    return false;
}

std::string SenKeyBridge::TestTyping(
    const std::string& inputUtf8,
    int32_t methodId,
    bool modernStyle,
    bool nfd,
    bool autoRestore,
    bool spellCheck) {
    return ConsumeFfi(senkey_engine_test_input(
        inputUtf8.c_str(), methodId, modernStyle, nfd, autoRestore, spellCheck));
}

bool SenKeyBridge::ConvertText(
    const std::string& inputUtf8,
    const std::string& fromCharset,
    const std::string& toCharset,
    bool toUpper,
    bool toLower,
    bool removeTone,
    std::string& resultOut,
    std::string& errOut) {
    char* rawErr = nullptr;
    char* rawOut = senkey_convert_text(
        inputUtf8.c_str(),
        fromCharset.c_str(),
        toCharset.c_str(),
        toUpper,
        toLower,
        removeTone,
        &rawErr);
    errOut = ConsumeFfi(rawErr);
    if (rawOut == nullptr) {
        return false;
    }
    resultOut = ConsumeFfi(rawOut);
    return true;
}

int32_t SenKeyBridge::EvaluateGamingKey(
    const std::string& processUtf8,
    uint16_t vk,
    bool isRepeat,
    uint8_t modifiersMask,
    int32_t contextId) {
    return senkey_gaming_evaluate(processUtf8.c_str(), vk, isRepeat, modifiersMask, contextId);
}

std::string SenKeyBridge::DetectConflictsJson() {
    return ConsumeFfi(senkey_detect_conflicts_json());
}

bool SenKeyBridge::ExportBackup(const std::string& configJson, const std::string& outPathUtf8, std::string& errOut) {
    char* rawErr = nullptr;
    const int32_t rc = senkey_backup_export(configJson.c_str(), outPathUtf8.c_str(), &rawErr);
    errOut = ConsumeFfi(rawErr);
    return rc == 0;
}

bool SenKeyBridge::ImportBackup(const std::string& inPathUtf8, std::string& configJsonOut, std::string& errOut) {
    char* rawErr = nullptr;
    char* rawOut = senkey_backup_import(inPathUtf8.c_str(), &rawErr);
    errOut = ConsumeFfi(rawErr);
    if (rawOut == nullptr) {
        return false;
    }
    configJsonOut = ConsumeFfi(rawOut);
    return true;
}

bool SenKeyBridge::VerifyUpdateRelease(
    const std::string& currentVer,
    const std::string& releaseJson,
    std::string& resultJsonOut,
    std::string& errOut) {
    char* rawErr = nullptr;
    char* rawOut = senkey_verify_update_release(currentVer.c_str(), releaseJson.c_str(), &rawErr);
    errOut = ConsumeFfi(rawErr);
    if (rawOut == nullptr) {
        return false;
    }
    resultJsonOut = ConsumeFfi(rawOut);
    return true;
}

int32_t SenKeyBridge::VerifyFileSha256(const std::string& filePathUtf8, const std::string& expectedHex) {
    return senkey_verify_file_sha256(filePathUtf8.c_str(), expectedHex.c_str());
}

bool SenKeyBridge::SetAutostart(bool enabled, const std::string& trayExePathUtf8, std::string& errOut) {
    char* rawErr = nullptr;
    const int32_t rc = senkey_autostart_set(enabled, trayExePathUtf8.c_str(), &rawErr);
    errOut = ConsumeFfi(rawErr);
    return rc == 0;
}

int32_t SenKeyBridge::IsAutostartEnabled() {
    return senkey_autostart_is_enabled();
}

bool SenKeyBridge::SendTrayIpcJson(const std::string& requestJson, std::string& responseJsonOut) {
    HANDLE pipe = CreateFileW(
        L"\\\\.\\pipe\\SenKey.Control.v1",
        GENERIC_READ | GENERIC_WRITE,
        0,
        nullptr,
        OPEN_EXISTING,
        0,
        nullptr);
    if (pipe == INVALID_HANDLE_VALUE) {
        return false;
    }

    const uint32_t reqLen = static_cast<uint32_t>(requestJson.size());
    DWORD written = 0;
    const bool okWriteLen = WriteFile(pipe, &reqLen, sizeof(reqLen), &written, nullptr) && written == sizeof(reqLen);
    const bool okWriteBody = okWriteLen && (reqLen == 0 || (WriteFile(pipe, requestJson.data(), reqLen, &written, nullptr) && written == reqLen));
    if (!okWriteBody) {
        CloseHandle(pipe);
        return false;
    }

    uint32_t respLen = 0;
    DWORD bytesRead = 0;
    if (!ReadFile(pipe, &respLen, sizeof(respLen), &bytesRead, nullptr) || bytesRead != sizeof(respLen) || respLen > 1024U * 1024U) {
        CloseHandle(pipe);
        return false;
    }
    std::string buf(respLen, '\0');
    size_t total = 0;
    while (total < respLen) {
        DWORD chunk = 0;
        if (!ReadFile(pipe, buf.data() + total, static_cast<DWORD>(respLen - total), &chunk, nullptr) || chunk == 0) {
            CloseHandle(pipe);
            return false;
        }
        total += chunk;
    }
    CloseHandle(pipe);
    responseJsonOut = std::move(buf);
    return true;
}

bool SenKeyBridge::NotifyTrayReloadConfig() {
    std::string resp;
    return SendTrayIpcJson("\"ReloadConfig\"", resp);
}

bool SenKeyBridge::NotifyTrayToggleMode(std::string& statusJsonOut) {
    return SendTrayIpcJson("\"ToggleVietMode\"", statusJsonOut);
}

winrt::hstring SenKeyBridge::ToHString(const std::string& utf8) {
    if (utf8.empty()) {
        return winrt::hstring{};
    }
    const int needed = MultiByteToWideChar(CP_UTF8, 0, utf8.data(), static_cast<int>(utf8.size()), nullptr, 0);
    if (needed <= 0) {
        return winrt::hstring{};
    }
    std::wstring wide(static_cast<size_t>(needed), L'\0');
    MultiByteToWideChar(CP_UTF8, 0, utf8.data(), static_cast<int>(utf8.size()), wide.data(), needed);
    return winrt::hstring(wide);
}

std::string SenKeyBridge::ToUtf8(const winrt::hstring& wstr) {
    if (wstr.empty()) {
        return {};
    }
    const int needed = WideCharToMultiByte(CP_UTF8, 0, wstr.c_str(), static_cast<int>(wstr.size()), nullptr, 0, nullptr, nullptr);
    if (needed <= 0) {
        return {};
    }
    std::string utf8(static_cast<size_t>(needed), '\0');
    WideCharToMultiByte(CP_UTF8, 0, wstr.c_str(), static_cast<int>(wstr.size()), utf8.data(), needed, nullptr, nullptr);
    return utf8;
}

winrt::Windows::Data::Json::JsonObject SenKeyBridge::LoadConfigObject() {
    winrt::Windows::Data::Json::JsonObject obj;
    if (winrt::Windows::Data::Json::JsonObject::TryParse(ToHString(LoadConfigJson()), obj)) {
        return obj;
    }
    winrt::Windows::Data::Json::JsonObject::TryParse(ToHString(DefaultConfigJson()), obj);
    return obj;
}

bool SenKeyBridge::SaveConfigObject(const winrt::Windows::Data::Json::JsonObject& obj, std::string& errOut) {
    return SaveConfigJson(ToUtf8(obj.Stringify()), errOut);
}

std::wstring SenKeyBridge::ExeDirectoryW() {
    wchar_t buf[1024]{};
    const DWORD len = GetModuleFileNameW(nullptr, buf, static_cast<DWORD>(std::size(buf)));
    if (len == 0 || len >= std::size(buf)) {
        return {};
    }
    std::wstring path(buf, len);
    const auto slash = path.find_last_of(L"\\/");
    return slash != std::wstring::npos ? path.substr(0, slash) : std::wstring{};
}

std::wstring SenKeyBridge::ResolveAssetPathW(const std::wstring& fileName) {
    const auto dir = ExeDirectoryW();
    if (!dir.empty()) {
        std::filesystem::path candidate = std::filesystem::path(dir) / L"Assets" / fileName;
        if (std::filesystem::exists(candidate)) {
            return candidate.wstring();
        }
    }
    return L"ms-appx:///Assets/" + fileName;
}

std::wstring SenKeyBridge::ResolveAssetUriW(const std::wstring& fileName) {
    const auto raw = ResolveAssetPathW(fileName);
    if (raw.rfind(L"ms-appx://", 0) == 0) {
        return raw;
    }
    wchar_t uriBuf[2048]{};
    DWORD uriLen = static_cast<DWORD>(std::size(uriBuf));
    if (SUCCEEDED(UrlCreateFromPathW(raw.c_str(), uriBuf, &uriLen, 0))) {
        return std::wstring(uriBuf);
    }
    return L"ms-appx:///Assets/" + fileName;
}

bool SenKeyBridge::IsTsfRegistered() {
    HKEY clsidKey = nullptr;
    const wchar_t* clsidSub = L"Software\\Classes\\CLSID\\{A7C49B12-4F8E-4D1B-9A36-5E71F082D419}\\InprocServer32";
    if (RegOpenKeyExW(HKEY_LOCAL_MACHINE, clsidSub, 0, KEY_READ, &clsidKey) != ERROR_SUCCESS) {
        return false;
    }

    wchar_t regPath[1024]{};
    DWORD bytes = sizeof(regPath);
    DWORD regType = 0;
    const LONG q = RegQueryValueExW(clsidKey, nullptr, nullptr, &regType, reinterpret_cast<LPBYTE>(regPath), &bytes);
    RegCloseKey(clsidKey);
    if (q != ERROR_SUCCESS || regType != REG_SZ) {
        return false;
    }

    HKEY tipKey = nullptr;
    const wchar_t* tipSub = L"SOFTWARE\\Microsoft\\CTF\\TIP\\{A7C49B12-4F8E-4D1B-9A36-5E71F082D419}";
    if (RegOpenKeyExW(HKEY_LOCAL_MACHINE, tipSub, 0, KEY_READ, &tipKey) != ERROR_SUCCESS) {
        return false;
    }
    RegCloseKey(tipKey);

    const std::wstring exeDir = ExeDirectoryW();
    if (!exeDir.empty()) {
        const auto localDll = std::filesystem::path(exeDir) / L"senkey_tsf.dll";
        if (std::filesystem::exists(localDll)) {
            return _wcsicmp(regPath, localDll.c_str()) == 0;
        }
    }
    return std::filesystem::exists(regPath);
}

bool SenKeyBridge::RunRegisterTsfElevated(uint32_t& exitCodeOut) {
    exitCodeOut = 1;
    const std::wstring dir = ExeDirectoryW();
    if (dir.empty()) {
        return false;
    }
    const auto dll = std::filesystem::path(dir) / L"senkey_tsf.dll";
    if (!std::filesystem::exists(dll)) {
        return false;
    }
    const std::wstring params = L"/C icacls \"" + dir + L"\" /grant \"*S-1-15-2-1:(OI)(CI)(RX)\" /T >nul & regsvr32 /s \"" + dll.wstring() + L"\"";
    SHELLEXECUTEINFOW sei{};
    sei.cbSize = sizeof(sei);
    sei.fMask = SEE_MASK_NOCLOSEPROCESS;
    sei.lpVerb = L"runas";
    sei.lpFile = L"cmd.exe";
    sei.lpParameters = params.c_str();
    sei.nShow = SW_HIDE;
    if (!ShellExecuteExW(&sei)) {
        return false;
    }
    if (sei.hProcess != nullptr) {
        WaitForSingleObject(sei.hProcess, INFINITE);
        DWORD code = 1;
        GetExitCodeProcess(sei.hProcess, &code);
        CloseHandle(sei.hProcess);
        exitCodeOut = code;
        return code == 0;
    }
    return false;
}

} // namespace SenKey::WinUI
