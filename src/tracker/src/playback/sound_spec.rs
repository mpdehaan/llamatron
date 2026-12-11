// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the backend compiles: a built-in instrument's sound as it plays, with what the tracker alone knows beside it,
//! its submixer, its pan and the note its drum is tuned from; and a song's mixers.

use llamatron_backend::constants::spec;
use llamatron_backend::mixers::{MIXER_EFFECT_BLOCKS, SUBMIXERS};
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings;
use llamatron_model::file::constants::file_format::MixerWords;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::song::{self, Song};
use llamatron_model::schema::tables::limits::MAX_PERCENT;
use llamatron_synthesis::constants::spec::{CHARACTER, EFFECTS, OSCILLATORS, TYPE, VOLUME};
use llamatron_synthesis::dsp::PERCENT;
use llamatron_synthesis::effects::{self, EFFECT_BLOCKS};
use llamatron_synthesis::synth::{amp, oscillators};

use crate::playback::instrument_sound::Sound;

/// The sound as the backend compiles it; a drum plays at its own pitch on drums_from, the set's drum tuning note.
pub fn synth_spec(sound: &Sound, drums_from: i64) -> Data {
    let mut spec = sound.synth().played();
    spec.set(spec::MIXER, Data::whole(sound.mixer()));
    spec.set(spec::PAN, Data::whole(sound.pan()));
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
    pub effects: Vec<Data>,
}

/// The effect blocks a FluidSynth channel plays its instrument through, as the backend compiles them; a built-in
/// synth's go in its own spec (synth_spec).
pub fn fluid_channel_effects(instrument: &Instrument) -> Data {
    effects::playing_blocks(&Sound::of(instrument).synth().items(EFFECTS), EFFECT_BLOCKS as usize)
}

/// A song's mixers as the backend compiles them: the four submixers' list and the master, each its Volume as a
/// fraction, its Character as an Amp's spec and its effect blocks; a mixer the song does not hold changes nothing. With
/// them, the submixer and the effect blocks of each FluidSynth channel.
pub fn mixers_spec(song: &Song, fluid: &FluidChannels) -> Data {
    let mixers = song.own(&song::MIXERS);
    let stored = mixers.as_ref().and_then(Data::as_list).unwrap_or_default();
    let master = song.own(&song::MASTER);
    let submixers = (0..SUBMIXERS).map(|place| mixer_spec(stored.get(place))).collect();
    let fluid_submixers = fluid.submixers.iter().copied().map(Data::whole).collect();
    Data::map_of(vec![
        (spec::MIXERS, Data::List(submixers)),
        (spec::MASTER, mixer_spec(master.as_ref())),
        (spec::FLUID_SUBMIXERS, Data::List(fluid_submixers)),
        (spec::FLUID_EFFECTS, Data::List(fluid.effects.clone())),
    ])
}

/// One mixer as the backend compiles it.
fn mixer_spec(stored: Option<&Data>) -> Data {
    let own = |name: &str| stored.and_then(|mixer| mixer.get(name));
    // A muted submixer passes nothing, whatever its Volume says.
    let muted = own(MixerWords::MUTE).is_some_and(Data::is_true);
    let volume = if muted {
        Data::whole(0)
    } else {
        own(MixerWords::VOLUME).cloned().unwrap_or_else(|| Data::whole(MAX_PERCENT))
    };
    // A Character with no type of its own, or one no registry holds, is the engine's default, a clean pass; one of a
    // registered type goes as the set holds it, its Amp's object giving its defaults.
    let character = own(MixerWords::CHARACTER);
    let registered = character
        .filter(|held| held.get(TYPE).and_then(Data::as_str).and_then(amp::amp_type).is_some());
    let character_spec = registered.cloned().unwrap_or_else(|| Data::Map(Vec::new()));
    let blocks = own(MixerWords::EFFECTS).and_then(Data::as_list).unwrap_or_default();
    Data::map_of(vec![
        (VOLUME, Data::Float(volume.as_f64().unwrap_or(0.0) / PERCENT)),
        (CHARACTER, character_spec),
        (EFFECTS, effects::playing_blocks(blocks, MIXER_EFFECT_BLOCKS)),
    ])
}
