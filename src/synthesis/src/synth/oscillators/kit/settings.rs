// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A kit as an object, holding its voices, and one voice of it as an object: its name, its drum voice, and its Level,
//! Pan and the note that plays it.

use llamatron_core::data::Data;
use llamatron_core::editing::band::ColumnGroup;
use llamatron_core::editing::column::Column;
use llamatron_core::editing::control::{ControlKind, Gauge, Strides};
use llamatron_core::editing::edited::SavedObject;
use llamatron_core::editing::listing::{NamedObject, ObjectList};
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::tab::Tab;
use llamatron_strings::{labels, synths};

use super::{LEVEL, NOTE, PAN, VOICES};
use crate::constants::file_format::KitVoiceSetting;
use crate::constants::spec::KIT_VOICES;
use crate::settings::{Whole, Written};
use crate::synth::oscillators::drum_voice::{
    voice_rows, DrumVoiceSettings, VoiceAccess, VoiceRows,
};
use crate::synth::oscillators::text::{MSG_KIT_MIX_HEADING, MSG_KIT_VOICES_HEADING};

#[derive(Clone, Debug, PartialEq)]
pub struct KitVoiceSettings {
    name: Option<String>,
    voice: DrumVoiceSettings,
    level: Whole,
    pan: Whole,
    note: Whole,
}

impl KitVoiceSettings {
    /// Its name in the kit's list; none where it has none of its own.
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub fn set_name(&mut self, name: Option<String>) {
        self.name = name;
    }

    /// Its drum voice.
    pub fn voice(&self) -> &DrumVoiceSettings {
        &self.voice
    }

    fn voice_mut(&mut self) -> &mut DrumVoiceSettings {
        &mut self.voice
    }

    /// How loud it is, in percent.
    pub fn level(&self) -> i64 {
        self.level.played()
    }

    pub fn set_level(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.level.set(percent)
    }

    /// Where it stands from left to right.
    pub fn pan(&self) -> i64 {
        self.pan.played()
    }

    pub fn set_pan(&mut self, pan: Option<i64>) -> Result<(), Refusal> {
        self.pan.set(pan)
    }

    /// The note that plays it, at its own pitch.
    pub fn note(&self) -> i64 {
        self.note.played()
    }

    pub fn set_note(&mut self, note: Option<i64>) -> Result<(), Refusal> {
        self.note.set(note)
    }
}

impl SavedObject for KitVoiceSettings {
    fn from_data(data: &Data) -> KitVoiceSettings {
        KitVoiceSettings {
            name: data.get(KitVoiceSetting::NAME).and_then(Data::as_str).map(str::to_string),
            voice: DrumVoiceSettings::read(data),
            level: Whole::read(&LEVEL, data),
            pan: Whole::read(&PAN, data),
            note: Whole::read(&NOTE, data),
        }
    }

    /// Its data: its name first, then its drum voice, its Level and Pan, and its note, which stays written at any value,
    /// since a voice that leaves it out answers its own sound's number.
    fn to_data(&self) -> Data {
        let mut written = Written::new();
        written.extend(self.name.as_ref().map(|name| (KitVoiceSetting::NAME, Data::text(name))));
        self.voice.write(&mut written);
        self.level.write(&mut written);
        self.pan.write(&mut written);
        written.push((NOTE.key, Data::whole(self.note())));
        Data::map_of(written)
    }

    /// Its settings in the two columns the Kit tab shows: its drum voice's Machine and Model and knobs, under no
    /// heading of their own; then its Level, which steps by one, its Pan, its drum voice's Choke and Overlap, and its
    /// note, under the mix's heading.
    fn tabs(&self) -> Vec<Tab<KitVoiceSettings, ()>> {
        let access =
            VoiceAccess { get: KitVoiceSettings::voice, get_mut: KitVoiceSettings::voice_mut };
        let VoiceRows { machine_and_models, choke, overlap, knobs } =
            voice_rows(&self.voice, access);
        let mut sound = machine_and_models;
        sound.extend(knobs);
        let mut level = self.level.row(|o: &KitVoiceSettings| &o.level, |o, v| o.set_level(v));
        level.control = ControlKind::Gauge(Gauge::even(Strides::ONES));
        let mut mix = vec![level];
        mix.push(self.pan.row(|o: &KitVoiceSettings| &o.pan, |o, v| o.set_pan(v)));
        mix.extend([choke, overlap]);
        mix.push(self.note.row(|o: &KitVoiceSettings| &o.note, |o, v| o.set_note(v)));
        let columns = vec![
            Column { heading: None, groups: vec![sound] },
            Column { heading: Some(MSG_KIT_MIX_HEADING.to_string()), groups: vec![mix] },
        ];
        vec![Tab { label: synths::MSG_OSCILLATORS_TAB, bands: vec![ColumnGroup { columns }] }]
    }
}

/// A kit: its voices in their slots, as its data holds them, each slot's starting voice where the data lists fewer.
#[derive(Clone, Debug, PartialEq)]
pub struct Kit {
    voices: Vec<Data>,
}

impl Kit {
    /// The kit a part's data holds.
    pub fn of(oscillators: &Data) -> Kit {
        let starting = VOICES.default.to_data();
        let starting = starting.as_list().unwrap_or(&[]);
        let listed = oscillators.get(KIT_VOICES).and_then(Data::as_list).unwrap_or(&[]);
        let voice = |slot: usize| listed.get(slot).or(starting.get(slot)).cloned();
        Kit { voices: (0..starting.len().max(listed.len())).filter_map(voice).collect() }
    }

    /// Its voices, each by its own name, else the name its slot starts with.
    pub fn voices(&self) -> ObjectList<KitVoiceSettings> {
        let listed = |(slot, data): (usize, &Data)| {
            let object = KitVoiceSettings::from_data(data);
            let starting = labels::MSG_KIT_VOICE_NAMES.get(slot).copied().unwrap_or_default();
            let name = object.name().unwrap_or(starting).to_string();
            NamedObject { name, object }
        };
        let items = self.voices.iter().enumerate().map(listed).collect();
        ObjectList { heading: Some(MSG_KIT_VOICES_HEADING), items }
    }

    /// The voice of a number, from 1.
    pub fn voice(&self, number: usize) -> Option<KitVoiceSettings> {
        self.voices.get(number.checked_sub(1)?).map(KitVoiceSettings::from_data)
    }

    /// The kit with the voice of a number, from 1, renamed; None takes its own name away, so that it shows its slot's.
    pub fn rename_voice(&mut self, number: usize, name: Option<String>) {
        if let Some(mut voice) = self.voice(number) {
            voice.set_name(name);
            self.with_voice(number, &voice);
        }
    }

    /// The kit with the voice of a number, from 1, replaced.
    pub fn with_voice(&mut self, number: usize, voice: &KitVoiceSettings) {
        if let Some(place) = number.checked_sub(1).and_then(|slot| self.voices.get_mut(slot)) {
            *place = voice.to_data();
        }
    }

    /// The kit with the voice of a number, from 1, put back as its slot starts.
    pub fn reset_voice(&mut self, number: usize) {
        let starting = Kit::of(&Data::Null);
        let Some(slot) = number.checked_sub(1) else { return };
        if let (Some(voice), Some(place)) = (starting.voices.get(slot), self.voices.get_mut(slot)) {
            place.clone_from(voice);
        }
    }

    /// Its voices as its part's data holds them.
    pub fn voices_data(&self) -> Data {
        Data::List(self.voices.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::spec;

    #[test]
    fn a_kit_voices_settings_come_back_from_their_data_with_defaults_left_out() {
        let (snare_note, left, made_up_name) = (38, -20, "snare");
        let set = Data::map_of(vec![
            (KitVoiceSetting::NAME, Data::text(made_up_name)),
            (spec::MACHINE, Data::text(spec::SNARE)),
            (KitVoiceSetting::PAN, Data::whole(left)),
            (KitVoiceSetting::NOTE, Data::whole(snare_note)),
        ]);
        assert_eq!(KitVoiceSettings::from_data(&set).to_data(), set);
    }

    #[test]
    fn a_kit_voices_pan_refuses_past_its_side() {
        let mut voice = KitVoiceSettings::from_data(&Data::Map(Vec::new()));
        let (hard_right, past_it) = (super::super::MOST_PAN, super::super::MOST_PAN + 1);
        assert!(voice.set_pan(Some(hard_right)).is_ok());
        assert!(voice.set_pan(Some(past_it)).is_err());
        assert_eq!(voice.pan(), hard_right);
    }

    /// The names a kit's listing shows, in order.
    fn names(kit: &Kit) -> Vec<String> {
        kit.voices().items.into_iter().map(|voice| voice.name).collect()
    }

    #[test]
    fn a_kit_with_no_voices_of_its_own_lists_every_starting_voice_by_its_starting_name() {
        let kit = Kit::of(&Data::Null);
        assert_eq!(names(&kit), labels::MSG_KIT_VOICE_NAMES);
        assert_eq!(kit.voices().heading, Some(MSG_KIT_VOICES_HEADING));
    }

    #[test]
    fn a_voice_given_a_name_lists_by_it_and_renamed_to_nothing_by_its_slots() {
        let (snare, made_up_name) = (3, "crack");
        let mut kit = Kit::of(&Data::Null);
        kit.rename_voice(snare, Some(made_up_name.to_string()));
        assert_eq!(names(&kit)[snare - 1], made_up_name);
        kit.rename_voice(snare, None);
        assert_eq!(names(&kit), labels::MSG_KIT_VOICE_NAMES);
    }

    #[test]
    fn a_voice_reset_is_its_slots_starting_voice() {
        let (snare, left) = (3, -20);
        let starting = Kit::of(&Data::Null);
        let mut kit = starting.clone();
        let mut voice = kit.voice(snare).expect("the snare");
        assert!(voice.set_pan(Some(left)).is_ok());
        kit.with_voice(snare, &voice);
        assert_ne!(kit, starting);
        kit.reset_voice(snare);
        assert_eq!(kit, starting);
    }

    #[test]
    fn a_full_voice_list_comes_back_as_it_was_given() {
        let voices = Kit::of(&Data::Null).voices_data();
        let oscillators = Data::map_of(vec![(KIT_VOICES, voices.clone())]);
        assert_eq!(Kit::of(&oscillators).voices_data(), voices);
    }
}
