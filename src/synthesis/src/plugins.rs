// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A VST3 plugin's place, declared once for a plugin synth and a plugin effect alike: the four settings of the place (the plugin, its class and the two blocks of its saved state) and how a
//! loaded plugin and its saved state change them, the plugins
//! its Plugin field offers in each role, listed by what the program's start gives, and the value the field shows.
//! None is listed until a lister is given, as in every test that gives none, so that no page depends on the computer.

use std::sync::{Arc, OnceLock};

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::kinds::bytes::BytesKind;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::value_error::ValueError;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, labels, marks, named};

use crate::constants::spec;

/// The VST3 plugin it plays through, by its folder's name without `.vst3`; none where it is left out.
pub static PLUGIN: Setting<TypedTextKind> =
    Setting::optional(spec::PLUGIN, labels::MSG_PLUGIN_LABEL, TypedTextKind)
        .error_text(errors::ERR_PLUGIN_NOT_TEXT);
/// The class of its plugin it plays, as 32 hexadecimal digits; none until the plugin has loaded.
pub static PLUGIN_CLASS: Setting<TypedTextKind> =
    Setting::optional(spec::PLUGIN_CLASS, labels::MSG_PLUGIN_LABEL, TypedTextKind)
        .error_text(errors::ERR_PLUGIN_CLASS_NOT_TEXT);
/// The two blocks of its plugin's saved state, its sound engine's and its controls', each in the plugin's own format;
/// none where the plugin gave none.
pub static COMPONENT_STATE: Setting<BytesKind> =
    Setting::optional(spec::COMPONENT_STATE, labels::MSG_PLUGIN_LABEL, BytesKind);
pub static CONTROLLER_STATE: Setting<BytesKind> =
    Setting::optional(spec::CONTROLLER_STATE, labels::MSG_PLUGIN_LABEL, BytesKind);

/// Play through a plugin that has loaded, by its name and its class's 32 hexadecimal digits, from the plugin's own
/// starting state; refused where either is not one the settings take.
pub fn use_plugin<O: HasSettings>(
    place: &mut O,
    name: &str,
    class: &str,
) -> Result<(), ValueError> {
    place.set(&PLUGIN, Some(name.to_string()))?;
    place.set(&PLUGIN_CLASS, Some(class.to_string()))?;
    place.put(&COMPONENT_STATE, None);
    place.put(&CONTROLLER_STATE, None);
    Ok(())
}

/// The state a plugin gave, by the plugin's name: its sound engine's block and its controls', each one block shared
/// with every copy that has it (3957 A).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedPluginState {
    pub plugin: String,
    pub component: Arc<[u8]>,
    pub controller: Arc<[u8]>,
}

/// Save the state a plugin gave, sharing its blocks; an empty block is left out.
pub fn save_plugin_state<O: HasSettings>(place: &mut O, state: &SavedPluginState) {
    let block = |bytes: &Arc<[u8]>| (!bytes.is_empty()).then(|| Arc::clone(bytes));
    place.put(&COMPONENT_STATE, block(&state.component));
    place.put(&CONTROLLER_STATE, block(&state.controller));
}

/// What lists the computer's VST3 plugins by their names, in order by name: those that may be synths, and those that
/// may be effects.
#[derive(Clone, Copy)]
pub struct PluginListers {
    pub synths: fn() -> Vec<String>,
    pub effects: fn() -> Vec<String>,
}

/// The listers given; the first given is used.
static LISTERS: OnceLock<PluginListers> = OnceLock::new();

/// List the computer's VST3 plugins with these listers from now on, wherever a Plugin field offers them.
pub fn list_plugins_with(listers: PluginListers) {
    let _ = LISTERS.set(listers);
}

/// The computer's VST3 plugins the lister one of the listers names gives, as they are now.
fn installed(lister: impl Fn(&PluginListers) -> fn() -> Vec<String>) -> Vec<String> {
    LISTERS.get().map_or_else(Vec::new, |listers| lister(listers)())
}

/// Each plugin, by its name, as a choice.
fn choices_of(names: Vec<String>) -> Vec<LabeledChoice> {
    let choice = |name: String| LabeledChoice::of(PlainValue::Text(name.clone()), name);
    names.into_iter().map(choice).collect()
}

/// The Plugin field's value: the plugin's name; "(not installed)" after one the computer lacks; "(none)" left out.
fn shown_of(chosen: Option<String>, installed: &[String]) -> String {
    match chosen {
        None => marks::MSG_NONE_SHOWN.to_string(),
        Some(name) if !installed.contains(&name) => {
            named(labels::MSG_PLUGIN_NOT_INSTALLED, &[(fill::NAME, name.into())])
        }
        Some(name) => name,
    }
}

/// A plugin synth's Plugin field's choices: each of the computer's VST3 plugins that may be a synth.
pub fn synth_choices<O, C>(_: &O, _: &C) -> Vec<LabeledChoice> {
    choices_of(installed(|listers| listers.synths))
}

/// A plugin effect's Plugin field's choices: each of the computer's VST3 plugins that may be an effect.
pub fn effect_choices<O, C>(_: &O, _: &C) -> Vec<LabeledChoice> {
    choices_of(installed(|listers| listers.effects))
}

/// A plugin synth's Plugin field's value.
pub fn shown_synth<O: HasSettings, C>(object: &O, _: &C) -> String {
    shown_of(object.own(&PLUGIN), &installed(|listers| listers.synths))
}

/// A plugin effect's Plugin field's value.
pub fn shown_effect<O: HasSettings, C>(object: &O, _: &C) -> String {
    shown_of(object.own(&PLUGIN), &installed(|listers| listers.effects))
}
