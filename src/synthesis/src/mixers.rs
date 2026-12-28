// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song's mixer as an object: its Volume, whether it is muted, its Character (an Amp type held open over everything it
//! plays) and its effect blocks, each declared once; read from its data and written back, drawn on its page from
//! its rows, and compiled from what it plays.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value::ValueAccess;
use llamatron_strings::{fill, labels, named, synths};

use crate::constants::spec;
use crate::declared::gauge;
use crate::dsp::PERCENT;
use crate::synth::amp;
use crate::synth::sound::{sorted_by_name, SoundPartKind, SynthSound};
use crate::{effects, registry, Unit, FULL_PERCENT};

/// How many submixers a song has, and the number of the first, counted from 1.
pub const SUBMIXERS: usize = 4;
pub const FIRST_SUBMIXER: i64 = 1;

/// Which of a song's mixers: a submixer, counted from 0, or the master.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MixerPlace {
    Submixer(usize),
    Master,
}

impl MixerPlace {
    /// Every mixer of a song: its submixers in order, then its master.
    pub fn every() -> Vec<MixerPlace> {
        (0..SUBMIXERS).map(MixerPlace::Submixer).chain([MixerPlace::Master]).collect()
    }

    /// What a person sees the mixer called: a submixer by its number, and the master.
    pub fn label(self) -> String {
        match self {
            MixerPlace::Submixer(index) => {
                named(synths::MSG_SUBMIXER_NAME, &[(fill::NUMBER, (index + 1).into())])
            }
            MixerPlace::Master => labels::MSG_MASTER_LABEL.to_string(),
        }
    }

    /// The mixer that a person sees called by a label; none for the label of no mixer.
    pub fn from_label(label: &str) -> Option<MixerPlace> {
        MixerPlace::every().into_iter().find(|mixer| mixer.label() == label)
    }
}

/// How loud it passes what reaches it, in percent; as loud as it reaches where it says nothing.
pub static VOLUME: Setting<WholeKind> =
    gauge(spec::VOLUME, synths::MSG_VOLUME_LABEL, (0, FULL_PERCENT), Unit::Percent)
        .drawn(ControlKind::GAUGE)
        .defaulting_to(FULL_PERCENT);
/// Whether a submixer is silent, whatever its Volume says.
pub static MUTE: Setting<FlagKind> = Setting::new(spec::MUTE, labels::MSG_MUTE_LABEL, FlagKind);
/// Its Character, as its Amp type's data; a clean pass where it holds none.
pub static CHARACTER: Setting<SoundPartKind> =
    Setting::optional(spec::CHARACTER, synths::MSG_CHARACTER_LABEL, SoundPartKind);
/// Its effect blocks, a list.
pub(crate) static EFFECTS: Setting<SoundPartKind> =
    Setting::optional(spec::EFFECTS, synths::MSG_FX_TAB, SoundPartKind);

/// One of a song's mixers.
#[derive(Clone, Debug, PartialEq)]
pub struct MixerChannel {
    settings: Settings,
}

impl MixerChannel {
    /// The type of its Character, a clean pass where it names none.
    fn character_type(&self) -> String {
        amp::AMP_TYPE.value_in(&self.own(&CHARACTER).unwrap_or(Data::Null))
    }

    /// The mixer as a sound its Character and effect blocks are edited in: its Character in the Amp's place.
    pub fn sound(&self) -> SynthSound {
        let mut parts = Vec::new();
        parts.extend(self.own(&CHARACTER).map(|character| (spec::AMP, character)));
        parts.extend(self.own(&EFFECTS).map(|blocks| (spec::EFFECTS, blocks)));
        SynthSound::from_data(&Data::map_of(parts))
    }

    /// The mixer with its Character and effect blocks taken from the sound they are edited in.
    pub fn with_sound(&self, sound: &SynthSound) -> MixerChannel {
        let held = sound.to_data();
        let mut mixer = self.clone();
        mixer.put(&CHARACTER, held.get(spec::AMP).cloned());
        mixer.put(&EFFECTS, held.get(spec::EFFECTS).cloned());
        mixer
    }

    /// The share of what reaches it that it passes: its Volume, none while muted.
    pub fn level(&self) -> f64 {
        let volume = if self.get(&MUTE) { 0 } else { self.get(&VOLUME) };
        volume as f64 / PERCENT
    }

    /// Its Character as an Amp's data, a clean pass where it names no registered type.
    pub fn character(&self) -> Data {
        let is_registered = |character: &Data| {
            registry::entry(amp::REGISTRY, &amp::AMP_TYPE.value_in(character)).is_some()
        };
        let registered = self.own(&CHARACTER).filter(is_registered);
        registered.unwrap_or_else(|| Data::Map(Vec::new()))
    }

    /// Its effect blocks that play, each in its place.
    pub fn playing_blocks(&self) -> Vec<Data> {
        let blocks = self.own(&EFFECTS);
        let blocks = blocks.as_ref().and_then(Data::as_list).unwrap_or_default();
        effects::playing_blocks(blocks)
    }
}

/// The Character's type, read from the mixer, and chosen through it: a type starts the Character again, and nothing
/// takes it out to pass clean.
fn character_type() -> ValueAccess<MixerChannel> {
    ValueAccess::of(
        |mixer: &MixerChannel| mixer.own(&CHARACTER).map(|_| mixer.character_type()),
        |mixer: &mut MixerChannel, kind: Option<String>| {
            let started = kind.map(|kind| Data::map_of(vec![(spec::TYPE, Data::text(&kind))]));
            mixer.set(&CHARACTER, started)
        },
        MixerChannel::character_type,
    )
}

/// The Amp types a mixer's Character offers, by name.
fn characters_offered(_mixer: &MixerChannel, _around: &()) -> Vec<LabeledChoice> {
    let types = sorted_by_name(amp::offered());
    types.into_iter().map(|(kind, shown)| LabeledChoice::word(kind, shown)).collect()
}

impl HasSettings for MixerChannel {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for MixerChannel {
    fn of(settings: Settings) -> MixerChannel {
        MixerChannel { settings }
    }

    fn layout() -> ObjectLayout<MixerChannel> {
        ObjectLayout::filed(vec![
            ObjectSetting::of(&VOLUME),
            ObjectSetting::of(&MUTE),
            ObjectSetting::with_access(&CHARACTER, character_type).offering(characters_offered),
            ObjectSetting::of(&EFFECTS),
        ])
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::editing::edited::SavedObject;

    use super::*;

    /// A mixer read from its data writes the same data back, and one the song leaves out plays at full Volume, unmuted
    /// and clean.
    #[test]
    fn a_mixer_keeps_its_data_and_one_left_out_plays_plain() {
        let quiet = 60;
        let character = Data::map_of(vec![(spec::TYPE, Data::text(spec::TRANSISTOR))]);
        let data = Data::map_of(vec![
            (spec::VOLUME, Data::whole(quiet)),
            (spec::MUTE, Data::Bool(true)),
            (spec::CHARACTER, character),
        ]);
        assert_eq!(MixerChannel::from_data(&data).to_data(), data);
        let plain = MixerChannel::from_data(&Data::Null);
        assert_eq!(plain.get(&VOLUME), FULL_PERCENT);
        assert!(!plain.get(&MUTE));
        assert_eq!(plain.character_type(), spec::CLEAN);
        assert_eq!(plain.level(), 1.0);
    }
}
