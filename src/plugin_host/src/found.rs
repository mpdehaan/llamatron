// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The VST3 plugins installed: every `.vst3` folder of the VST3 folders, by its name, found without loading any, so
//! that a list of hundreds opens at once.
//!
//! A bundle's `Contents/Resources/moduleinfo.json`, where it has one, says what its classes are; it is written in the
//! JSON with comments and trailing commas that Steinberg's format allows, which are taken out before it is read, an
//! idea from rust-vst3-host's `internal/module_info.rs` (MIT, Helge Sverre). A class is a synth where its category is
//! VST3's audio module class and one of its sub-categories is "Instrument", as Ardour's `VST3PluginInfo::is_instrument`
//! (`libs/ardour/vst3_plugin.cc`, GPL-2.0-or-later) reads it.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde_json::Value;

use crate::commands::PluginRole;
use crate::constants::{
    AUDIO_MODULE_CLASS, BUNDLE_EXTENSION, CATEGORY, CLASSES, INSTRUMENT, LINE_END, MODULE_INFO,
    SUB_CATEGORIES,
};

/// What a bundle's moduleinfo.json says it is, or unknown where it has none until it is loaded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PluginKind {
    Synth,
    Effect,
    Unknown,
}

/// One plugin installed: its name (its folder's, without `.vst3`), its folder and its kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoundPlugin {
    name: String,
    bundle: PathBuf,
    kind: PluginKind,
}

impl FoundPlugin {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn bundle(&self) -> &Path {
        &self.bundle
    }

    pub fn kind(&self) -> PluginKind {
        self.kind
    }

    /// Whether it may be offered as a synth: everything not known to be an effect.
    pub fn can_be_a_synth(&self) -> bool {
        self.kind != PluginKind::Effect
    }

    /// Whether it may be offered as an effect: everything not known to be a synth.
    pub fn can_be_an_effect(&self) -> bool {
        self.kind != PluginKind::Synth
    }
}

/// Whether a class of a category and sub-categories plays in a role: a synth (3984), or an audio module that is not one.
pub fn is_class_of<'a>(
    role: PluginRole,
    category: &str,
    sub_categories: impl Iterator<Item = &'a str>,
) -> bool {
    let is_synth = is_synth_class(category, sub_categories);
    match role {
        PluginRole::Synth => is_synth,
        PluginRole::Effect => category == AUDIO_MODULE_CLASS && !is_synth,
    }
}

/// Whether a class of a category and sub-categories is a synth (3984).
pub fn is_synth_class<'a>(
    category: &str,
    mut sub_categories: impl Iterator<Item = &'a str>,
) -> bool {
    category == AUDIO_MODULE_CLASS && sub_categories.any(|part| part == INSTRUMENT)
}

/// The plugins of some folders, cached and read again when a folder's modification time changes.
pub struct PluginFinder {
    folders: Vec<PathBuf>,
    read_at: Vec<Option<SystemTime>>,
    plugins: Vec<FoundPlugin>,
    is_read: bool,
}

impl PluginFinder {
    /// The finder of the plugins in some folders.
    pub fn new(folders: Vec<PathBuf>) -> PluginFinder {
        PluginFinder { folders, read_at: Vec::new(), plugins: Vec::new(), is_read: false }
    }

    /// The finder of the computer's own VST3 folders: on macOS everyone's and the person's own; none elsewhere yet.
    pub fn from_computer() -> PluginFinder {
        PluginFinder::new(computer_folders())
    }

    /// Every plugin of the folders, in order by name, ignoring case.
    pub fn plugins(&mut self) -> &[FoundPlugin] {
        let modified: Vec<Option<SystemTime>> =
            self.folders.iter().map(|folder| modified(folder)).collect();
        if !self.is_read || modified != self.read_at {
            self.plugins = self.folders.iter().flat_map(|folder| plugins_in(folder)).collect();
            self.plugins.sort_by_key(|plugin| plugin.name.to_lowercase());
            self.read_at = modified;
            self.is_read = true;
        }
        &self.plugins
    }
}

#[cfg(target_os = "macos")]
fn computer_folders() -> Vec<PathBuf> {
    use crate::constants::{HOME, OWN_PLUGIN_FOLDER, SHARED_PLUGIN_FOLDER};

    let mut folders = vec![PathBuf::from(SHARED_PLUGIN_FOLDER)];
    if let Some(home) = std::env::var_os(HOME) {
        folders.push(PathBuf::from(home).join(OWN_PLUGIN_FOLDER));
    }
    folders
}

#[cfg(not(target_os = "macos"))]
fn computer_folders() -> Vec<PathBuf> {
    Vec::new()
}

/// When a folder last changed, where it can be read.
fn modified(folder: &Path) -> Option<SystemTime> {
    fs::metadata(folder).and_then(|facts| facts.modified()).ok()
}

/// The plugins in one folder, none where it cannot be read.
fn plugins_in(folder: &Path) -> Vec<FoundPlugin> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|extension| extension == BUNDLE_EXTENSION))
        .filter_map(|bundle| {
            let name = bundle.file_stem()?.to_string_lossy().into_owned();
            let kind = kind_of(&bundle);
            Some(FoundPlugin { name, bundle, kind })
        })
        .collect()
}

/// What a bundle's moduleinfo.json says it is.
fn kind_of(bundle: &Path) -> PluginKind {
    let path = MODULE_INFO.iter().fold(bundle.to_path_buf(), |path, part| path.join(part));
    fs::read_to_string(path).map_or(PluginKind::Unknown, |text| kind_from_module_info(&text))
}

/// What a moduleinfo.json's classes say: a synth where any class is one, an effect where it has audio classes and
/// none is a synth, else unknown.
fn kind_from_module_info(text: &str) -> PluginKind {
    let Ok(info) = serde_json::from_str::<Value>(&plain_json(text)) else {
        return PluginKind::Unknown;
    };
    let Some(classes) = info.get(CLASSES).and_then(Value::as_array) else {
        return PluginKind::Unknown;
    };
    let audio_classes: Vec<&Value> = classes
        .iter()
        .filter(|class| class.get(CATEGORY).and_then(Value::as_str) == Some(AUDIO_MODULE_CLASS))
        .collect();
    if audio_classes.iter().any(|class| is_synth_entry(class)) {
        PluginKind::Synth
    } else if audio_classes.is_empty() {
        PluginKind::Unknown
    } else {
        PluginKind::Effect
    }
}

/// Whether one class of moduleinfo.json is a synth.
fn is_synth_entry(class: &Value) -> bool {
    let category = class.get(CATEGORY).and_then(Value::as_str).unwrap_or_default();
    let parts = class.get(SUB_CATEGORIES).and_then(Value::as_array).into_iter().flatten();
    is_synth_class(category, parts.filter_map(Value::as_str))
}

/// The text as plain JSON: its comments and its commas before a closing bracket taken out, its strings as written.
fn plain_json(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    let mut characters = text.chars().peekable();
    let mut is_in_string = false;
    while let Some(character) = characters.next() {
        if is_in_string {
            plain.push(character);
            if character == '\\' {
                plain.extend(characters.next());
            } else if character == '"' {
                is_in_string = false;
            }
            continue;
        }
        match (character, characters.peek().copied()) {
            ('"', _) => {
                is_in_string = true;
                plain.push(character);
            }
            ('/', Some('/')) => {
                characters.by_ref().take_while(|next| *next != LINE_END).for_each(drop);
                plain.push(LINE_END);
            }
            ('/', Some('*')) => skip_block_comment(&mut characters),
            (',', _) if closes_next(characters.clone()) => {}
            _ => plain.push(character),
        }
    }
    plain
}

/// Skip a block comment, from its opening `/*` to its closing `*/`.
fn skip_block_comment(characters: &mut impl Iterator<Item = char>) {
    let mut last = ' ';
    characters.next();
    for character in characters {
        if last == '*' && character == '/' {
            return;
        }
        last = character;
    }
}

/// Whether the next character that is not a space closes a list or an object.
fn closes_next(characters: impl Iterator<Item = char>) -> bool {
    let mut rest = characters.skip_while(|character| character.is_whitespace());
    matches!(rest.next(), Some(']' | '}'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_info_with_an_instrument_class_is_a_synth() {
        let text = r#"{
            // a comment
            "Name": "Test",
            "Classes": [
                { "Category": "Audio Module Class", "Sub Categories": ["Instrument", "Synth"], },
                /* the controller */
                { "Category": "Component Controller Class", },
            ],
        }"#;
        assert_eq!(kind_from_module_info(text), PluginKind::Synth);
    }

    #[test]
    fn module_info_whose_audio_classes_are_all_effects_is_an_effect() {
        let text = r#"{ "Classes": [ { "Category": "Audio Module Class", "Sub Categories": ["Fx", "Delay"] } ] }"#;
        assert_eq!(kind_from_module_info(text), PluginKind::Effect);
    }

    #[test]
    fn module_info_that_cannot_be_read_leaves_the_kind_unknown() {
        assert_eq!(kind_from_module_info("{ not json"), PluginKind::Unknown);
        assert_eq!(kind_from_module_info(r#"{ "Classes": [] }"#), PluginKind::Unknown);
    }

    #[test]
    fn a_comma_or_slash_inside_a_string_is_kept() {
        let text = r#"{ "Name": "a, b // c ]", "Classes": [] }"#;
        let info: Value = serde_json::from_str(&plain_json(text)).unwrap();
        assert_eq!(info.get("Name").and_then(Value::as_str), Some("a, b // c ]"));
    }

    #[test]
    fn a_synth_class_is_one_with_the_instrument_sub_category() {
        assert!(is_synth_class(AUDIO_MODULE_CLASS, "Instrument|Synth".split('|')));
        assert!(!is_synth_class(AUDIO_MODULE_CLASS, "Fx|Delay".split('|')));
        assert!(!is_synth_class("Component Controller Class", "Instrument".split('|')));
    }

    #[test]
    fn an_effect_class_is_an_audio_module_that_is_not_a_synth() {
        let effect = PluginRole::Effect;
        assert!(is_class_of(effect, AUDIO_MODULE_CLASS, "Fx|Delay".split('|')));
        assert!(!is_class_of(effect, AUDIO_MODULE_CLASS, "Instrument|Synth".split('|')));
        assert!(!is_class_of(effect, "Component Controller Class", "Fx".split('|')));
    }
}
