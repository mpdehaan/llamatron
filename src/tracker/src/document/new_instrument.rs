// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The instrument of a new track: Basic for a melodic track, MechaDrum's Kick for a drum track, and MechaDrum's kit for a
//! kit track.

use llamatron_model::file::data::Data;
use llamatron_model::objects::track_kind::TrackKind;
use llamatron_names::file_format::{
    DrumMachine, InstrumentKind, InstrumentRole, InstrumentSetting, PartSetting, SoundSetting,
};
use llamatron_names::spec;

use crate::tables::sounds::first_engine;

/// A new instrument's data, for a track of a kind.
pub fn new_instrument(kind: TrackKind) -> Data {
    let role = if kind.is_drum() {
        InstrumentRole::PERCUSSION
    } else {
        InstrumentRole::NORMAL
    };
    let engine = match kind {
        TrackKind::Kit => spec::KIT,
        TrackKind::Normal | TrackKind::Drum => first_engine(role),
    };
    let mut sound = Data::map_of(vec![(SoundSetting::ENGINE, Data::text(engine))]);
    if kind == TrackKind::Drum {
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
    fn a_new_instrument_of_each_kind_of_track_is_one_the_set_accepts() {
        for kind in [TrackKind::Normal, TrackKind::Drum, TrackKind::Kit] {
            assert!(
                Instrument::from_data(&new_instrument(kind)).is_ok(),
                "{kind:?}"
            );
        }
    }
}
