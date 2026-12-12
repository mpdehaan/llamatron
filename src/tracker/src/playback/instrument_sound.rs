// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument's built-in sound as the instrument page reads it, through the sound's own object, with what the
//! tracker alone knows: its mixer and its pan.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::instrument::{Instrument, MIXER, PAN, SOUND};
use llamatron_model::objects::instrument_previews::PreviewKind;
use llamatron_model::schema::tables::defaults::DEFAULT_PAN;
use llamatron_model::schema::tables::limits::FIRST_SUBMIXER;
use llamatron_synthesis::constants::spec::OSCILLATORS;
use llamatron_synthesis::mixers::MixerChannel;
use llamatron_synthesis::synth::oscillators;
use llamatron_synthesis::synth::sound::SynthSound;

use crate::playback::realtime::transport::is_built_in;

/// An instrument's sound as it holds it.
pub struct Sound {
    synth: SynthSound,
    /// The submixer the instrument plays into, counted from 1, and its pan, 0 to 100.
    mixer: i64,
    pan: i64,
}

impl Sound {
    pub fn of(instrument: &Instrument) -> Sound {
        Sound {
            synth: instrument.own(&SOUND).unwrap_or_else(|| SynthSound::from_data(&Data::Null)),
            mixer: instrument.get(&MIXER),
            pan: instrument.get(&PAN),
        }
    }

    /// A song's mixer as the FX and Character settings read it: its Character in the Amp's place, and its effects.
    pub(crate) fn of_mixer(mixer: &MixerChannel) -> Sound {
        Sound { synth: mixer.sound(), mixer: FIRST_SUBMIXER, pan: DEFAULT_PAN }
    }

    /// The sound's own object.
    pub fn synth(&self) -> &SynthSound {
        &self.synth
    }

    /// The submixer the instrument plays into, counted from 1.
    pub(crate) fn mixer(&self) -> i64 {
        self.mixer
    }

    /// Where the instrument stands between the speakers, 0 left to 100 right.
    pub(crate) fn pan(&self) -> i64 {
        self.pan
    }

    /// What the instrument's starting preview pattern is for.
    pub(crate) fn preview_kind(&self, instrument: &Instrument) -> PreviewKind {
        if !is_built_in(instrument) {
            return PreviewKind::Melody;
        }
        let kind = self.part_type(OSCILLATORS);
        match oscillators::range(&kind) {
            oscillators::Suitability::Drum => PreviewKind::Drum,
            oscillators::Suitability::Kit => PreviewKind::Kit,
            oscillators::Suitability::Bass => PreviewKind::Bass,
            oscillators::Suitability::Chords => PreviewKind::Chords,
            oscillators::Suitability::Any => PreviewKind::Melody,
        }
    }

    /// A part as the sound holds it: its own, or its engine's part config's.
    pub fn part(&self, part: &str) -> Data {
        self.synth.part(part)
    }

    pub fn part_type(&self, part: &str) -> String {
        self.synth.part_type(part)
    }

    /// An item of one of the sound's lists, by its number from 1, as the sound holds it: an empty mapping for one it
    /// does not hold.
    pub(crate) fn item(&self, list: &str, number: usize) -> Data {
        self.synth.item(list, number)
    }
}

/// Put a value under a name in a mapping, replacing what it held, or adding it last.
fn put(map: &mut Data, name: &str, value: Data) {
    if !matches!(map, Data::Map(_)) {
        *map = Data::Map(Vec::new());
    }
    map.set(name, value);
}

impl Sound {
    /// The sound's data as its own object changes it.
    fn changed(&self, change: impl FnOnce(&mut SynthSound)) -> Data {
        let mut sound = self.synth.clone();
        change(&mut sound);
        sound.to_data()
    }

    /// The sound with one of its own settings changed.
    pub(crate) fn with_value(&self, name: &str, value: Data) -> Data {
        let mut sound = self.synth.to_data();
        put(&mut sound, name, value);
        sound
    }

    /// The sound with a part replaced whole.
    pub(crate) fn with_part(&self, part: &str, value: Data) -> Data {
        self.changed(|sound| sound.set_part(part, value))
    }

    /// The sound with a part as its type starts.
    pub(crate) fn with_part_reset(&self, part: &str) -> Data {
        self.with_part(part, self.synth.starting_part(part, &self.part_type(part)))
    }

    /// The sound with an item of one of its lists as its type starts, by its number from 1 and the key of its type.
    pub(crate) fn with_item_reset(&self, list: &str, number: usize, type_key: &str) -> Data {
        let mut items = self.synth.items(list);
        if let Some(item) = items.get_mut(number - 1) {
            let kind = item.get(type_key).cloned();
            *item = Data::Map(Vec::new());
            if let Some(kind) = kind {
                put(item, type_key, kind);
            }
        }
        self.with_value(list, Data::List(items))
    }

    /// The sound with one setting of a part changed.
    pub fn with_part_value(&self, part: &str, name: &str, value: Data) -> Data {
        let mut stored = self.part(part);
        put(&mut stored, name, value);
        self.with_part(part, stored)
    }

    /// The sound with an item of one of its lists replaced whole, by its number from 1, the list grown with empty
    /// items to reach it.
    pub(crate) fn with_item(&self, list: &str, number: usize, item: Data) -> Data {
        let mut items = self.synth.items(list);
        while items.len() < number {
            items.push(Data::Map(Vec::new()));
        }
        if let Some(place) = number.checked_sub(1) {
            items[place] = item;
        }
        self.with_value(list, Data::List(items))
    }
}
