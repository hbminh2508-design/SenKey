// SenKey - C++ Reference Wrapper over unmodified upstream X-UniKey 1.0.4
// SPDX-License-Identifier: GPL-3.0-or-later

#include <cstring>
#include <stdint.h>
#include "ukengine.h"
#include "vnconv.h"

struct UkRefHandle {
    UkSharedMem ctrl;
    UkEngine engine;
    int shift_pressed;
    int caps_lock_on;
};

static thread_local UkRefHandle *g_active_kb = nullptr;

static void check_kb_case(int *pShift, int *pCaps) {
    if (g_active_kb) {
        *pShift = g_active_kb->shift_pressed;
        *pCaps = g_active_kb->caps_lock_on;
    } else {
        *pShift = 0;
        *pCaps = 0;
    }
}

static bool g_setup_done = false;

extern "C" {

UkRefHandle *uk_ref_create() {
    if (!g_setup_done) {
        SetupUnikeyEngine();
        g_setup_done = true;
    }
    auto *h = new UkRefHandle();
    std::memset(&h->ctrl, 0, sizeof(h->ctrl));
    h->ctrl.input.init();
    h->ctrl.macStore.init();
    h->ctrl.vietKey = 1;
    h->ctrl.usrKeyMapLoaded = 0;
    h->ctrl.charsetId = CONV_CHARSET_XUTF8;
    h->ctrl.initialized = 1;
    h->ctrl.options.freeMarking = 1;
    h->ctrl.options.modernStyle = 0;
    h->ctrl.options.macroEnabled = 0;
    h->ctrl.options.useUnicodeClipboard = 0;
    h->ctrl.options.alwaysMacro = 0;
    h->ctrl.options.strictSpellCheck = 0;
    h->ctrl.options.spellCheckEnabled = 1;
    h->ctrl.options.autoNonVnRestore = 0;
    h->shift_pressed = 0;
    h->caps_lock_on = 0;
    h->engine.setCtrlInfo(&h->ctrl);
    h->engine.setCheckKbCaseFunc(&check_kb_case);
    return h;
}

void uk_ref_destroy(UkRefHandle *h) {
    delete h;
}

void uk_ref_reset(UkRefHandle *h) {
    if (h) h->engine.reset();
}

void uk_ref_set_viet_key(UkRefHandle *h, int enabled) {
    if (h) h->ctrl.vietKey = enabled ? 1 : 0;
}

void uk_ref_set_im(UkRefHandle *h, int im) {
    if (!h) return;
    h->ctrl.input.setIM(static_cast<UkInputMethod>(im));
    h->engine.reset();
}

void uk_ref_set_charset(UkRefHandle *h, int charset_id) {
    if (!h) return;
    h->ctrl.charsetId = charset_id;
    h->engine.reset();
}

void uk_ref_set_options(
    UkRefHandle *h,
    int free_marking,
    int modern_style,
    int macro_enabled,
    int spell_check,
    int auto_non_vn_restore
) {
    if (!h) return;
    h->ctrl.options.freeMarking = free_marking;
    h->ctrl.options.modernStyle = modern_style;
    h->ctrl.options.macroEnabled = macro_enabled;
    h->ctrl.options.spellCheckEnabled = spell_check;
    h->ctrl.options.autoNonVnRestore = auto_non_vn_restore;
}

void uk_ref_set_caps(UkRefHandle *h, int shift_pressed, int caps_lock_on) {
    if (!h) return;
    h->shift_pressed = shift_pressed;
    h->caps_lock_on = caps_lock_on;
}

int uk_ref_add_macro(UkRefHandle *h, const char *key, const char *text) {
    if (!h || !key || !text) return -1;
    return h->ctrl.macStore.addItem(key, text, CONV_CHARSET_UNIUTF8);
}

int uk_ref_process(
    UkRefHandle *h,
    unsigned int key_code,
    int *out_backs,
    unsigned char *out_buf,
    int *out_size,
    int *out_type
) {
    if (!h || !out_backs || !out_buf || !out_size || !out_type) return 0;
    g_active_kb = h;
    UkOutputType t = UkCharOutput;
    int backs = 0;
    int ret = h->engine.process(key_code, backs, out_buf, *out_size, t);
    *out_backs = backs;
    *out_type = static_cast<int>(t);
    g_active_kb = nullptr;
    return ret;
}

int uk_ref_process_backspace(
    UkRefHandle *h,
    int *out_backs,
    unsigned char *out_buf,
    int *out_size,
    int *out_type
) {
    if (!h || !out_backs || !out_buf || !out_size || !out_type) return 0;
    g_active_kb = h;
    UkOutputType t = UkCharOutput;
    int backs = 0;
    int ret = h->engine.processBackspace(backs, out_buf, *out_size, t);
    *out_backs = backs;
    *out_type = static_cast<int>(t);
    g_active_kb = nullptr;
    return ret;
}

int uk_ref_restore_keystrokes(
    UkRefHandle *h,
    int *out_backs,
    unsigned char *out_buf,
    int *out_size,
    int *out_type
) {
    if (!h || !out_backs || !out_buf || !out_size || !out_type) return 0;
    g_active_kb = h;
    UkOutputType t = UkCharOutput;
    int backs = 0;
    int ret = h->engine.restoreKeyStrokes(backs, out_buf, *out_size, t);
    *out_backs = backs;
    *out_type = static_cast<int>(t);
    g_active_kb = nullptr;
    return ret;
}

} // extern "C"
