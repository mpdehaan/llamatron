// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Plugin (VST3)'s settings as an object: the plugin's place, its Plugin field offering the plugins that may be
//! effects, and its block's Mix shown; its id, the plugin's class and saved state, and its block's folder, in its data
//! alone.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{
    HasLayout, HasSettings, ObjectLayout, ObjectSetting, SettingsTab,
};
use llamatron_core::editing::edited::SavedObject as _;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::ValueError;
use llamatron_strings::marks;

use super::{FIRST_ID, MIX, PLUGIN_BLOCK, PLUGIN_ID};
use crate::constants::{spec, tabs};
use crate::plugins::{
    self, effect_choices, shown_effect, COMPONENT_STATE, CONTROLLER_STATE, PLUGIN, PLUGIN_CLASS,
};
use crate::registry::part_heading;
use crate::synth::sound::block::{EffectBlock, EFFECT};
use crate::synth::sound::list_item::SoundListItem as _;

#[derive(Clone, Debug, PartialEq)]
pub struct PluginEffectSettings {
    settings: Settings,
}

impl PluginEffectSettings {
    /// Give each plugin effect among a sound's blocks an id that no other block has: the one it has, unless a plugin
    /// effect before it has the same, else the lowest free, those that a block's other effect left there not free.
    pub(crate) fn give_ids(blocks: &mut [Data]) {
        let (mut taken, mut lacking) = (Vec::new(), Vec::new());
        for (place, block) in blocks.iter().enumerate() {
            let Some(effect) = PluginEffectSettings::of_block(block) else { continue };
            match effect.own(&PLUGIN_ID).filter(|id| !taken.contains(id)) {
                Some(id) => taken.push(id),
                None => lacking.push((place, effect)),
            }
        }
        taken.extend(blocks.iter().filter_map(|block| PLUGIN_ID.held_in(block)));
        for (place, mut effect) in lacking {
            let free = (FIRST_ID..).find(|id| !taken.contains(id));
            taken.extend(free);
            // A sound has no more effect blocks than ids, so the lowest free is one the setting takes.
            let _ = effect.set(&PLUGIN_ID, free);
            blocks[place] = effect.into_block(&blocks[place]);
        }
    }

    /// The settings with each block of its saved state stored as one shared block, as a file's base64 text read once
    /// gives it (3957 A).
    pub(crate) fn into_shared_state(mut self) -> PluginEffectSettings {
        for state in [&COMPONENT_STATE, &CONTROLLER_STATE] {
            let block = self.own(state);
            self.put(state, block);
        }
        self
    }

    /// The plugin effect an effect block's data has, where its effect is Plugin (VST3).
    pub fn of_block(block: &Data) -> Option<PluginEffectSettings> {
        let is_plugin = EFFECT.value_in(block) == spec::PLUGIN_EFFECT;
        is_plugin.then(|| PluginEffectSettings::from_data(block))
    }

    /// An effect block's data with these settings in place of its effect's, its Effect and Bypass as they were.
    pub fn into_block(self, block: &Data) -> Data {
        EffectBlock::of_item(block).with_effect_settings(&self.to_data()).item_data()
    }

    /// Play through a plugin that has loaded as an effect, by its name and its class, from the plugin's own starting
    /// state, the block's Mix back at its default of 100%, since the plugin has its own dry and wet; refused where
    /// either is not one the settings take.
    pub fn use_plugin(&mut self, name: &str, class: &str) -> Result<(), ValueError> {
        plugins::use_plugin(self, name, class)?;
        self.set(&MIX, None)
    }

    /// The block as the backend plays it: its Effect, Bypass, Mix and id, and the folder of the block its loaded
    /// plugin's spans cross through, where it has loaded; neither the plugin's class nor its saved state, which only
    /// its process reads.
    pub fn played(&self, block: &Data, folder: Option<String>) -> Data {
        let mut played = PluginEffectSettings::from_data(&Data::Null);
        // The id and the Mix this block has are ones their settings take.
        let _ = played.set(&PLUGIN_ID, self.own(&PLUGIN_ID));
        let _ = played.set(&MIX, self.own(&MIX));
        played.put(&PLUGIN_BLOCK, folder);
        played.into_block(block)
    }
}

impl HasSettings for PluginEffectSettings {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for PluginEffectSettings {
    fn of(settings: Settings) -> PluginEffectSettings {
        PluginEffectSettings { settings }
    }

    fn layout() -> ObjectLayout<PluginEffectSettings> {
        ObjectLayout::filed(vec![
            ObjectSetting::of(&PLUGIN)
                .offering(effect_choices)
                .shown_by(shown_effect)
                .none_labeled(marks::MSG_NONE_SHOWN),
            ObjectSetting::of(&PLUGIN_ID),
            ObjectSetting::of(&PLUGIN_CLASS),
            ObjectSetting::of(&COMPONENT_STATE),
            ObjectSetting::of(&CONTROLLER_STATE),
            ObjectSetting::of(&MIX),
            ObjectSetting::of(&PLUGIN_BLOCK),
        ])
        .with_tab(SettingsTab::of_place(tabs::FX, vec![PLUGIN.id(), MIX.id()]))
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::PLUGIN_EFFECT)
    }
}
