// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

#![forbid(unsafe_code)]

//! Smart Gaming Mode: keeps logical Vietnamese (`VIE`) state intact while guaranteeing
//! zero interference with WASD, held keys, skill spams, modifier combos, and anti-cheat drivers.
//! SenKey never injects into game processes and never emits synthetic Backspaces.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// Input policy applied when a game process is active in the foreground.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GamingPolicy {
    /// Automatically enables Vietnamese ONLY when OS/TSF confirms an editable text context;
    /// falls back to raw passthrough when in gameplay or when context is unknown.
    SmartAuto,
    /// Always passes all keystrokes through untouched (even in menus), while keeping logical VIE state.
    StrictPassthrough,
    /// Raw passthrough during gameplay; pressing a chat trigger key (e.g. Enter) opens Vietnamese typing
    /// until Return/Escape closes chat.
    ChatHotkeyTriggered,
    /// Behave like a normal desktop application (use only for strategy/text-heavy games without WASD conflicts).
    NormalVietnamese,
}

/// Text-input context reported by Windows TSF / UI Automation (without injecting into target process).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextInputContext {
    /// OS/TSF indicates focus is inside an editable text field or chat box with active TSF context.
    EditableIme,
    /// Direct raw/canvas gameplay with no active TSF editable document.
    Gameplay,
    /// Context cannot be determined reliably -> SenKey fail-safes to preserving control keys.
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GamingDecision {
    /// Do not modify or swallow keystroke; pass raw hardware virtual key straight to the game.
    PassthroughRaw,
    /// Safe to route keystroke through the Vietnamese TSF engine.
    AllowVietnamese,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ModifierState {
    pub ctrl: bool,
    pub alt: bool,
    pub win: bool,
    pub shift: bool,
}

impl ModifierState {
    pub const fn any_command_modifier(self) -> bool {
        self.ctrl || self.alt || self.win
    }

    pub const fn from_mask(mask: u8) -> Self {
        Self {
            ctrl: (mask & 0x01) != 0,
            alt: (mask & 0x02) != 0,
            win: (mask & 0x04) != 0,
            shift: (mask & 0x08) != 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameProfile {
    pub process_name: String,
    pub display_name: String,
    pub policy: GamingPolicy,
    pub keep_vie_state: bool,
    pub protect_wasd: bool,
    pub chat_open_vks: Vec<u16>,
    pub chat_close_vks: Vec<u16>,
    pub notes: String,
}

impl GameProfile {
    pub fn matches_process(&self, process_name: &str) -> bool {
        let norm_target = normalize_process_name(process_name);
        let norm_self = normalize_process_name(&self.process_name);
        !norm_target.is_empty() && norm_target == norm_self
    }
}

fn normalize_process_name(name: &str) -> String {
    let base = name.rsplit(['\\', '/']).next().unwrap_or(name);
    base.trim().to_ascii_lowercase()
}

/// Built-in default profiles for popular games audited in SenKey v0.1.
/// Note: Live hardware compatibility must be verified per Windows 11 game test matrix.
pub fn default_game_profiles() -> Vec<GameProfile> {
    vec![
        GameProfile {
            process_name: "VALORANT-Win64-Shipping.exe".into(),
            display_name: "Valorant".into(),
            policy: GamingPolicy::SmartAuto,
            keep_vie_state: true,
            protect_wasd: true,
            chat_open_vks: vec![0x0D],       // Enter
            chat_close_vks: vec![0x0D, 0x1B], // Enter, Esc
            notes: "Protects Vanguard raw input and WASD/abilities; Vietnamese allowed only inside IME chat box.".into(),
        },
        GameProfile {
            process_name: "League of Legends.exe".into(),
            display_name: "League of Legends (In-Game)".into(),
            policy: GamingPolicy::ChatHotkeyTriggered,
            keep_vie_state: true,
            protect_wasd: true,
            chat_open_vks: vec![0x0D],       // Enter
            chat_close_vks: vec![0x0D, 0x1B],
            notes: "Prevents W->ư, EE, ER, EF, DD misfires (#721, #338, #204); Enter toggles chat typing.".into(),
        },
        GameProfile {
            process_name: "LeagueClientUx.exe".into(),
            display_name: "League of Legends Client".into(),
            policy: GamingPolicy::SmartAuto,
            keep_vie_state: true,
            protect_wasd: false,
            chat_open_vks: vec![],
            chat_close_vks: vec![],
            notes: "Chromium-embedded client chat uses TSF editable context.".into(),
        },
        GameProfile {
            process_name: "RobloxPlayerBeta.exe".into(),
            display_name: "Roblox".into(),
            policy: GamingPolicy::SmartAuto,
            keep_vie_state: true,
            protect_wasd: true,
            chat_open_vks: vec![0xBF, 0x0D], // '/' and Enter
            chat_close_vks: vec![0x0D, 0x1B],
            notes: "Protects WASD movement while supporting Roblox chat box when TSF context is active.".into(),
        },
        GameProfile {
            process_name: "Minecraft.Windows.exe".into(),
            display_name: "Minecraft Bedrock".into(),
            policy: GamingPolicy::SmartAuto,
            keep_vie_state: true,
            protect_wasd: true,
            chat_open_vks: vec![0x54, 0xBF, 0x0D], // T, '/', Enter
            chat_close_vks: vec![0x0D, 0x1B],
            notes: "Uses native WinUI/TSF chat box when opened (#452).".into(),
        },
        GameProfile {
            process_name: "javaw.exe".into(),
            display_name: "Minecraft Java Edition".into(),
            policy: GamingPolicy::ChatHotkeyTriggered,
            keep_vie_state: true,
            protect_wasd: true,
            chat_open_vks: vec![0x54, 0xBF], // T, '/'
            chat_close_vks: vec![0x0D, 0x1B],
            notes: "LWJGL/OpenGL canvas; chat opens on T or '/' and closes on Enter/Esc.".into(),
        },
        GameProfile {
            process_name: "cs2.exe".into(),
            display_name: "Counter-Strike 2".into(),
            policy: GamingPolicy::SmartAuto,
            keep_vie_state: true,
            protect_wasd: true,
            chat_open_vks: vec![0x59, 0x55], // Y (all), U (team)
            chat_close_vks: vec![0x0D, 0x1B],
            notes: "Preserves movement/strafing; Source 2 Panorama chat provides editable context.".into(),
        },
        GameProfile {
            process_name: "GTA5.exe".into(),
            display_name: "Grand Theft Auto V".into(),
            policy: GamingPolicy::ChatHotkeyTriggered,
            keep_vie_state: true,
            protect_wasd: true,
            chat_open_vks: vec![0x54, 0x59], // T, Y
            chat_close_vks: vec![0x0D, 0x1B],
            notes: "Protects driving/walking controls; chat opens on T/Y and closes on Enter/Esc.".into(),
        },
        GameProfile {
            process_name: "GTA5_Enhanced.exe".into(),
            display_name: "Grand Theft Auto V Enhanced".into(),
            policy: GamingPolicy::ChatHotkeyTriggered,
            keep_vie_state: true,
            protect_wasd: true,
            chat_open_vks: vec![0x54, 0x59],
            chat_close_vks: vec![0x0D, 0x1B],
            notes: "Enhanced edition profile matching GTA5 controls.".into(),
        },
    ]
}

/// Tracks physical key holds so held movement/skill keys never lose hold state or trigger IME transforms.
#[derive(Debug, Clone, Default)]
pub struct KeyHoldGuard {
    held_vks: BTreeSet<u16>,
}

impl KeyHoldGuard {
    pub fn new() -> Self {
        Self {
            held_vks: BTreeSet::new(),
        }
    }

    pub fn on_key_down(&mut self, vk: u16, is_repeat: bool) -> bool {
        let already_held = self.held_vks.contains(&vk);
        self.held_vks.insert(vk);
        is_repeat || already_held
    }

    pub fn on_key_up(&mut self, vk: u16) {
        self.held_vks.remove(&vk);
    }

    pub fn is_held(&self, vk: u16) -> bool {
        self.held_vks.contains(&vk)
    }

    pub fn held_count(&self) -> usize {
        self.held_vks.len()
    }

    pub fn has_any_wasd_held(&self) -> bool {
        self.held_vks
            .iter()
            .any(|&vk| matches!(vk, 0x57 | 0x41 | 0x53 | 0x44)) // W, A, S, D
    }

    pub fn clear(&mut self) {
        self.held_vks.clear();
    }
}

/// Virtual key checks for movement & non-printable control keys.
const fn is_wasd_vk(vk: u16) -> bool {
    matches!(vk, 0x57 | 0x41 | 0x53 | 0x44)
}

const fn is_function_or_control_vk(vk: u16) -> bool {
    matches!(
        vk,
        0x09 | 0x10..=0x14 | 0x1B | 0x21..=0x2E | 0x5B..=0x5D | 0x70..=0x87
    )
}

#[derive(Debug, Clone)]
pub struct SmartGamingEngine {
    pub enabled: bool,
    pub profiles: Vec<GameProfile>,
    pub hold_guard: KeyHoldGuard,
    active_process: String,
    in_chat_session: bool,
}

impl Default for SmartGamingEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl SmartGamingEngine {
    pub fn new() -> Self {
        Self {
            enabled: true,
            profiles: default_game_profiles(),
            hold_guard: KeyHoldGuard::new(),
            active_process: String::new(),
            in_chat_session: false,
        }
    }

    pub fn with_profiles(enabled: bool, profiles: Vec<GameProfile>) -> Self {
        Self {
            enabled,
            profiles,
            hold_guard: KeyHoldGuard::new(),
            active_process: String::new(),
            in_chat_session: false,
        }
    }

    pub fn active_profile(&self, process_name: &str) -> Option<&GameProfile> {
        self.profiles
            .iter()
            .find(|p| p.matches_process(process_name))
    }

    pub fn on_focus_changed(&mut self, process_name: &str) {
        if normalize_process_name(&self.active_process) != normalize_process_name(process_name) {
            self.active_process = process_name.to_string();
            self.hold_guard.clear();
            self.in_chat_session = false;
        }
    }

    pub fn is_in_chat_session(&self) -> bool {
        self.in_chat_session
    }

    pub fn on_key_up(&mut self, vk: u16) {
        self.hold_guard.on_key_up(vk);
    }

    /// Evaluates whether a key-down event should pass raw to the game or be processed as Vietnamese.
    /// Guarantees:
    /// - Never alters WASD or held keys in gameplay/unknown contexts.
    /// - Never intercepts Ctrl/Alt/Win modifier combinations.
    /// - Keeps logical `VIE` state untouched so chat typing remains ready.
    pub fn evaluate_key_down(
        &mut self,
        process_name: &str,
        vk: u16,
        is_repeat: bool,
        modifiers: ModifierState,
        context: TextInputContext,
        vie_mode_enabled: bool,
    ) -> GamingDecision {
        self.on_focus_changed(process_name);
        let was_held = self.hold_guard.on_key_down(vk, is_repeat);

        if !vie_mode_enabled || modifiers.any_command_modifier() || is_function_or_control_vk(vk) {
            if let Some(profile) = self.active_profile(process_name).cloned() {
                if self.in_chat_session && profile.chat_close_vks.contains(&vk) {
                    self.in_chat_session = false;
                }
            }
            return GamingDecision::PassthroughRaw;
        }

        if !self.enabled {
            return GamingDecision::AllowVietnamese;
        }

        let Some(profile) = self.active_profile(process_name).cloned() else {
            // Non-game application: still protect held WASD/repeat only if explicitly not editable
            return match context {
                TextInputContext::Gameplay => GamingDecision::PassthroughRaw,
                TextInputContext::EditableIme | TextInputContext::Unknown => {
                    if is_repeat {
                        GamingDecision::PassthroughRaw
                    } else {
                        GamingDecision::AllowVietnamese
                    }
                }
            };
        };

        // Held/repeating keys (e.g. holding W to walk or spamming E) must NEVER be rewritten
        if was_held || is_repeat {
            return GamingDecision::PassthroughRaw;
        }

        // If user is currently holding WASD movement keys, protect gameplay even if stray key arrives
        if profile.protect_wasd
            && context != TextInputContext::EditableIme
            && !self.in_chat_session
            && (is_wasd_vk(vk) || self.hold_guard.has_any_wasd_held())
        {
            return GamingDecision::PassthroughRaw;
        }

        match profile.policy {
            GamingPolicy::StrictPassthrough => GamingDecision::PassthroughRaw,
            GamingPolicy::NormalVietnamese => GamingDecision::AllowVietnamese,
            GamingPolicy::SmartAuto => match context {
                TextInputContext::EditableIme => GamingDecision::AllowVietnamese,
                // Fail-safe: when context is Gameplay or Unknown, preserve control keys!
                TextInputContext::Gameplay | TextInputContext::Unknown => {
                    GamingDecision::PassthroughRaw
                }
            },
            GamingPolicy::ChatHotkeyTriggered => {
                if context == TextInputContext::EditableIme {
                    return GamingDecision::AllowVietnamese;
                }
                if !self.in_chat_session {
                    if profile.chat_open_vks.contains(&vk) {
                        self.in_chat_session = true;
                    }
                    return GamingDecision::PassthroughRaw;
                }
                if profile.chat_close_vks.contains(&vk) {
                    self.in_chat_session = false;
                    return GamingDecision::PassthroughRaw;
                }
                GamingDecision::AllowVietnamese
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn default_profiles_include_all_six_priority_games() {
        let g = SmartGamingEngine::new();
        for proc_name in [
            "VALORANT-Win64-Shipping.exe",
            "League of Legends.exe",
            "RobloxPlayerBeta.exe",
            "Minecraft.Windows.exe",
            "javaw.exe",
            "cs2.exe",
            "GTA5.exe",
        ] {
            assert!(
                g.active_profile(proc_name).is_some(),
                "missing built-in profile for {proc_name}"
            );
        }
    }

    #[test]
    fn unknown_context_preserves_control_keys_while_vie_is_on() {
        let mut g = SmartGamingEngine::new();
        // Valorant with VIE=true, context=Unknown -> MUST passthrough W, A, S, D, E, R, F
        for vk in [0x57u16, 0x41, 0x53, 0x44, 0x45, 0x52, 0x46] {
            assert_eq!(
                g.evaluate_key_down(
                    "VALORANT-Win64-Shipping.exe",
                    vk,
                    false,
                    ModifierState::default(),
                    TextInputContext::Unknown,
                    true,
                ),
                GamingDecision::PassthroughRaw
            );
            g.on_key_up(vk);
        }
    }

    #[test]
    fn lol_skill_w_ee_er_ef_dd_passthrough_and_enter_chat_enables_vietnamese() {
        let mut g = SmartGamingEngine::new();
        let lol = "League of Legends.exe";
        let none = ModifierState::default();

        // Gameplay: W, E, E, R, D, D -> all PassthroughRaw
        for vk in [0x57u16, 0x45, 0x45, 0x52, 0x44, 0x44] {
            assert_eq!(
                g.evaluate_key_down(lol, vk, false, none, TextInputContext::Gameplay, true),
                GamingDecision::PassthroughRaw
            );
            g.on_key_up(vk);
        }

        // Press Enter -> opens chat session, passes Enter raw
        assert_eq!(
            g.evaluate_key_down(lol, 0x0D, false, none, TextInputContext::Gameplay, true),
            GamingDecision::PassthroughRaw
        );
        g.on_key_up(0x0D);
        assert!(g.is_in_chat_session());

        // Inside chat: typing 'c', 'h', 'a', 'o', 'f' -> AllowVietnamese!
        for vk in [0x43u16, 0x48, 0x41, 0x4F, 0x46] {
            assert_eq!(
                g.evaluate_key_down(lol, vk, false, none, TextInputContext::Gameplay, true),
                GamingDecision::AllowVietnamese
            );
            g.on_key_up(vk);
        }

        // Press Enter -> closes chat session
        assert_eq!(
            g.evaluate_key_down(lol, 0x0D, false, none, TextInputContext::Gameplay, true),
            GamingDecision::PassthroughRaw
        );
        g.on_key_up(0x0D);
        assert!(!g.is_in_chat_session());
    }

    #[test]
    fn key_hold_repeat_never_dropped_even_in_editable_context() {
        let mut g = SmartGamingEngine::new();
        let none = ModifierState::default();
        assert_eq!(
            g.evaluate_key_down(
                "VALORANT-Win64-Shipping.exe",
                0x57,
                false,
                none,
                TextInputContext::EditableIme,
                true
            ),
            GamingDecision::AllowVietnamese
        );
        // Holding key down (is_repeat = true) -> PassthroughRaw
        assert_eq!(
            g.evaluate_key_down(
                "VALORANT-Win64-Shipping.exe",
                0x57,
                true,
                none,
                TextInputContext::EditableIme,
                true
            ),
            GamingDecision::PassthroughRaw
        );
        g.on_key_up(0x57);
    }

    #[test]
    fn modifier_combos_never_intercepted() {
        let mut g = SmartGamingEngine::new();
        let ctrl = ModifierState {
            ctrl: true,
            ..Default::default()
        };
        assert_eq!(
            g.evaluate_key_down(
                "notepad.exe",
                0x43,
                false,
                ctrl,
                TextInputContext::EditableIme,
                true
            ),
            GamingDecision::PassthroughRaw
        );
    }
}
