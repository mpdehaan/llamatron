// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The instrument a new track holds: Basic for a melodic track, MechaDrum's Kick for a drum track.

use llamatron_model::file::data::Data;
use llamatron_names::file_format::{
    DrumMachine, InstrumentKind, InstrumentRole, InstrumentSetting, PartSetting, SoundSetting,
};

use crate::tables::sounds::first_engine;

/// A new instrument's data, by the role a track of its kind gives it.
pub fn new_instrument(role: &str) -> Data {
    let mut sound = Data::map_of(vec![(SoundSetting::ENGINE, Data::text(first_engine(role)))]);
    if role == InstrumentRole::PERCUSSION {
        sound.set(PartSetting::MACHINE, Data::text(DrumMachine::KICK));
    }
    Data::map_of(vec![
        (InstrumentSetting::ROLE, Data::text(role)),
        (
            InstrumentSetting::KIND,
            Data::text(InstrumentKind::BUILT_IN),
        ),
        (InstrumentSetting::SOUND, sound),
    ])
}

#[cfg(test)]
mod tests {
    use llamatron_model::objects::instrument::Instrument;

    use super::*;

    #[test]
    fn a_new_instrument_of_each_role_is_one_the_set_accepts() {
        for role in [InstrumentRole::NORMAL, InstrumentRole::PERCUSSION] {
            assert!(
                Instrument::from_data(&new_instrument(role)).is_ok(),
                "{role}"
            );
        }
    }
}
