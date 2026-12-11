/* SenKey - Panic-safe C ABI for native C++/WinRT + WinUI 3 settings UI
 * Copyright (C) 2026 SenKey Contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

#ifndef SENKEY_FFI_H
#define SENKEY_FFI_H

#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Returns a static UTF-8 version string (do NOT free). */
const char* senkey_version(void);

/* Frees any heap string returned by senkey_* functions. Safe on NULL. */
void senkey_string_free(char* ptr);

/* Returns default configuration serialized as UTF-8 JSON. Caller frees with senkey_string_free. */
char* senkey_default_config_json(void);

/* Loads TOML config from path_utf8 (or returns defaults if missing) as UTF-8 JSON. */
char* senkey_config_load_json(const char* path_utf8);

/* Validates config_json and writes atomic TOML to path_utf8. Returns 0 on success, non-zero on error. */
int32_t senkey_config_save_json(const char* path_utf8, const char* config_json, char** err_out);

/* Live typing test helper for Overview / Input Settings preview box. */
char* senkey_engine_test_input(
    const char* input_utf8,
    int32_t method_id,
    bool modern_style,
    bool nfd,
    bool auto_restore,
    bool spell_check);

/* Converts UTF-8 text between Vietnamese charsets (see senkey-converter names). */
char* senkey_convert_text(
    const char* input_utf8,
    const char* from_charset,
    const char* to_charset,
    bool to_upper,
    bool to_lower,
    bool remove_tone,
    char** err_out);

/* Evaluates Smart Gaming Mode decision: 0 = PassthroughRaw, 1 = AllowVietnamese, <0 = invalid input. */
int32_t senkey_gaming_evaluate(
    const char* process_utf8,
    uint16_t vk,
    bool is_repeat,
    uint8_t modifiers_mask,
    int32_t context_id);

/* Scans running processes and Windows keyboard layouts for IME conflicts; returns JSON array. */
char* senkey_detect_conflicts_json(void);

/* Exports SHA-256-verified backup JSON bundle from config_json to out_path_utf8. Returns 0 on success. */
int32_t senkey_backup_export(const char* config_json, const char* out_path_utf8, char** err_out);

/* Imports backup JSON bundle from in_path_utf8, verifies SHA-256 integrity, returns config JSON. */
char* senkey_backup_import(const char* in_path_utf8, char** err_out);

/* Parses GitHub Releases JSON and verifies SemVer upgrade availability + expected asset SHA-256. */
char* senkey_verify_update_release(
    const char* current_ver,
    const char* release_json,
    char** err_out);

/* Verifies a downloaded installer/archive against expected_hex SHA-256. Returns 1 match, 0 mismatch, <0 error. */
int32_t senkey_verify_file_sha256(const char* file_path_utf8, const char* expected_hex);

/* Configures non-admin HKCU Run autostart on Windows. Returns 0 on success. */
int32_t senkey_autostart_set(bool enabled, const char* exe_path_utf8, char** err_out);

/* Queries Windows HKCU Run autostart state: 1 enabled, 0 disabled, <0 error. */
int32_t senkey_autostart_is_enabled(void);

#ifdef __cplusplus
}
#endif

#endif /* SENKEY_FFI_H */
