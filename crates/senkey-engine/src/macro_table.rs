// SenKey - Modern Vietnamese Input Method
// Derived in part from X-UniKey 1.0.4 (Copyright (C) 2000-2005 Pham Kim Long).
// SPDX-License-Identifier: GPL-3.0-or-later

//! Unbounded dynamic macro table with smart capitalization and UniKey file import/export.
//! Resolves UniKey bugs #830 (1024-item / 128KB cap crash), #736 (case rules), #817 (delimiters).

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacroEntry {
    pub trigger: String,
    pub expansion: String,
}

#[derive(Debug, Clone, Default)]
pub struct MacroTable {
    entries: BTreeMap<String, String>,
    pub smart_case: bool,
}

impl MacroTable {
    pub fn new() -> Self {
        Self {
            entries: BTreeMap::new(),
            smart_case: false,
        }
    }

    pub fn with_smart_case(smart_case: bool) -> Self {
        Self {
            entries: BTreeMap::new(),
            smart_case,
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn insert(&mut self, trigger: impl Into<String>, expansion: impl Into<String>) -> bool {
        let key = trigger.into();
        let val = expansion.into();
        if key.is_empty() {
            return false;
        }
        self.entries.insert(key, val);
        true
    }

    pub fn remove(&mut self, trigger: &str) -> Option<String> {
        self.entries.remove(trigger)
    }

    pub fn items(&self) -> impl Iterator<Item = (&str, &str)> {
        self.entries.iter().map(|(k, v)| (k.as_str(), v.as_str()))
    }

    /// Looks up a macro expansion for `key`.
    /// When `smart_case` is true and no exact match exists:
    /// - All-uppercase typed trigger (`VN`) expands to uppercase text (`VIỆT NAM`)
    /// - Title-case typed trigger (`Vn`) capitalizes the first character (`Việt nam` / `Việt Nam`)
    pub fn lookup(&self, key: &str) -> Option<String> {
        if let Some(exact) = self.entries.get(key) {
            return Some(exact.clone());
        }
        if !self.smart_case || key.is_empty() {
            return None;
        }
        let lower = key.to_lowercase();
        let base = self.entries.get(&lower)?;

        let mut chars = key.chars();
        let first = chars.next()?;
        let rest: Vec<char> = chars.collect();

        if first.is_uppercase() && !rest.is_empty() && rest.iter().all(|c| c.is_uppercase()) {
            Some(base.to_uppercase())
        } else if first.is_uppercase() && rest.iter().all(|c| !c.is_uppercase()) {
            Some(capitalize_first(base))
        } else {
            None
        }
    }

    /// Parses a UniKey macro file (UTF-8 with optional BOM + `;DO NOT DELETE THIS LINE*** version=1 ***`
    /// or plain `key:text` lines). Has NO artificial 1024-item or 128 KB limit (#830).
    pub fn load_unikey_text(&mut self, content: &str) -> usize {
        self.entries.clear();
        let stripped = content.strip_prefix('\u{FEFF}').unwrap_or(content);
        let mut lines = stripped.lines().peekable();
        if let Some(first) = lines.peek() {
            if first.contains("***") && first.contains("version=") {
                lines.next();
            }
        }
        let mut loaded = 0usize;
        for line in lines {
            let line = line.trim_end_matches('\r');
            if line.is_empty() {
                continue;
            }
            if let Some((k, v)) = line.split_once(':') {
                if !k.is_empty() {
                    self.entries.insert(k.to_string(), v.to_string());
                    loaded += 1;
                }
            }
        }
        loaded
    }

    /// Formats the macro table in UniKey-compatible UTF-8 format.
    pub fn save_unikey_text(&self) -> String {
        let mut out = String::from("\u{FEFF};DO NOT DELETE THIS LINE*** version=1 ***\n");
        let len = self.entries.len();
        for (i, (k, v)) in self.entries.iter().enumerate() {
            out.push_str(k);
            out.push(':');
            out.push_str(v);
            if i + 1 < len {
                out.push('\n');
            }
        }
        out
    }
}

fn capitalize_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => {
            let mut out: String = first.to_uppercase().collect();
            out.push_str(chars.as_str());
            out
        }
        None => String::new(),
    }
}
