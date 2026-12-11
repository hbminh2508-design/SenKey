// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

#![forbid(unsafe_code)]

//! Safe Rust TSF session controller managing per-context engines, composition spans,
//! Smart Gaming Mode gating, modifier pass-through, and per-app VIE/ENG persistence.

use std::collections::HashMap;

use senkey_engine::{InputMethod, OutputEncoding, SenKeyEngine};
use senkey_gaming::{GamingDecision, ModifierState, SmartGamingEngine, TextInputContext};
use senkey_settings::config::{
    InputMethodConfig, OutputEncodingConfig, PerAppPreference, SenKeyConfig, ToneStyleConfig,
};

/// Virtual-key codes handled explicitly by the TSF session layer.
pub const VK_BACK: u16 = 0x08;
pub const VK_TAB: u16 = 0x09;
pub const VK_RETURN: u16 = 0x0D;
pub const VK_SHIFT: u16 = 0x10;
pub const VK_CONTROL: u16 = 0x11;
pub const VK_MENU: u16 = 0x12;
pub const VK_ESCAPE: u16 = 0x1B;
pub const VK_CAPITAL: u16 = 0x14;
pub const VK_LSHIFT: u16 = 0xA0;
pub const VK_RSHIFT: u16 = 0xA1;
pub const VK_LCONTROL: u16 = 0xA2;
pub const VK_RCONTROL: u16 = 0xA3;
pub const VK_LMENU: u16 = 0xA4;
pub const VK_RMENU: u16 = 0xA5;
pub const VK_LWIN: u16 = 0x5B;
pub const VK_RWIN: u16 = 0x5C;

/// Normalized keydown input delivered by TSF `ITfKeyEventSink`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyInputEvent {
    pub vk: u16,
    pub unicode_char: Option<char>,
    pub is_repeat: bool,
    pub modifiers: ModifierState,
    pub caps_lock: bool,
    pub context: TextInputContext,
}

/// Composition mutation TSF should execute synchronously in `DoEditSession`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompositionAction {
    /// Update (or start) the active TSF composition range with new UTF-16 text,
    /// placing the caret at the end of the composition. Key event is consumed.
    Update(String),
    /// Replace active composition with empty text and close composition span.
    /// Key event is consumed (e.g., Backspace deleting the final composing char).
    ClearAndConsume,
    /// Replace active composition with finalized text and close composition span,
    /// consuming the trigger key (e.g., macro expansion or English auto-restore on space).
    CommitAndConsume(String),
    /// Finalize active composition text and close composition span, then let Windows
    /// deliver the current key event normally (e.g., Ctrl+Z, Enter, arrows, word break).
    CommitAndPassThrough(String),
}

/// High-level disposition returned to `ITfKeyEventSink::OnTestKeyDown` / `OnKeyDown`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyDisposition {
    /// Do not intercept or alter key delivery; pass directly to application or game.
    PassThrough,
    /// Apply the TSF composition edit session (`Consume` vs `PassThrough` per variant).
    Apply(CompositionAction),
}

impl KeyDisposition {
    /// True if `OnTestKeyDown` / `OnKeyDown` should claim `fEaten = TRUE`.
    pub fn should_eat_key(&self) -> bool {
        matches!(
            self,
            Self::Apply(
                CompositionAction::Update(_)
                    | CompositionAction::ClearAndConsume
                    | CompositionAction::CommitAndConsume(_)
            )
        )
    }
}

/// Per-`ITfContext` isolated state so multiple editors / windows never share mark history.
#[derive(Debug, Clone)]
pub struct ContextSession {
    pub engine: SenKeyEngine,
    pub active_composition: String,
    config_changed: bool,
}

impl ContextSession {
    fn new(config: &SenKeyConfig, method: InputMethodConfig) -> Self {
        let mut engine = SenKeyEngine::new();
        apply_config_to_engine(&mut engine, config, method);
        Self {
            engine,
            active_composition: String::new(),
            config_changed: false,
        }
    }
}

/// Pure, cross-platform controller orchestrating TSF sessions.
#[derive(Debug, Clone)]
pub struct TsfSessionController {
    config: SenKeyConfig,
    gaming: SmartGamingEngine,
    current_process: String,
    viet_enabled: bool,
    contexts: HashMap<usize, ContextSession>,
}

impl Default for TsfSessionController {
    fn default() -> Self {
        Self::new(SenKeyConfig::default())
    }
}

impl TsfSessionController {
    pub fn new(config: SenKeyConfig) -> Self {
        let viet_enabled = config.input.viet_enabled_by_default;
        let gaming =
            SmartGamingEngine::with_profiles(config.gaming.enabled, config.gaming.profiles.clone());

        Self {
            config,
            gaming,
            current_process: String::new(),
            viet_enabled,
            contexts: HashMap::new(),
        }
    }

    pub fn viet_enabled(&self) -> bool {
        self.viet_enabled
    }

    pub fn set_viet_enabled(&mut self, enabled: bool) {
        self.viet_enabled = enabled;
        for ctx in self.contexts.values_mut() {
            ctx.engine.viet_key = enabled;
            if !enabled {
                ctx.engine.reset();
                ctx.active_composition.clear();
            }
        }
    }

    pub fn toggle_viet_enabled(&mut self) -> bool {
        let next = !self.viet_enabled;
        self.set_viet_enabled(next);
        next
    }

    pub fn current_process(&self) -> &str {
        &self.current_process
    }

    pub fn config(&self) -> &SenKeyConfig {
        &self.config
    }

    pub fn reload_config(&mut self, config: SenKeyConfig) {
        if self.config == config {
            return;
        }
        let old_default = self.config.input.viet_enabled_by_default;
        let old_per_app_mode = self.current_app_preference().map(|pref| pref.viet_mode);
        self.config = config;
        let per_app_mode = self.current_app_preference().map(|pref| pref.viet_mode);
        if old_per_app_mode != per_app_mode || old_default != self.config.input.viet_enabled_by_default {
            self.viet_enabled = per_app_mode.unwrap_or(self.config.input.viet_enabled_by_default);
        }
        self.gaming.enabled = self.config.gaming.enabled;
        self.gaming.profiles = self.config.gaming.profiles.clone();
        self.refresh_context_engines();
    }

    fn refresh_context_engines(&mut self) {
        for ctx in self.contexts.values_mut() {
            ctx.config_changed = true;
        }
    }

    fn current_app_preference(&self) -> Option<&PerAppPreference> {
        if !self.config.system.remember_per_app_state {
            return None;
        }
        self.config.get_per_app_preference(&self.current_process)
    }

    fn effective_input_method(&self) -> InputMethodConfig {
        self.current_app_preference()
            .and_then(|pref| pref.input_method)
            .unwrap_or(self.config.input.method)
    }

    /// Updates active process focus, restores per-app VIE/ENG preference if configured,
    /// and clears stale engine buffers when switching focus.
    pub fn on_focus_changed(&mut self, process_name: &str, context_id: usize) {
        let basename = process_basename(process_name);
        let process_changed = !basename.eq_ignore_ascii_case(&self.current_process);
        self.current_process = basename.clone();

        if process_changed {
            self.gaming.on_focus_changed(&basename);
            self.viet_enabled = self
                .current_app_preference()
                .map_or(self.config.input.viet_enabled_by_default, |pref| pref.viet_mode);
            self.refresh_context_engines();
        }

        if let Some(sess) = self.contexts.get_mut(&context_id) {
            sess.engine.reset();
            sess.active_composition.clear();
        }
    }

    /// Releases held-key state cleanly on `WM_KEYUP` / `OnKeyUp`.
    pub fn on_key_up(&mut self, vk: u16) {
        self.gaming.on_key_up(vk);
    }

    /// Called when TSF or the host app terminates composition externally (e.g. mouse click).
    pub fn on_composition_terminated(&mut self, context_id: usize) {
        if let Some(sess) = self.contexts.get_mut(&context_id) {
            sess.engine.reset();
            sess.active_composition.clear();
        }
    }

    pub fn remove_context(&mut self, context_id: usize) {
        self.contexts.remove(&context_id);
    }

    pub fn active_composition(&self, context_id: usize) -> &str {
        self.contexts
            .get(&context_id)
            .map_or("", |c| c.active_composition.as_str())
    }

    /// Evaluates an incoming keydown event and determines how TSF should handle it.
    pub fn handle_key_down(&mut self, context_id: usize, ev: KeyInputEvent) -> KeyDisposition {
        // Standalone modifier key-downs (Shift, CapsLock) must pass through untouched
        // without terminating an active uppercase Vietnamese syllable.
        if is_shift_or_caps_vk(ev.vk) {
            return KeyDisposition::PassThrough;
        }

        // Ctrl, Alt, or Win combinations always commit active composition (if any)
        // and pass through natively so Undo/Redo, shortcuts, and menu accelerators work.
        if ev.modifiers.ctrl
            || ev.modifiers.alt
            || ev.modifiers.win
            || is_non_shift_modifier_vk(ev.vk)
        {
            return self.commit_and_passthrough_if_active(context_id);
        }

        // Smart Gaming Mode runs BEFORE any composition logic.
        // Even with VIE=true, WASD / unknown contexts / held repeats pass raw.
        let decision = self.gaming.evaluate_key_down(
            &self.current_process,
            ev.vk,
            ev.is_repeat,
            ev.modifiers,
            ev.context,
            self.viet_enabled,
        );
        if decision == GamingDecision::PassthroughRaw || ev.context == TextInputContext::Gameplay {
            return self.commit_and_passthrough_if_active(context_id);
        }

        if !self.viet_enabled {
            return self.commit_and_passthrough_if_active(context_id);
        }

        // Handle Backspace strictly inside an active composition span.
        if ev.vk == VK_BACK {
            let sess = self.get_or_create_context_mut(context_id);
            if sess.active_composition.is_empty() {
                return KeyDisposition::PassThrough;
            }
            sess.engine.set_caps_state(ev.modifiers.shift, ev.caps_lock);
            let out = sess.engine.process_backspace();
            if out.composition.is_empty() {
                sess.active_composition.clear();
                return KeyDisposition::Apply(CompositionAction::ClearAndConsume);
            }
            sess.active_composition = out.composition.clone();
            return KeyDisposition::Apply(CompositionAction::Update(out.composition));
        }

        // Commit on Enter / Tab / Escape / navigation keys and let the host handle them.
        if is_navigation_or_control_vk(ev.vk) {
            return self.commit_and_passthrough_if_active(context_id);
        }

        let Some(ch) = ev.unicode_char else {
            return KeyDisposition::PassThrough;
        };
        if (ch as u32) < 0x20 || ch == '\u{7F}' {
            return self.commit_and_passthrough_if_active(context_id);
        }

        let sess = self.get_or_create_context_mut(context_id);
        sess.engine.viet_key = true;
        sess.engine.set_caps_state(ev.modifiers.shift, ev.caps_lock);

        let prev_comp = sess.active_composition.clone();
        let out = sess.engine.process_key(ch as u32);

        if !out.committed {
            sess.active_composition = out.composition.clone();
            return KeyDisposition::Apply(CompositionAction::Update(out.composition));
        }

        // Composition reached a word break, macro expansion, or English auto-restore.
        sess.active_composition.clear();
        if prev_comp.is_empty() && !out.changed {
            return KeyDisposition::PassThrough;
        }

        if out.changed {
            let finalized = apply_utf16_delta(&prev_comp, out.backspaces, &out.text);
            return KeyDisposition::Apply(CompositionAction::CommitAndConsume(finalized));
        }

        KeyDisposition::Apply(CompositionAction::CommitAndPassThrough(prev_comp))
    }

    fn commit_and_passthrough_if_active(&mut self, context_id: usize) -> KeyDisposition {
        if let Some(sess) = self.contexts.get_mut(&context_id) {
            sess.engine.reset();
            if !sess.active_composition.is_empty() {
                let comp = std::mem::take(&mut sess.active_composition);
                return KeyDisposition::Apply(CompositionAction::CommitAndPassThrough(comp));
            }
        }
        KeyDisposition::PassThrough
    }

    fn get_or_create_context_mut(&mut self, context_id: usize) -> &mut ContextSession {
        let method = self.effective_input_method();
        let context = self.contexts
            .entry(context_id)
            .or_insert_with(|| ContextSession::new(&self.config, method));
        if context.config_changed && context.active_composition.is_empty() {
            apply_config_to_engine(&mut context.engine, &self.config, method);
            context.config_changed = false;
        }
        context
    }
}

fn apply_config_to_engine(engine: &mut SenKeyEngine, cfg: &SenKeyConfig, method: InputMethodConfig) {
    engine.viet_key = cfg.input.viet_enabled_by_default;
    engine.set_input_method(map_input_method(method));
    engine.options.modern_style = matches!(cfg.input.tone_style, ToneStyleConfig::Modern);
    engine.options.output_encoding = match cfg.input.encoding {
        OutputEncodingConfig::UnicodeNfc => OutputEncoding::UnicodeNfc,
        OutputEncodingConfig::UnicodeNfd => OutputEncoding::UnicodeNfd,
    };
    engine.options.spell_check_enabled = cfg.input.spell_check;
    engine.options.strict_spell_check = cfg.input.strict_spell_check;
    engine.options.auto_restore_english = cfg.input.auto_restore_english;
    engine.options.auto_capitalize_sentence = cfg.input.auto_capitalize_sentence;
    engine.options.free_marking = cfg.input.free_marking;
    engine.options.macro_enabled = cfg.input.macro_enabled;
    engine.options.always_macro = cfg.input.always_macro;
    engine.macros.smart_case = cfg.input.smart_macro_case;
    engine.macros.clear();
    for m in &cfg.macros {
        engine.macros.insert(&m.trigger, &m.expansion);
    }
    if method == InputMethodConfig::Custom {
        if let Ok(map) = senkey_engine::CustomKeyMap::parse(&cfg.input.custom_keymap_text) {
            engine.set_custom_keymap(&map);
        }
    }
}

fn map_input_method(im: InputMethodConfig) -> InputMethod {
    match im {
        InputMethodConfig::Telex => InputMethod::Telex,
        InputMethodConfig::Vni => InputMethod::Vni,
        InputMethodConfig::SimpleTelex => InputMethod::SimpleTelex,
        InputMethodConfig::Viqr => InputMethod::Viqr,
        InputMethodConfig::MsVi => InputMethod::MsVi,
        InputMethodConfig::Custom => InputMethod::Custom,
    }
}

fn apply_utf16_delta(prev_comp: &str, backspaces: usize, replacement: &str) -> String {
    let mut units: Vec<u16> = prev_comp.encode_utf16().collect();
    let keep = units.len().saturating_sub(backspaces);
    units.truncate(keep);
    units.extend(replacement.encode_utf16());
    String::from_utf16_lossy(&units)
}

fn process_basename(path: &str) -> String {
    path.rsplit(['\\', '/']).next().unwrap_or(path).to_string()
}

fn is_shift_or_caps_vk(vk: u16) -> bool {
    matches!(vk, VK_SHIFT | VK_LSHIFT | VK_RSHIFT | VK_CAPITAL)
}

fn is_non_shift_modifier_vk(vk: u16) -> bool {
    matches!(
        vk,
        VK_CONTROL | VK_LCONTROL | VK_RCONTROL | VK_MENU | VK_LMENU | VK_RMENU | VK_LWIN | VK_RWIN
    )
}

fn is_navigation_or_control_vk(vk: u16) -> bool {
    matches!(
        vk,
        VK_TAB
            | VK_RETURN
            | VK_ESCAPE
            | 0x21..=0x28 // PageUp, PageDown, End, Home, Left, Up, Right, Down
            | 0x2D..=0x2E // Insert, Delete
            | 0x70..=0x87 // F1..F24
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use senkey_settings::config::{MacroRule, PerAppPreference};

    #[derive(Default)]
    struct MockTsfDoc {
        committed: Vec<u16>,
        composing: Option<Vec<u16>>,
    }

    impl MockTsfDoc {
        fn send_event(
            &mut self,
            ctrl: &mut TsfSessionController,
            ctx_id: usize,
            ev: KeyInputEvent,
        ) {
            let disp = ctrl.handle_key_down(ctx_id, ev.clone());
            match disp {
                KeyDisposition::PassThrough => {
                    if ev.vk == VK_BACK {
                        self.committed.pop();
                    } else if let Some(ch) = ev.unicode_char {
                        let mut b = [0u16; 2];
                        self.committed.extend_from_slice(ch.encode_utf16(&mut b));
                    }
                }
                KeyDisposition::Apply(CompositionAction::Update(s)) => {
                    self.composing = Some(s.encode_utf16().collect());
                }
                KeyDisposition::Apply(CompositionAction::ClearAndConsume) => {
                    self.composing = None;
                }
                KeyDisposition::Apply(CompositionAction::CommitAndConsume(s)) => {
                    self.composing = None;
                    self.committed.extend(s.encode_utf16());
                }
                KeyDisposition::Apply(CompositionAction::CommitAndPassThrough(s)) => {
                    self.composing = None;
                    self.committed.extend(s.encode_utf16());
                    if ev.vk == VK_BACK {
                        self.committed.pop();
                    } else if !ev.modifiers.ctrl && !ev.modifiers.alt && !ev.modifiers.win {
                        if let Some(ch) = ev.unicode_char {
                            if (ch as u32) >= 0x20 {
                                let mut b = [0u16; 2];
                                self.committed.extend_from_slice(ch.encode_utf16(&mut b));
                            }
                        }
                    }
                }
            }
        }

        fn text(&self) -> String {
            let mut full = self.committed.clone();
            if let Some(comp) = &self.composing {
                full.extend(comp);
            }
            String::from_utf16_lossy(&full)
        }
    }

    fn key_char(ch: char) -> KeyInputEvent {
        let vk = ch.to_ascii_uppercase() as u16;
        KeyInputEvent {
            vk,
            unicode_char: Some(ch),
            is_repeat: false,
            modifiers: ModifierState {
                shift: ch.is_ascii_uppercase(),
                ..Default::default()
            },
            caps_lock: false,
            context: TextInputContext::EditableIme,
        }
    }

    #[test]
    fn tsf_composition_types_vietnamese_with_zero_synthetic_backspaces() {
        let mut ctrl = TsfSessionController::default();
        let mut doc = MockTsfDoc::default();
        ctrl.on_focus_changed(r"C:\Windows\notepad.exe", 1);

        // Include Shift keydown before capital T to ensure modifier doesn't reset syllable
        doc.send_event(
            &mut ctrl,
            1,
            KeyInputEvent {
                vk: VK_SHIFT,
                unicode_char: None,
                is_repeat: false,
                modifiers: ModifierState {
                    shift: true,
                    ..Default::default()
                },
                caps_lock: false,
                context: TextInputContext::EditableIme,
            },
        );
        for ch in "Tieesng Vieejt ".chars() {
            doc.send_event(&mut ctrl, 1, key_char(ch));
        }
        assert_eq!(doc.text(), "Tiếng Việt ");
        assert!(doc.composing.is_none());
    }

    #[test]
    fn switching_from_vni_to_telex_keeps_the_current_word_and_updates_open_contexts() {
        let mut cfg = SenKeyConfig::default();
        cfg.input.method = InputMethodConfig::Vni;
        let mut ctrl = TsfSessionController::new(cfg.clone());
        ctrl.on_focus_changed("notepad.exe", 1);
        let mut doc = MockTsfDoc::default();
        for ch in "a1".chars() {
            doc.send_event(&mut ctrl, 1, key_char(ch));
        }
        assert_eq!(doc.text(), "á");

        cfg.input.method = InputMethodConfig::Telex;
        ctrl.reload_config(cfg);
        for ch in " Tieesng Vieejt 123 ".chars() {
            doc.send_event(&mut ctrl, 1, key_char(ch));
        }
        assert_eq!(doc.text(), "á Tiếng Việt 123 ");
    }

    #[test]
    fn per_app_method_applies_to_each_context_and_respects_the_preference_switch() {
        let mut cfg = SenKeyConfig::default();
        cfg.set_per_app_preference(PerAppPreference {
            process_name: "notepad.exe".into(),
            viet_mode: true,
            charset: "UTF-8".into(),
            input_method: Some(InputMethodConfig::Vni),
        });
        let mut ctrl = TsfSessionController::new(cfg.clone());
        ctrl.on_focus_changed("notepad.exe", 0);
        for context in [1, 2] {
            let mut doc = MockTsfDoc::default();
            for ch in "a1 ".chars() {
                doc.send_event(&mut ctrl, context, key_char(ch));
            }
            assert_eq!(doc.text(), "á ");
        }

        cfg.system.remember_per_app_state = false;
        ctrl.reload_config(cfg);
        let mut doc = MockTsfDoc::default();
        for ch in "as ".chars() {
            doc.send_event(&mut ctrl, 1, key_char(ch));
        }
        assert_eq!(doc.text(), "á ");
    }

    #[test]
    fn tsf_backspace_edits_composition_and_passes_through_when_empty() {
        let mut ctrl = TsfSessionController::default();
        let mut doc = MockTsfDoc::default();
        ctrl.on_focus_changed("WindowsTerminal.exe", 2);

        for ch in "tieesng".chars() {
            doc.send_event(&mut ctrl, 2, key_char(ch));
        }
        assert_eq!(ctrl.active_composition(2), "tiếng");

        // Backspace deletes 'g' cleanly inside composition
        let bs = KeyInputEvent {
            vk: VK_BACK,
            unicode_char: Some('\x08'),
            is_repeat: false,
            modifiers: ModifierState::default(),
            caps_lock: false,
            context: TextInputContext::EditableIme,
        };
        doc.send_event(&mut ctrl, 2, bs.clone());
        assert_eq!(doc.text(), "tiến");

        // Type ' ', then backspace passes through to remove trailing space
        doc.send_event(&mut ctrl, 2, key_char(' '));
        assert_eq!(doc.text(), "tiến ");
        let disp = ctrl.handle_key_down(2, bs);
        assert_eq!(disp, KeyDisposition::PassThrough);
    }

    #[test]
    fn tsf_macros_and_ctrl_shortcuts_and_multi_context_isolation() {
        let mut cfg = SenKeyConfig::default();
        cfg.input.macro_enabled = true;
        cfg.input.smart_macro_case = true;
        cfg.macros.push(MacroRule {
            trigger: "vn".into(),
            expansion: "việt nam".into(),
        });
        cfg.set_per_app_preference(PerAppPreference {
            process_name: "code.exe".into(),
            viet_mode: false,
            charset: "UTF-8".into(),
            input_method: None,
        });

        let mut ctrl = TsfSessionController::new(cfg);
        let mut doc1 = MockTsfDoc::default();
        ctrl.on_focus_changed("notepad.exe", 10);

        for ch in "vn ".chars() {
            doc1.send_event(&mut ctrl, 10, key_char(ch));
        }
        assert_eq!(doc1.text(), "việt nam ");

        // Ctrl+Z commits pending composition and passes shortcut directly to app
        doc1.send_event(&mut ctrl, 10, key_char('t'));
        doc1.send_event(&mut ctrl, 10, key_char('a'));
        doc1.send_event(&mut ctrl, 10, key_char('m'));
        let ctrl_z = KeyInputEvent {
            vk: 'Z' as u16,
            unicode_char: None,
            is_repeat: false,
            modifiers: ModifierState {
                ctrl: true,
                ..Default::default()
            },
            caps_lock: false,
            context: TextInputContext::EditableIme,
        };
        let z_disp = ctrl.handle_key_down(10, ctrl_z);
        assert_eq!(
            z_disp,
            KeyDisposition::Apply(CompositionAction::CommitAndPassThrough("tam".into()))
        );

        // Switching to VS Code honors per-app ENG preference
        ctrl.on_focus_changed("Code.exe", 20);
        assert!(!ctrl.viet_enabled());
    }

    #[test]
    fn tsf_smart_gaming_mode_never_intercepts_wasd_or_held_keys() {
        let mut ctrl = TsfSessionController::default();
        ctrl.on_focus_changed("VALORANT-Win64-Shipping.exe", 99);
        assert!(ctrl.viet_enabled());

        // Unknown context while VIE=ON -> W passes through untouched
        let w_unknown = KeyInputEvent {
            vk: 0x57,
            unicode_char: Some('w'),
            is_repeat: false,
            modifiers: ModifierState::default(),
            caps_lock: false,
            context: TextInputContext::Unknown,
        };
        assert_eq!(
            ctrl.handle_key_down(99, w_unknown),
            KeyDisposition::PassThrough
        );
        ctrl.on_key_up(0x57);

        // Editable chat box first press allowed, repeat hold switches immediately to PassThrough
        let w_chat = KeyInputEvent {
            vk: 0x57,
            unicode_char: Some('w'),
            is_repeat: false,
            modifiers: ModifierState::default(),
            caps_lock: false,
            context: TextInputContext::EditableIme,
        };
        assert_eq!(
            ctrl.handle_key_down(99, w_chat),
            KeyDisposition::Apply(CompositionAction::Update("ư".into()))
        );
        let w_hold = KeyInputEvent {
            vk: 0x57,
            unicode_char: Some('w'),
            is_repeat: true,
            modifiers: ModifierState::default(),
            caps_lock: false,
            context: TextInputContext::EditableIme,
        };
        assert_eq!(
            ctrl.handle_key_down(99, w_hold),
            KeyDisposition::Apply(CompositionAction::CommitAndPassThrough("ư".into()))
        );
    }
}
