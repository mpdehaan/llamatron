// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument's built-in sound as the instrument page reads it, through the sound's own object, with what the
//! tracker alone knows: the kind of track it plays on, its mixer and its pan.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::edited::SavedObject as _;
use llamatron_model::file::constants::file_format::MixerWords;
use llamatron_model::objects::instrument::{Instrument, MIXER, PAN, ROLE, SOUND};
use llamatron_model::objects::instrument_previews::PreviewKind;
use llamatron_model::objects::track_kind::TrackKind;
use llamatron_model::schema::tables::defaults::DEFAULT_PAN;
use llamatron_model::schema::tables::limits::{FIRST_SUBMIXER, MAX_PERCENT};
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::constants::spec::{EFFECTS, OSCILLATORS, VOLUME};
use llamatron_synthesis::synth::matrix::settings::MatrixRoute;
use llamatron_synthesis::synth::oscillators;
use llamatron_synthesis::synth::sound::SynthSound;

use crate::constants::spec::{MUTE, PERCUSSION};
use crate::playback::realtime::transport::is_built_in;

/// An instrument's sound as it holds it.
pub struct Sound {
    synth: SynthSound,
    /// A mixer's Mute, which is no setting of a sound, read beside the sound its FX and Character settings make.
    mute: Option<Data>,
    kind: TrackKind,
    /// The submixer the instrument plays into, counted from 1, and its pan, 0 to 100.
    mixer: i64,
    pan: i64,
}

impl Sound {
    pub fn of(instrument: &Instrument) -> Sound {
        let is_percussion = instrument.own(&ROLE) == Some(PERCUSSION);
        Sound {
            kind: if is_percussion { TrackKind::Drum } else { TrackKind::Normal },
            synth: instrument.own(&SOUND).unwrap_or_else(|| SynthSound::from_data(&Data::Null)),
            mute: None,
            mixer: instrument.get(&MIXER),
            pan: instrument.get(&PAN),
        }
    }

    /// A song's mixer as the FX and Character settings read it: its Volume, 100% unless it says, whether it is muted,
    /// its Character in the Amp's place, and its effects.
    pub fn of_mixer(mixer: Option<&Data>) -> Sound {
        let stored = |key: &str| mixer.and_then(|mixer| mixer.get(key)).cloned();
        let volume = stored(MixerWords::VOLUME).unwrap_or(Data::whole(MAX_PERCENT));
        let mut parts = vec![(VOLUME, volume)];
        parts.extend(stored(MixerWords::CHARACTER).map(|character| (spec::AMP, character)));
        parts.extend(stored(MixerWords::EFFECTS).map(|effects| (EFFECTS, effects)));
        Sound {
            synth: SynthSound::from_data(&Data::map_of(parts)),
            mute: stored(MixerWords::MUTE),
            kind: TrackKind::Normal,
            mixer: FIRST_SUBMIXER,
            pan: DEFAULT_PAN,
        }
    }

    /// The sound's own object.
    pub fn synth(&self) -> &SynthSound {
        &self.synth
    }

    /// Whether the mixer the sound is read from is muted.
    pub fn is_muted(&self) -> bool {
        self.mute.as_ref().is_some_and(Data::is_true)
    }

    /// The submixer the instrument plays into, counted from 1.
    pub fn mixer(&self) -> i64 {
        self.mixer
    }

    /// Where the instrument stands between the speakers, 0 left to 100 right.
    pub fn pan(&self) -> i64 {
        self.pan
    }

    /// What the instrument's starting preview pattern is for.
    pub fn preview_kind(&self, instrument: &Instrument) -> PreviewKind {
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

    /// The sound as an instrument of a kind of track offers it.
    pub fn for_track(mut self, kind: TrackKind) -> Sound {
        self.kind = kind;
        self
    }

    /// Whether an instrument offers a type of oscillators: one for a kit, for one drum or for neither, as its track is.
    pub fn offers(&self, oscillators: &str) -> bool {
        let suited = match oscillators::range(oscillators) {
            oscillators::Suitability::Kit => TrackKind::Kit,
            oscillators::Suitability::Drum => TrackKind::Drum,
            oscillators::Suitability::Any
            | oscillators::Suitability::Bass
            | oscillators::Suitability::Chords => TrackKind::Normal,
        };
        suited == self.kind
    }

    /// A part as the sound holds it: its own, or its engine's preset's.
    pub fn part(&self, part: &str) -> Data {
        self.synth.part(part)
    }

    pub fn part_type(&self, part: &str) -> String {
        self.synth.part_type(part)
    }

    /// One setting of the effect block of a number, counted from 1, as the block holds it: the empty block's effect
    /// where it names none, and nothing for any other setting it leaves out.
    pub fn effect_setting(&self, number: usize, name: &str) -> Data {
        let blocks = self.synth.items(EFFECTS);
        match blocks.get(number - 1).and_then(|block| block.get(name)) {
            Some(held) => held.clone(),
            None if name == spec::EFFECT => Data::text(spec::NONE),
            None => Data::Null,
        }
    }

    /// The route of a Mod Matrix slot, by its number from 1.
    pub fn matrix_route(&self, number: usize) -> MatrixRoute {
        MatrixRoute::from_data(&self.item(spec::MATRIX, number))
    }

    /// One setting of a Modulators slot, by its number from 1, as the slot holds it, nothing where it leaves it out;
    /// its type an LFO unless set.
    pub fn lfo_setting(&self, number: usize, name: &str) -> Data {
        use llamatron_synthesis::synth::modulators;
        let slot = self.item(spec::LFOS, number);
        match slot.get(name) {
            Some(stored) => stored.clone(),
            None if name == spec::TYPE => Data::text(modulators::lfo::LFO.name),
            None => Data::Null,
        }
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
    /// A sound's data, with the mixer's Mute beside its settings where it is read from a mixer.
    fn with_mute(&self, mut sound: Data) -> Data {
        if let Some(mute) = &self.mute {
            put(&mut sound, MUTE, mute.clone());
        }
        sound
    }

    /// The sound's data as its own object changes it.
    fn changed(&self, change: impl FnOnce(&mut SynthSound)) -> Data {
        let mut sound = self.synth.clone();
        change(&mut sound);
        self.with_mute(sound.to_data())
    }

    /// The sound with one of its own settings changed.
    pub fn with_value(&self, name: &str, value: Data) -> Data {
        let mut sound = self.with_mute(self.synth.to_data());
        put(&mut sound, name, value);
        sound
    }

    /// The sound with a part replaced whole.
    pub(crate) fn with_part(&self, part: &str, value: Data) -> Data {
        self.changed(|sound| sound.set_part(part, value))
    }

    /// The sound with a part as its type starts.
    pub fn with_part_reset(&self, part: &str) -> Data {
        self.with_part(part, self.synth.starting_part(part, &self.part_type(part)))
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

    /// The sound with a part swapped for a type: its engine's preset's part where that is the type, else the type alone.
    pub fn with_part_type(&self, part: &str, kind: &str) -> Data {
        self.changed(|sound| sound.set_part_type(part, kind))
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

    /// The sound with settings of an item of one of its lists changed at once, as one edit, the items before it made
    /// empty.
    pub fn with_item_values(&self, list: &str, number: usize, values: &[(&str, Data)]) -> Data {
        let mut items = self.synth.items(list);
        while items.len() < number {
            items.push(Data::Map(Vec::new()));
        }
        for (name, value) in values {
            put(&mut items[number - 1], name, value.clone());
        }
        self.with_value(list, Data::List(items))
    }
}
