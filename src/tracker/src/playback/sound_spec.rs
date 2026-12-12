// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the backend compiles: a built-in instrument's sound as it plays, with what the tracker alone knows beside it,
//! its submixer, its pan and the note its drum is tuned from; and a song's mixers.

use llamatron_backend::constants::spec;
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::edited::SavedObject as _;
use llamatron_core::editing::refusal::Refusal;
use llamatron_model::objects::instrument::{Instrument, MIXER, PAN};
use llamatron_model::objects::song::Song;
use llamatron_synthesis::constants::spec::{EFFECTS, OSCILLATORS};
use llamatron_synthesis::effects::{self, EFFECT_BLOCKS};
use llamatron_synthesis::song_mixers::SongMixers;
use llamatron_synthesis::synth::oscillators;

use crate::playback::instrument_sound::Sound;

/// The instrument's sound as the backend compiles it, beside its submixer and pan; a drum plays at its own pitch on
/// drums_from, the set's drum tuning note.
pub fn synth_spec(instrument: &Instrument, drums_from: i64) -> Data {
    let sound = Sound::of(instrument);
    let mut spec = sound.synth().played();
    spec.set(spec::MIXER, Data::whole(instrument.get(&MIXER)));
    spec.set(spec::PAN, Data::whole(instrument.get(&PAN)));
    if oscillators::range(&sound.part_type(OSCILLATORS)) == oscillators::Suitability::Drum {
        spec.set(spec::TUNED_FROM, Data::whole(drums_from));
    }
    spec
}

/// What each FluidSynth channel, counted from 0, plays into: the submixer its instrument chose, counted from 1, and
/// its instrument's effect blocks as the backend compiles them.
#[derive(Clone, Debug, Default)]
pub struct FluidChannels {
    pub submixers: Vec<i64>,
    pub(crate) effects: Vec<Data>,
}

/// The effect blocks a FluidSynth channel plays its instrument through, as the backend compiles them; a built-in
/// synth's go in its own spec (synth_spec).
pub(crate) fn fluid_channel_effects(instrument: &Instrument) -> Data {
    let blocks = Sound::of(instrument).synth().items(EFFECTS);
    Data::List(effects::playing_blocks(&blocks, EFFECT_BLOCKS as usize))
}

/// A song's mixers as the backend compiles them, with the submixer and the effect blocks of each FluidSynth channel;
/// refused where a channel's submixer is none of the song's.
pub fn mixers_spec(song: &Song, fluid: &FluidChannels) -> Result<Data, Refusal> {
    Ok(SongMixers::of_song(song, &fluid.submixers, &fluid.effects)?.to_data())
}
