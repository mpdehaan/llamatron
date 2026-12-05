// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument's built-in sound as the instrument page reads it: each setting its own, or its engine's preset's, or its part's type's default.

use llamatron_backend::parts::synth::oscillators;
use llamatron_backend::parts::{Condition, Setting};
use llamatron_model::file::data::Data;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::instrument_previews::PreviewKind;
use llamatron_model::objects::track_kind::TrackKind;
use llamatron_model::schema::tables::defaults::DEFAULT_PAN;
use llamatron_model::schema::tables::limits::{FIRST_SUBMIXER, MAX_PERCENT};
use llamatron_names::file_format::{InstrumentSetting, MixerSetting};
use llamatron_names::pairs::lookup;
use llamatron_names::spec;

use crate::playback::effect_blocks::{block_setting, mixer_block_setting};
use crate::playback::realtime::transport::is_built_in;
use crate::tables::sounds::{
    described, type_default, Preset, ENGINE_PRESETS, SOUND_DEFAULTS, STARTING_ENVELOPES,
    VOICE_PARTS,
};

/// The envelopes' parts, in the order a sound's list of envelopes holds them.
pub const ENVELOPE_PARTS: [&str; 3] = [spec::ENV1, spec::ENV2, spec::ENV3];

/// Whether a condition holds of settings that are read by their keys.
pub fn condition_holds(condition: &Condition, value: &dyn Fn(&str) -> Data) -> bool {
    let is_on = |key: &str| value(key) != Data::Bool(false);
    match condition {
        Condition::On(key) => is_on(key),
        Condition::Off(key) => !is_on(key),
        Condition::Is(key, wanted) => value(key).as_str() == Some(wanted),
        Condition::IsNot(key, wanted) => value(key).as_str() != Some(wanted),
        Condition::All(conditions) => conditions
            .iter()
            .all(|condition| condition_holds(condition, value)),
        Condition::Any(conditions) => conditions
            .iter()
            .any(|condition| condition_holds(condition, value)),
    }
}

/// A part's default as the set's data: what a setting holds before anything is written to it.
pub trait PresetData {
    fn to_data(self) -> Data;
}

impl PresetData for Preset {
    fn to_data(self) -> Data {
        match self {
            Preset::Null => Data::Null,
            Preset::Flag(flag) => Data::Bool(flag),
            Preset::Whole(number) => Data::whole(number),
            Preset::Text(text) => Data::Text(text.to_string()),
            Preset::List(items) => Data::List(items.iter().map(|item| item.to_data()).collect()),
            Preset::Map(pairs) => Data::Map(
                pairs
                    .iter()
                    .map(|(name, item)| (Data::text(name), item.to_data()))
                    .collect(),
            ),
        }
    }
}

fn found(table: &[(&str, Preset)], name: &str) -> Option<Preset> {
    lookup(table, &name).copied()
}

/// An instrument's sound as it holds it.
pub struct Sound {
    written: Option<Data>,
    kind: TrackKind,
    /// The submixer the instrument plays into, counted from 1, and its pan, 0 to 100.
    mixer: i64,
    pan: i64,
    /// Whether these are an instrument's settings or a mixer's, which hears no notes and no single scale; and how
    /// many notes an octave of the song's scale holds, by which a move along it is shown.
    place: SoundPlace,
    scale_notes: usize,
}

/// Where a sound's effects play: in an instrument's slot, which hears its notes and its clip's scale, or in a mixer's,
/// which hears neither.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundPlace {
    Instrument,
    Mixer,
}

/// The notes of the scales whose moves are named by interval.
pub const SEVEN_NOTES: usize = 7;

impl Sound {
    pub fn of(instrument: &Instrument) -> Sound {
        let role = instrument.stored_value(InstrumentSetting::ROLE);
        let is_percussion = role.and_then(Data::as_str) == Some(spec::PERCUSSION);
        Sound {
            kind: if is_percussion {
                TrackKind::Drum
            } else {
                TrackKind::Normal
            },
            written: instrument
                .stored_value(InstrumentSetting::SOUND)
                .filter(|sound| !sound.is_null())
                .cloned(),
            mixer: instrument.mixer(),
            pan: instrument.pan(),
            place: SoundPlace::Instrument,
            scale_notes: SEVEN_NOTES,
        }
    }

    /// The sound in a song whose scale holds a number of notes an octave.
    pub fn in_scale_of(mut self, notes: usize) -> Sound {
        self.scale_notes = notes;
        self
    }

    pub fn scale_notes(&self) -> usize {
        self.scale_notes
    }

    pub fn place(&self) -> SoundPlace {
        self.place
    }

    /// A song's mixer as the FX and Character settings read it: its Volume, 100% unless it says, whether it is muted,
    /// its Character in the Amp's place, and its effects.
    pub fn of_mixer(mixer: Option<&Data>) -> Sound {
        let stored = |key: &str| mixer.and_then(|mixer| mixer.get(key)).cloned();
        let volume = stored(MixerSetting::VOLUME).unwrap_or(Data::whole(MAX_PERCENT));
        let mut parts = vec![(spec::VOLUME, volume)];
        parts.extend(stored(MixerSetting::MUTE).map(|muted| (spec::MUTE, muted)));
        parts.extend(stored(MixerSetting::CHARACTER).map(|character| (spec::AMP, character)));
        parts.extend(stored(MixerSetting::EFFECTS).map(|effects| (spec::EFFECTS, effects)));
        Sound {
            written: Some(Data::map_of(parts)),
            kind: TrackKind::Normal,
            mixer: FIRST_SUBMIXER,
            pan: DEFAULT_PAN,
            place: SoundPlace::Mixer,
            scale_notes: SEVEN_NOTES,
        }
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
        let kind = self.part_type(spec::OSCILLATORS);
        match oscillators::range(&kind) {
            oscillators::Range::Drum => PreviewKind::Drum,
            oscillators::Range::Kit => PreviewKind::Kit,
            oscillators::Range::Bass => PreviewKind::Bass,
            oscillators::Range::Chords => PreviewKind::Chords,
            oscillators::Range::Any => PreviewKind::Melody,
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
            oscillators::Range::Kit => TrackKind::Kit,
            oscillators::Range::Drum => TrackKind::Drum,
            oscillators::Range::Any | oscillators::Range::Bass | oscillators::Range::Chords => {
                TrackKind::Normal
            }
        };
        suited == self.kind
    }

    fn own(&self, name: &str) -> Option<Data> {
        self.written
            .as_ref()
            .and_then(|sound| sound.get(name))
            .cloned()
    }

    /// The preset of the engine whose oscillators are of the sound's oscillators' Type, such as Oh3's for the acid
    /// oscillators, found by the Type its preset gives them, since a Type's name and its engine's need not agree.
    fn oscillators_preset(&self) -> Option<Preset> {
        let kind = self.part_type(spec::OSCILLATORS);
        ENGINE_PRESETS
            .iter()
            .find(|(_, preset)| {
                preset
                    .get(spec::OSCILLATORS)
                    .and_then(|oscillators| oscillators.get(spec::TYPE))
                    .is_some_and(|found| found.to_data().as_str() == Some(kind.as_str()))
            })
            .map(|(_, preset)| *preset)
    }

    fn engine_preset(&self) -> Option<Preset> {
        let engine = self.value(spec::ENGINE);
        found(ENGINE_PRESETS, engine.as_str().unwrap_or(""))
    }

    /// One of the sound's own settings: its own, the default, or its engine's preset's. Voices the sound does not
    /// set come from its oscillators' Type, since the oscillators are what the instrument plays as: one for a
    /// monosynth's, such as Asheville's, more for a polysynth's.
    pub fn value(&self, name: &str) -> Data {
        if let Some(own) = self.own(name) {
            return own;
        }
        if let Some(default) = SOUND_DEFAULTS.get(name) {
            return default.to_data();
        }
        if name == spec::VOICES {
            if let Some(voices) = self.oscillators_voices() {
                return voices.to_data();
            }
        }
        self.engine_preset()
            .and_then(|preset| preset.get(name))
            .map_or(Data::Null, Preset::to_data)
    }

    fn oscillators_voices(&self) -> Option<Preset> {
        let of_type = type_default(&self.part_type(spec::OSCILLATORS), spec::VOICES);
        of_type.or_else(|| self.oscillators_preset()?.get(spec::VOICES))
    }

    fn preset_part(&self, part: &str) -> Data {
        self.engine_preset()
            .and_then(|preset| preset.get(part))
            .map_or(Data::Map(Vec::new()), Preset::to_data)
    }

    /// A part as the sound holds it: its own, or its engine's preset's.
    pub fn part(&self, part: &str) -> Data {
        if let Some(place) = ENVELOPE_PARTS.iter().position(|each| *each == part) {
            if let Some(envelope) = self
                .own(spec::ENVELOPES)
                .as_ref()
                .and_then(Data::as_list)
                .and_then(|envelopes| envelopes.get(place))
            {
                return envelope.clone();
            }
        } else if let Some(own) = self.own(part) {
            return own;
        }
        self.preset_part(part)
    }

    pub fn part_type(&self, part: &str) -> String {
        self.part(part)
            .get(spec::TYPE)
            .and_then(Data::as_str)
            .unwrap_or("")
            .to_string()
    }

    /// One of a part's settings: its own, its preset's where the type is the preset's, or its type's default.
    pub fn part_value(&self, part: &str, name: &str) -> Data {
        let stored = self.part(part);
        if let Some(value) = stored.get(name) {
            return value.clone();
        }
        let kind = stored
            .get(spec::TYPE)
            .and_then(Data::as_str)
            .unwrap_or("")
            .to_string();
        let preset = self.preset_part(part);
        if preset.get(spec::TYPE).and_then(Data::as_str) == Some(kind.as_str()) {
            if let Some(value) = preset.get(name) {
                return value.clone();
            }
        }
        type_default(&kind, name).map_or(Data::Null, Preset::to_data)
    }

    /// One setting of an item of one of the sound's lists, the LFOs, the effects or the matrix, by its number from 1.
    pub fn item(&self, list: &str, number: usize, name: &str, defaults: Preset) -> Data {
        let items = self.value(list);
        let item = items
            .as_list()
            .and_then(|items| items.get(number - 1))
            .cloned()
            .unwrap_or(Data::Map(Vec::new()));
        item.get(name)
            .cloned()
            .unwrap_or_else(|| defaults.get(name).map_or(Data::Null, Preset::to_data))
    }

    /// One setting of an effect, by its number from 1: its own, else what its effect starts on where that differs from
    /// every effect's, else every effect's default.
    pub fn effect_setting(&self, number: usize, name: &str) -> Data {
        let effects = self.value(spec::EFFECTS);
        let blocks = effects.as_list();
        match self.place {
            SoundPlace::Instrument => block_setting(blocks, number, name),
            SoundPlace::Mixer => mixer_block_setting(blocks, number, name),
        }
    }

    /// One setting of a Mod Matrix slot, by its number from 1: its own, else the slot's default.
    pub fn matrix_setting(&self, number: usize, name: &str) -> Data {
        use llamatron_backend::parts::synth::matrix::slot::SLOT;
        let stored = self
            .value(spec::MATRIX)
            .as_list()
            .and_then(|items| items.get(number - 1))
            .and_then(|item| item.get(name))
            .cloned();
        stored.unwrap_or_else(|| SLOT.default_of(name).map_or(Data::Null, Preset::to_data))
    }

    /// One setting of a Modulators slot, by its number from 1: its own, else its type's default, the slot holding an
    /// LFO unless set.
    pub fn lfo_setting(&self, number: usize, name: &str) -> Data {
        use llamatron_backend::parts::synth::modulators;
        let slot = self
            .value(spec::LFOS)
            .as_list()
            .and_then(|items| items.get(number - 1))
            .cloned()
            .unwrap_or(Data::Map(Vec::new()));
        if let Some(stored) = slot.get(name) {
            return stored.clone();
        }
        let kind = slot
            .get(spec::TYPE)
            .and_then(Data::as_str)
            .unwrap_or(modulators::lfo::LFO.name)
            .to_string();
        if name == spec::TYPE {
            return Data::text(&kind);
        }
        modulators::modulator(&kind)
            .and_then(|part| part.default_of(name))
            .map_or(Data::Null, Preset::to_data)
    }
}

/// Put a value under a name in a mapping, replacing what it held, or adding it last.
fn put(map: &mut Data, name: &str, value: Data) {
    if !matches!(map, Data::Map(_)) {
        *map = Data::Map(Vec::new());
    }
    if let Data::Map(pairs) = map {
        match pairs.iter_mut().find(|(key, _)| key.as_str() == Some(name)) {
            Some((_, held)) => *held = value,
            None => pairs.push((Data::text(name), value)),
        }
    }
}

impl Sound {
    fn written_or_empty(&self) -> Data {
        self.written.clone().unwrap_or(Data::Map(Vec::new()))
    }

    /// The sound with one of its own settings changed.
    /// Whether one of the voice's connections, such as To Filter's, is off: as set by hand, else as a type standing
    /// in its place unhooks it, as the low-pass gate does.
    pub fn connection_off(&self, key: &str) -> bool {
        if let Some(own) = self.own(key) {
            return own.is_true();
        }
        VOICE_PARTS.iter().any(|part| self.part_unhooks(part, key))
    }

    /// Whether a part's type switches a connection off.
    pub fn part_unhooks(&self, part: &str, connection: &str) -> bool {
        let Some(described) = described(&self.part_type(part)) else {
            return false;
        };
        let holds = |condition: Condition| self.part_condition_holds(&condition, part);
        described
            .unhooks
            .iter()
            .filter(|unhook| unhook.connection == connection)
            .any(|unhook| unhook.condition.is_none_or(holds))
    }

    pub fn part_condition_holds(&self, condition: &Condition, part: &str) -> bool {
        condition_holds(condition, &|key| self.part_value(part, key))
    }

    pub fn with_value(&self, name: &str, value: Data) -> Data {
        let mut sound = self.written_or_empty();
        put(&mut sound, name, value);
        sound
    }

    /// The sound made from an engine's preset, its volume and LFOs kept.
    pub fn with_engine(&self, engine: &str) -> Data {
        let mut sound = Data::Map(vec![(Data::text(spec::ENGINE), Data::text(engine))]);
        for name in [spec::VOLUME, spec::LFOS] {
            if let Some(kept) = self.own(name) {
                put(&mut sound, name, kept);
            }
        }
        sound
    }

    fn with_part(&self, part: &str, value: Data) -> Data {
        let mut sound = self.written_or_empty();
        if ENVELOPE_PARTS.contains(&part) {
            let envelopes: Vec<Data> = ENVELOPE_PARTS
                .iter()
                .map(|each| {
                    if *each == part {
                        value.clone()
                    } else {
                        self.part(each)
                    }
                })
                .collect();
            put(&mut sound, spec::ENVELOPES, Data::List(envelopes));
        } else {
            put(&mut sound, part, value);
        }
        sound
    }

    /// A part as it starts on a type.
    fn starting_part(&self, part: &str, kind: &str) -> Data {
        let preset = self.preset_part(part);
        if preset.get(spec::TYPE).and_then(Data::as_str) == Some(kind) {
            return preset;
        }
        Data::map_of(vec![(spec::TYPE, Data::text(kind))])
    }

    /// The sound with a part as its type starts.
    pub fn with_part_reset(&self, part: &str) -> Data {
        self.with_part(part, self.starting_part(part, &self.part_type(part)))
    }

    /// The sound with an item of a part's list as it starts, by its number from 1.
    pub fn with_list_item_reset(&self, list: &PartList, number: usize) -> Data {
        let index = number - 1;
        let default = type_default(&self.part_type(list.part), list.key).map(Preset::to_data);
        let starting = default.as_ref().and_then(Data::as_list);
        let Some(starting) = starting.and_then(|items| items.get(index)) else {
            return self.written_or_empty();
        };
        let items = self.part_value(list.part, list.key);
        let mut items = items.as_list().map_or(Vec::new(), <[Data]>::to_vec);
        if let Some(item) = items.get_mut(index) {
            *item = starting.clone();
        }
        self.with_part_value(list.part, list.key, Data::List(items))
    }

    /// The sound with an item of one of its lists as its type starts, by its number from 1 and the key of its type.
    pub fn with_item_reset(&self, list: &str, number: usize, type_key: &str) -> Data {
        let items = self.value(list);
        let mut items = items.as_list().map_or(Vec::new(), <[Data]>::to_vec);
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
        let mut sound = self.with_part(part, self.starting_part(part, kind));
        // A new Type of oscillators plays as that Type does, its Voices back at the Type's own.
        if part == spec::OSCILLATORS {
            if let Data::Map(pairs) = &mut sound {
                pairs.retain(|(key, _)| key.as_str() != Some(spec::VOICES));
            }
        }
        for starting in STARTING_ENVELOPES {
            if part == spec::OSCILLATORS && starting.oscillators == kind {
                let changed = Sound {
                    written: Some(sound),
                    ..*self
                };
                sound = changed.with_part_type(starting.slot, starting.envelope);
            }
        }
        sound
    }

    /// The sound with one setting of a part changed.
    pub fn with_part_value(&self, part: &str, name: &str, value: Data) -> Data {
        let mut stored = self.part(part);
        put(&mut stored, name, value);
        self.with_part(part, stored)
    }

    /// The sound with one setting of an item of a part's list changed, by its number from 1: each item made to hold
    /// a place before it holds the list's first setting at its default, as an item turned off does.
    pub fn with_list_item(&self, list: &PartList, number: usize, name: &str, value: Data) -> Data {
        let mut items = self
            .part_value(list.part, list.key)
            .as_list()
            .map(<[Data]>::to_vec)
            .unwrap_or_default();
        while items.len() < number {
            items.push(Data::Map(vec![(
                Data::text(list.first.key),
                list.first.default.to_data(),
            )]));
        }
        put(&mut items[number - 1], name, value);
        self.with_part_value(list.part, list.key, Data::List(items))
    }

    /// The sound with one number of a setting of an item changed, such as a voice's Decay, by the item's number from 1
    /// and the number's place from 0.
    pub fn with_list_item_entry(&self, entry: &ListItemEntry<'_>, value: Data) -> Data {
        let ListItemEntry {
            list,
            number,
            setting,
            place,
        } = *entry;
        let written = self.list_item(list, number, setting);
        let mut entries = written.as_list().map_or(Vec::new(), <[Data]>::to_vec);
        if let Some(changed) = entries.get_mut(place) {
            *changed = value;
        }
        self.with_list_item(list, number, setting.key, Data::List(entries))
    }

    /// The name of an item of a part's list, by its number from 1, if a person gave it one.
    pub fn list_item_name(&self, list: &PartList, number: usize, key: &str) -> Option<String> {
        let items = self.part_value(list.part, list.key);
        let item = items.as_list()?.get(number - 1)?;
        item.get(key)?.as_text()
    }

    /// One setting of an item of a part's list, by its number from 1: its own, else the setting's default.
    pub fn list_item(&self, list: &PartList, number: usize, setting: &Setting) -> Data {
        let items = self.part_value(list.part, list.key);
        let item = items.as_list().and_then(|items| items.get(number - 1));
        item.and_then(|item| item.get(setting.key))
            .cloned()
            .unwrap_or_else(|| setting.default.to_data())
    }

    /// The sound with one setting of an item of one of its lists changed, the items before it made empty.
    /// The sound with several settings of an item of one of its lists changed at once, as one edit.
    pub fn with_item_values(&self, list: &str, number: usize, values: &[(&str, Data)]) -> Data {
        let mut items = self
            .value(list)
            .as_list()
            .map(<[Data]>::to_vec)
            .unwrap_or_default();
        while items.len() < number {
            items.push(Data::Map(Vec::new()));
        }
        for (name, value) in values {
            put(&mut items[number - 1], name, value.clone());
        }
        self.with_value(list, Data::List(items))
    }

    pub fn with_item(&self, list: &str, number: usize, name: &str, value: Data) -> Data {
        let mut items = self
            .value(list)
            .as_list()
            .map(<[Data]>::to_vec)
            .unwrap_or_default();
        while items.len() < number {
            items.push(Data::Map(Vec::new()));
        }
        put(&mut items[number - 1], name, value);
        self.with_value(list, Data::List(items))
    }

    /// The sound with one entry of a part's list of numbers changed, by its place from 0; nothing past its end.
    pub fn with_list_entry(&self, part: &str, key: &str, place: usize, value: Data) -> Data {
        let mut entries = self
            .part_value(part, key)
            .as_list()
            .map(<[Data]>::to_vec)
            .unwrap_or_default();
        if place < entries.len() {
            entries[place] = value;
        }
        self.with_part_value(part, key, Data::List(entries))
    }
}

/// One number of a setting of an item of a list: the item's number from 1, and the number's place from 0.
#[derive(Clone, Copy)]
pub struct ListItemEntry<'a> {
    pub list: &'a PartList,
    pub number: usize,
    pub setting: &'static Setting,
    pub place: usize,
}

/// A list setting of a voice part, such as Basic's oscillators: its part, its key, and its items' first setting, which
/// an item made only to hold a place holds.
pub struct PartList {
    pub part: &'static str,
    pub key: &'static str,
    pub first: &'static Setting,
}
