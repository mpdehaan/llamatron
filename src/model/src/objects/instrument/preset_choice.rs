// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The choice of a preset, which no set holds: a synth its track takes, by its Type, and one of that synth's presets.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::described::{
    HasLayout, HasSettings, ObjectLayout, ObjectSetting, SettingsTab,
};
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value::ValueAccess;
use llamatron_strings::synths;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::synth::oscillators::{self, Suitability};
use llamatron_synthesis::synth::presets::SoundPreset;
use llamatron_synthesis::synth::sound::sorted_by_name;

use crate::constants::tabs;

/// The synth whose presets are offered; the one the instrument plays while none is chosen.
pub static TYPE: Setting<TypedTextKind> =
    Setting::optional(spec::TYPE, synths::MSG_PART_TYPE_LABEL, TypedTextKind);
/// The preset, by its name; the synth's first while none is chosen.
pub static PRESET: Setting<TypedTextKind> =
    Setting::optional(spec::PRESET, synths::MSG_PRESET_LABEL, TypedTextKind);

/// Where a choice of preset stands: the oscillators the instrument's track takes, and the synth it plays now.
pub struct PresetContext {
    pub track_takes: Suitability,
    pub synth: String,
}

impl PresetContext {
    /// Whether Type offers a synth: one the track takes, and the one the instrument plays now.
    fn is_offered(&self, synth: &str) -> bool {
        synth == self.synth || oscillators::is_taken(synth, self.track_takes)
    }
}

/// A choice of a synth and of one of its presets, each left out until it is made.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PresetChoice {
    settings: Settings,
}

impl PresetChoice {
    /// The choice as it stands on an instrument: a synth its track does not take left out with its preset, the synth
    /// the instrument plays now left out, as it is the one offered then, and a preset the synth does not have left out.
    pub fn standing(&self, around: &PresetContext) -> PresetChoice {
        let mut standing = match self.own(&TYPE) {
            Some(synth) if !around.is_offered(&synth) => PresetChoice::default(),
            _ => self.clone(),
        };
        if standing.own(&TYPE).as_ref() == Some(&around.synth) {
            standing.unset(&TYPE);
        }
        let chosen = standing.preset(around).map(SoundPreset::name);
        if standing.own(&PRESET).as_deref() != chosen {
            standing.unset(&PRESET);
        }
        standing
    }

    /// The synth whose presets it offers.
    pub fn synth(&self, around: &PresetContext) -> String {
        self.own(&TYPE).unwrap_or_else(|| around.synth.clone())
    }

    /// The preset chosen, the synth's first until one is; none for a synth of no name the program knows.
    pub fn preset(&self, around: &PresetContext) -> Option<&'static SoundPreset> {
        let presets = oscillators::presets(&self.synth(around));
        let chosen = self.own(&PRESET);
        let named = chosen.and_then(|name| presets.iter().find(|preset| preset.name() == name));
        named.or(presets.first())
    }
}

impl HasSettings for PresetChoice {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout<PresetContext> for PresetChoice {
    fn of(settings: Settings) -> PresetChoice {
        PresetChoice { settings }
    }

    /// The box at the top of the Presets tab: the Type, then its presets in the order its synth declares them.
    fn layout() -> ObjectLayout<PresetChoice, PresetContext> {
        ObjectLayout::filed(vec![
            ObjectSetting::with_access(&TYPE, type_access)
                .offering(synths_offered)
                .defaulting_by(|_, around| PlainValue::Text(around.synth.clone())),
            ObjectSetting::of(&PRESET).offering(presets_offered).defaulting_by(first_preset),
        ])
        .with_tab(SettingsTab {
            top: vec![TYPE.id(), PRESET.id()],
            ..SettingsTab::new(tabs::PRESETS, Vec::new())
        })
    }
}

/// The Type read from the choice, and chosen through it: another synth leaves the preset on its first.
fn type_access() -> ValueAccess<PresetChoice> {
    let own =
        |choice: &PresetChoice| choice.own(&TYPE).map_or(PlainValue::Nothing, PlainValue::Text);
    let store = |choice: &mut PresetChoice, plain: &PlainValue| {
        let chosen = plain.clone().into_data().as_ref().and_then(Data::as_str).map(str::to_string);
        if choice.own(&TYPE) != chosen {
            choice.unset(&PRESET);
        }
        choice.set(&TYPE, chosen)
    };
    ValueAccess::plain(own, store, own)
}

/// The synths Type offers, by name.
fn synths_offered(_: &PresetChoice, around: &PresetContext) -> Vec<LabeledChoice> {
    let mut synths = sorted_by_name(oscillators::offered());
    synths.retain(|(synth, _)| around.is_offered(synth));
    synths.into_iter().map(|(synth, name)| LabeledChoice::word(synth, name)).collect()
}

/// The chosen synth's presets, its plain sound first, each under its heading where it has one.
fn presets_offered(choice: &PresetChoice, around: &PresetContext) -> Vec<LabeledChoice> {
    let offered = |preset: &SoundPreset| {
        LabeledChoice::word(preset.name(), preset.name().to_string()).under(preset.heading())
    };
    oscillators::presets(&choice.synth(around)).iter().map(offered).collect()
}

/// The chosen synth's first preset, by its name.
fn first_preset(choice: &PresetChoice, around: &PresetContext) -> PlainValue {
    let first = oscillators::presets(&choice.synth(around)).first();
    first.map_or(PlainValue::Nothing, |preset| PlainValue::Text(preset.name().to_string()))
}
