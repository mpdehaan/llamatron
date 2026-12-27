// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A built-in sound, an instrument's or a mixer's, as the instrument and mixers pages read and change it, through the
//! sound's own object.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_synthesis::constants::spec::OSCILLATORS;
use llamatron_synthesis::synth::oscillators;
use llamatron_synthesis::synth::oscillators::speech::{self, SpeechCue};
use llamatron_synthesis::synth::sound::{self, SynthSound};

use crate::objects::instrument::previews::PreviewKind;
use crate::objects::instrument::{Instrument, SOUND};

/// A built-in sound as its instrument or mixer holds it.
pub struct Sound {
    synth: SynthSound,
}

impl Sound {
    pub fn of(instrument: &Instrument) -> Sound {
        Sound::of_synth(
            instrument.own(&SOUND).unwrap_or_else(|| SynthSound::from_data(&Data::Null)),
        )
    }

    /// A sound as its own object holds it, such as a song's mixer's: its Character in the Amp's place, and its effects.
    pub fn of_synth(synth: SynthSound) -> Sound {
        Sound { synth }
    }

    /// The sound's own object.
    pub fn synth(&self) -> &SynthSound {
        &self.synth
    }

    /// What the instrument's starting preview pattern is for.
    pub fn preview_kind(&self, instrument: &Instrument) -> PreviewKind {
        if !instrument.is_built_in() {
            return PreviewKind::Melody;
        }
        let kind = self.part_type(OSCILLATORS);
        match oscillators::range(&kind) {
            oscillators::Suitability::Drum => PreviewKind::Drum,
            oscillators::Suitability::Kit => PreviewKind::Kit,
            oscillators::Suitability::Bass => PreviewKind::Bass,
            oscillators::Suitability::Chords => PreviewKind::Chords,
            oscillators::Suitability::Any | oscillators::Suitability::Speech => PreviewKind::Melody,
        }
    }

    /// Whether the sound says Words, as Speech does.
    pub fn says_words(&self) -> bool {
        speech::says_words(&self.part(OSCILLATORS))
    }

    /// What cues each piece of the Words the sound says: each pass's line, or under Speech's Note trigger each note's
    /// word.
    pub fn speech_cue(&self) -> SpeechCue {
        SpeechCue::of(&self.part(OSCILLATORS))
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
    pub fn item(&self, list: &str, number: usize) -> Data {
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
    pub fn with_value(&self, name: &str, value: Data) -> Data {
        let mut sound = self.synth.to_data();
        put(&mut sound, name, value);
        sound
    }

    /// The sound with a part replaced whole.
    pub fn with_part(&self, part: &str, value: Data) -> Data {
        self.changed(|sound| sound.set_part(part, value))
    }

    /// The sound with a part as its type starts.
    pub fn with_part_reset(&self, part: &str) -> Data {
        self.changed(|sound| sound.reset_part(part))
    }

    /// The sound with an item of one of its lists as its type starts, by its number from 1 and the key of its type.
    pub fn with_item_reset(&self, list: &str, number: usize, type_key: &str) -> Data {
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
    /// items to reach it; as it is for an empty item past the list's end, which is left out already.
    pub fn with_item(&self, list: &str, number: usize, item: Data) -> Data {
        let mut items = self.synth.items(list);
        if items.len() < number && sound::is_left_out(&item) {
            return self.synth.to_data();
        }
        while items.len() < number {
            items.push(Data::Map(Vec::new()));
        }
        if let Some(place) = number.checked_sub(1) {
            items[place] = item;
        }
        self.with_value(list, Data::List(items))
    }
}
