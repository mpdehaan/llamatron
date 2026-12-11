// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! MechaDrum on a drum track as an object: its one drum voice in place of the oscillators.

use llamatron_core::data::Data;
use llamatron_core::editing::band::ColumnGroup;
use llamatron_core::editing::column::Column;
use llamatron_core::editing::edited::SavedObject;
use llamatron_core::editing::tab::Tab;
use llamatron_strings::synths;
use llamatron_strings::utils::pairs::lookup;

use crate::constants::spec;
use crate::settings::{part_data, Written};
use crate::synth::oscillators::drum_voice::{
    voice_rows, DrumVoiceSettings, VoiceAccess, VoiceRows,
};
use crate::synth::text::MSG_PART_HEADINGS;

#[derive(Clone, Debug, PartialEq)]
pub struct DrumOscillators {
    voice: DrumVoiceSettings,
}

impl DrumOscillators {
    /// Its drum voice.
    pub fn voice(&self) -> &DrumVoiceSettings {
        &self.voice
    }

    fn voice_mut(&mut self) -> &mut DrumVoiceSettings {
        &mut self.voice
    }
}

impl SavedObject for DrumOscillators {
    fn from_data(data: &Data) -> DrumOscillators {
        DrumOscillators { voice: DrumVoiceSettings::read(data) }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.voice.write(&mut written);
        part_data(spec::DRUM, written)
    }

    /// One tab of its voice, in a column headed as the oscillators' part: its Machine and Model, its Choke and
    /// Overlap, then its knobs.
    fn tabs(&self) -> Vec<Tab<DrumOscillators, ()>> {
        let access =
            VoiceAccess { get: DrumOscillators::voice, get_mut: DrumOscillators::voice_mut };
        let VoiceRows { machine_and_models, choke, overlap, knobs } =
            voice_rows(&self.voice, access);
        let mut rows = machine_and_models;
        rows.extend([choke, overlap]);
        rows.extend(knobs);
        let heading = lookup(MSG_PART_HEADINGS, &spec::OSCILLATORS).copied();
        let column = Column { heading: heading.map(str::to_string), groups: vec![rows] };
        vec![Tab {
            label: synths::MSG_OSCILLATORS_TAB,
            bands: vec![ColumnGroup { columns: vec![column] }],
        }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn a_drums_settings_come_back_from_their_data_with_defaults_left_out() {
        let group = 2;
        let set = part_of(
            spec::DRUM,
            &[(spec::MACHINE, Data::text(spec::TOM)), (spec::CHOKE, Data::whole(group))],
        );
        a_round_trip_keeps_what_is_set::<DrumOscillators>(&set);
        let starting = DrumOscillators::from_data(&part_of(spec::DRUM, &[]));
        assert_eq!(starting.to_data(), part_of(spec::DRUM, &[]));
    }
}
