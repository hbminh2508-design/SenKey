// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

#pragma once

#include <string>
#include <vector>
#include <winrt/Windows.Data.Json.h>

namespace SenKey::WinUI {

class SenKeyBridge final {
public:
    static std::string DefaultConfigPathUtf8();
    static std::string Version();
    static std::string DefaultConfigJson();
    static std::string LoadConfigJson();
    static bool SaveConfigJson(const std::string& json, std::string& errOut);

    static std::string TestTyping(
        const std::string& inputUtf8,
        int32_t methodId,
        bool modernStyle,
        bool nfd,
        bool autoRestore,
        bool spellCheck);

    static bool ConvertText(
        const std::string& inputUtf8,
        const std::string& fromCharset,
        const std::string& toCharset,
        bool toUpper,
        bool toLower,
        bool removeTone,
        std::string& resultOut,
        std::string& errOut);

    static int32_t EvaluateGamingKey(
        const std::string& processUtf8,
        uint16_t vk,
        bool isRepeat,
        uint8_t modifiersMask,
        int32_t contextId);

    static std::string DetectConflictsJson();
    static bool ExportBackup(const std::string& configJson, const std::string& outPathUtf8, std::string& errOut);
    static bool ImportBackup(const std::string& inPathUtf8, std::string& configJsonOut, std::string& errOut);

    static bool VerifyUpdateRelease(
        const std::string& currentVer,
        const std::string& releaseJson,
        std::string& resultJsonOut,
        std::string& errOut);
    static int32_t VerifyFileSha256(const std::string& filePathUtf8, const std::string& expectedHex);

    static bool SetAutostart(bool enabled, const std::string& trayExePathUtf8, std::string& errOut);
    static int32_t IsAutostartEnabled();

    // Named Pipe IPC (`\\.\pipe\SenKey.Control.v1`) matching `crates/senkey-settings/src/ipc.rs`
    static bool SendTrayIpcJson(const std::string& requestJson, std::string& responseJsonOut);
    static bool NotifyTrayReloadConfig();
    static bool NotifyTrayToggleMode(std::string& statusJsonOut);

    // UTF-8 <-> winrt::hstring helpers
    static winrt::hstring ToHString(const std::string& utf8);
    static std::string ToUtf8(const winrt::hstring& wstr);
    static winrt::Windows::Data::Json::JsonObject LoadConfigObject();
    static bool SaveConfigObject(const winrt::Windows::Data::Json::JsonObject& obj, std::string& errOut);

    // Local assets and TSF COM registration helpers
    static std::wstring ExeDirectoryW();
    static std::wstring ResolveAssetPathW(const std::wstring& fileName);
    static std::wstring ResolveAssetUriW(const std::wstring& fileName);
    static bool IsTsfRegistered();
    static bool RunRegisterTsfElevated(uint32_t& exitCodeOut);
};

} // namespace SenKey::WinUI
