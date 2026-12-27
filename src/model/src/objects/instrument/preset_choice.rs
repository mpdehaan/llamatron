// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The preset that an instrument plays, by its synth's Type: worked out from the instrument's sound, which alone the set
//! saves, so that another preset chosen is another sound loaded, and a sound that a person changed is no preset.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value::ValueAccess;
use llamatron_strings::synths;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::synth::oscillators;
use llamatron_synthesis::synth::presets::SoundPreset;
use llamatron_synthesis::synth::sound::{sorted_by_name, SoundContext};

use crate::objects::instrument::sound::Sound;

/// The synth that the instrument plays.
pub static TYPE: Setting<TypedTextKind> =
    Setting::optional(spec::TYPE, synths::MSG_PART_TYPE_LABEL, TypedTextKind);
/// The preset that the sound is, by its name; left out where the sound is none of its synth's.
pub static PRESET: Setting<TypedTextKind> =
    Setting::optional(spec::PRESET, synths::MSG_PRESET_LABEL, TypedTextKind);

/// A synth and one of its presets, as an instrument's sound is one.
#[derive(Clone, Debug, PartialEq)]
pub struct PresetChoice {
    settings: Settings,
}

impl PresetChoice {
    /// The synth that a sound plays, and which of the synth's presets the sound is, an envelope or a modulator written as
    /// none the same as one left out that is none.
    pub fn from_sound(sound: &Sound) -> PresetChoice {
        let synth = sound.part_type(spec::OSCILLATORS);
        let data = sound.synth().with_none_left_out().to_data();
        let same =
            oscillators::presets(&synth).iter().find(|preset| preset.sound().to_data() == data);
        let mut choice = PresetChoice::of(Settings::default());
        choice.put(&PRESET, same.map(|preset| preset.name().to_string()));
        choice.put(&TYPE, Some(synth));
        choice
    }

    /// The presets of the synth chosen; none for a synth of no name the program knows.
    fn presets(&self) -> &'static [SoundPreset] {
        self.own(&TYPE).map_or(&[], |synth| oscillators::presets(&synth))
    }

    /// The preset chosen; none while no preset is.
    pub fn preset(&self) -> Option<&'static SoundPreset> {
        let chosen = self.own(&PRESET)?;
        self.presets().iter().find(|preset| preset.name() == chosen)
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

impl HasLayout<SoundContext> for PresetChoice {
    fn of(settings: Settings) -> PresetChoice {
        PresetChoice { settings }
    }

    /// The Type, then its presets in the order that its synth declares them.
    fn layout() -> ObjectLayout<PresetChoice, SoundContext> {
        ObjectLayout::filed(vec![
            ObjectSetting::with_access(&TYPE, type_access).offering(synths_offered).not_cleared(),
            ObjectSetting::of(&PRESET).offering(presets_offered).not_cleared().joining_steps(),
        ])
    }
}

/// The Type read from the choice, and chosen through it: another synth comes with its first preset.
fn type_access() -> ValueAccess<PresetChoice> {
    let own =
        |choice: &PresetChoice| choice.own(&TYPE).map_or(PlainValue::Nothing, PlainValue::Text);
    let store = |choice: &mut PresetChoice, plain: &PlainValue| {
        let chosen = plain.clone().into_data().as_ref().and_then(Data::as_str).map(str::to_string);
        if choice.own(&TYPE) == chosen {
            return Ok(());
        }
        choice.set(&TYPE, chosen)?;
        let first = choice.presets().first();
        choice.set(&PRESET, first.map(|preset| preset.name().to_string()))
    };
    ValueAccess::plain(own, store, own)
}

/// The synths that Type offers, by name: those that the track takes, and the one that plays now.
fn synths_offered(choice: &PresetChoice, around: &SoundContext) -> Vec<LabeledChoice> {
    let playing = choice.own(&TYPE);
    let is_offered = |synth: &str| {
        playing.as_deref() == Some(synth) || oscillators::is_taken(synth, around.track_takes)
    };
    let mut synths = sorted_by_name(oscillators::offered());
    synths.retain(|(synth, _)| is_offered(synth));
    synths.into_iter().map(|(synth, name)| LabeledChoice::word(synth, name)).collect()
}

/// The synth's presets, its plain sound first, each under its heading where it has one.
fn presets_offered(choice: &PresetChoice, _: &SoundContext) -> Vec<LabeledChoice> {
    let offered = |preset: &SoundPreset| {
        LabeledChoice::word(preset.name(), preset.name().to_string()).under(preset.heading())
    };
    choice.presets().iter().map(offered).collect()
}
