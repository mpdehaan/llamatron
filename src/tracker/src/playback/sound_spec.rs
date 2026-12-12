// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the backend compiles: a built-in instrument's sound as it plays, with what the tracker alone knows beside it,
//! its submixer, its pan and the note its drum is tuned from; and a song's mixers.

use llamatron_backend::constants::spec;
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::instrument::{Instrument, MIXER, PAN};
use llamatron_model::objects::song::Song;
use llamatron_synthesis::constants::spec::{EFFECTS, OSCILLATORS};
use llamatron_synthesis::effects::{self, EFFECT_BLOCKS};
use llamatron_synthesis::mixers::{MixerPlace, SUBMIXERS};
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
    effects::playing_blocks(&Sound::of(instrument).synth().items(EFFECTS), EFFECT_BLOCKS as usize)
}

/// A song's mixers as the backend compiles them: the four submixers' list and the master, each its Volume as a
/// fraction, its Character as an Amp's spec and its effect blocks; a mixer the song does not hold changes nothing. With
/// them, the submixer and the effect blocks of each FluidSynth channel.
pub fn mixers_spec(song: &Song, fluid: &FluidChannels) -> Data {
    let played = |place: MixerPlace| song.mixer(place).played();
    let submixers = (0..SUBMIXERS).map(|index| played(MixerPlace::Submixer(index))).collect();
    let fluid_submixers = fluid.submixers.iter().copied().map(Data::whole).collect();
    Data::map_of(vec![
        (spec::MIXERS, Data::List(submixers)),
        (spec::MASTER, played(MixerPlace::Master)),
        (spec::FLUID_SUBMIXERS, Data::List(fluid_submixers)),
        (spec::FLUID_EFFECTS, Data::List(fluid.effects.clone())),
    ])
}
