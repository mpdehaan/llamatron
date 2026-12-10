// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One voice of a kit as an object: its name, its drum voice, and its Level, Pan and the note that plays it.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::Edited;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::tab::Tab;
use llamatron_strings::synths;

use super::{LEVEL, NOTE, PAN};
use crate::constants::file_format::KitVoiceSetting;
use crate::settings::{Whole, Written};
use crate::synth::one_column_tab;
use crate::synth::oscillators::drum_voice::{
    voice_rows, DrumVoiceSettings, VoiceAccess, VoiceRows,
};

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

impl Edited for KitVoiceSettings {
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

    /// Its settings in one column: its drum voice's Machine and Model and knobs, its Level and Pan, its drum voice's
    /// Choke and Overlap, and its note, as the kit's columns stand.
    fn tabs(&self) -> Vec<Tab<KitVoiceSettings, ()>> {
        let access =
            VoiceAccess { get: KitVoiceSettings::voice, get_mut: KitVoiceSettings::voice_mut };
        let VoiceRows { machine_and_models, choke, overlap, knobs } =
            voice_rows(&self.voice, access);
        let mut rows = machine_and_models;
        rows.extend(knobs);
        rows.push(self.level.row(|o: &KitVoiceSettings| &o.level, |o, v| o.set_level(v)));
        rows.push(self.pan.row(|o: &KitVoiceSettings| &o.pan, |o, v| o.set_pan(v)));
        rows.extend([choke, overlap]);
        rows.push(self.note.row(|o: &KitVoiceSettings| &o.note, |o, v| o.set_note(v)));
        one_column_tab(synths::MSG_OSCILLATORS_TAB, rows)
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
}
