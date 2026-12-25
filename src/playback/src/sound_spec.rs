// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the backend compiles: a built-in instrument's sound as it plays, with what playback alone knows beside it,
//! its submixer, its pan and the note its drum is tuned from; a song's mixers; and the seed a play's sound takes.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::SavedObject as _;
use llamatron_core::editing::value_error::ValueError;
use llamatron_engine::realizer::COMPARISON_SEED;
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::setlist::shown::drums_from;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Song;
use llamatron_synthesis::constants::spec::{EFFECTS, OSCILLATORS};
use llamatron_synthesis::dsp::PlaySeed;
use llamatron_synthesis::effects;
use llamatron_synthesis::instrument_spec::InstrumentSpec;
use llamatron_synthesis::song_mixers::SongMixers;
use llamatron_synthesis::synth::oscillators;

/// The seed a play's sound takes from the play's seed, the one its draws take: counted from the export comparisons'
/// seed, which mixes nothing in, so that the sound their recorded answers hold is that seed's.
pub fn sound_seed(seed: i64) -> PlaySeed {
    PlaySeed::new((seed ^ COMPARISON_SEED) as u32)
}

/// What the set gives a built-in instrument's sound beside the instrument's own: the note a drum is tuned from, and
/// every line its notes can say (`Setlist::words_lines`).
pub struct SetGiven {
    pub drums_from: i64,
    pub words: Vec<String>,
}

impl SetGiven {
    /// What a set gives an instrument of its own.
    pub fn of(setlist: &Setlist, instrument: &Instrument) -> SetGiven {
        SetGiven { drums_from: drums_from(setlist), words: setlist.words_lines(instrument) }
    }
}

/// The instrument's sound as the backend compiles it, beside its submixer and pan; a drum plays at its own pitch on
/// the set's drum tuning note, refused where that is no MIDI note; a speech synth says the set's lines.
pub fn synth_spec(instrument: &Instrument, given: SetGiven) -> Result<Data, ValueError> {
    let sound = Sound::of(instrument);
    let is_drum =
        oscillators::range(&sound.part_type(OSCILLATORS)) == oscillators::Suitability::Drum;
    let tuned_from = is_drum.then_some(given.drums_from);
    InstrumentSpec::written(sound.synth().played(), instrument, tuned_from, given.words)
}

/// What each outside sound (a FluidSynth channel, then a plugin's slot) plays into, in the outside sounds' order: the
/// submixer its instrument chose, counted from 1, and its instrument's effect blocks as the backend compiles them.
#[derive(Clone, Debug, Default)]
pub struct OutsideSounds {
    pub submixers: Vec<i64>,
    pub(crate) effects: Vec<Data>,
}

/// The effect blocks an outside sound plays its instrument through, as the backend compiles them; a built-in synth's
/// go in its own spec (synth_spec).
pub fn outside_effects(instrument: &Instrument) -> Data {
    let blocks = Sound::of(instrument).synth().items(EFFECTS);
    Data::List(effects::playing_blocks(&blocks))
}

/// A song's mixers as the backend compiles them, with the submixer and the effect blocks of each outside sound;
/// refused where a submixer is none of the song's.
pub fn mixers_spec(song: &Song, outside: &OutsideSounds) -> Result<Data, ValueError> {
    Ok(SongMixers::of_song(song, &outside.submixers, &outside.effects)?.to_data())
}
