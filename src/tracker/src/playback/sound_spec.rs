// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A built-in instrument's sound as the backend compiles it: read a part at a
//! time from the sound as it is stored, its engine's preset and its types' defaults filling what it leaves out, its times
//! in seconds and its shares as fractions.

use llamatron_backend::constants::spec;
use llamatron_backend::mixers::{MIXER_EFFECT_BLOCKS, SUBMIXERS};
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::edited::SavedObject;
use llamatron_model::file::constants::file_format::MixerWords;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::song::{self, Song};
use llamatron_model::schema::tables::limits::{LFO_COUNT, MAX_PERCENT};
use llamatron_synthesis::constants::file_format::{FilterSharing, SoundWords};
use llamatron_synthesis::constants::spec::{
    AMP, CHARACTER, DISCONNECT_AMP, DISCONNECT_FILTER, EFFECTS, ENVELOPES, GLIDE, GLIDES,
    GLIDE_SHAPE, LFOS, MATRIX, OSCILLATORS, TYPE, VOICES, VOLUME,
};
use llamatron_synthesis::dsp::{MILLISECONDS_A_SECOND, PERCENT};
use llamatron_synthesis::effects;
use llamatron_synthesis::synth::sound::{described, setting_names, settings, ENVELOPE_PARTS};
use llamatron_synthesis::synth::{self, amp, matrix, modulators};

use crate::constants::spec::KIND;
use crate::playback::effect_blocks::blocks_spec;
use crate::playback::instrument_sound::Sound;

/// The sound as the backend compiles it; a drum plays at its own pitch on drums_from, the set's drum tuning note.
pub fn synth_spec(sound: &Sound, drums_from: i64) -> Data {
    let synth = sound.synth();
    let oscillators = part(sound, OSCILLATORS);
    let mut spec = vec![
        (KIND, Data::text(&synth.get(&settings::ENGINE))),
        (VOLUME, share(&Data::whole(synth.get(&settings::VOLUME)), PERCENT)),
        (spec::MIXER, Data::whole(sound.mixer())),
        (spec::PAN, share(&Data::whole(sound.pan()), PERCENT)),
        (VOICES, Data::whole(synth.get(&settings::VOICES))),
        (GLIDES, Data::Bool(synth.get(&settings::GLIDES))),
        (GLIDE, glide(sound)),
        (GLIDE_SHAPE, Data::text(synth.get(&settings::GLIDE_SHAPE))),
        (
            spec::FILTER_PER_NOTE,
            Data::Bool(synth.get(&settings::FILTER_SHARING) == FilterSharing::PER_NOTE),
        ),
        (DISCONNECT_FILTER, Data::Bool(synth.connection_off(DISCONNECT_FILTER))),
        (DISCONNECT_AMP, Data::Bool(synth.connection_off(DISCONNECT_AMP))),
        (OSCILLATORS, oscillators.clone()),
        (ENVELOPES, Data::List(ENVELOPE_PARTS.iter().map(|slot| part(sound, slot)).collect())),
        (SoundWords::FILTER, part(sound, SoundWords::FILTER)),
        (AMP, part(sound, AMP)),
        (LFOS, lfos(sound)),
        (EFFECTS, effects(sound)),
        (MATRIX, matrix(sound)),
    ];
    // A drum plays at its own pitch, from the set's drum tuning note.
    let kind = oscillators.get(TYPE).and_then(Data::as_str).unwrap_or_default();
    if synth::oscillators::range(kind) == synth::oscillators::Suitability::Drum {
        spec.push((spec::TUNED_FROM, Data::whole(drums_from)));
    }
    Data::map_of(spec)
}

/// The voice's Glide time, in seconds, the Voice column's on every engine, Oh3's included.
fn glide(sound: &Sound) -> Data {
    share(&Data::whole(sound.synth().get(&settings::GLIDE)), MILLISECONDS_A_SECOND)
}

/// A part of the voice as the backend reads it: its type alone where its type is none or has no description, else
/// each of its settings, as the set holds them where the part converts its own, or as its description says the backend
/// reads it.
fn part(sound: &Sound, part: &str) -> Data {
    let kind = sound.part_type(part);
    let Some(described) = described(&kind) else {
        return Data::map_of(vec![(TYPE, Data::text(&kind))]);
    };
    // Every part's type converts its own settings as its object reads them.
    let names = setting_names(part, &kind);
    written_settings(described.name, &names, &|key: &str| sound.synth().part_value(part, key))
}

/// The modulators in their places, every slot of the four, None for one that is off or that no Mod Matrix route reads,
/// so that the matrix finds each by its number and the engine works out only what something hears; each other slot
/// its type and every setting of its type's object the set holds, its type's object converting them.
fn lfos(sound: &Sound) -> Data {
    let read = lfos_read(sound);
    let slot = |number: usize| {
        let setting = |name: &str| sound.lfo_setting(number, name);
        let described = modulators::modulator(&text_of(&setting(TYPE)))?;
        let names = modulators::names(described.name)?;
        let slot = written_settings(described.name, &names, &setting);
        (read.contains(&number) && modulators::is_on(&slot)).then_some(slot)
    };
    let slots = (1..=LFO_COUNT as usize).map(|number| slot(number).unwrap_or(Data::Null));
    Data::List(slots.collect())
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
    effects(&Sound::of(instrument))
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
    Data::map_of(vec![
        (VOLUME, share(&volume, PERCENT)),
        (CHARACTER, character_spec),
        (
            EFFECTS,
            blocks_spec(own(MixerWords::EFFECTS).and_then(Data::as_list), MIXER_EFFECT_BLOCKS),
        ),
    ])
}

/// The instrument's effect blocks in order, as many as it has, every setting given, shares as fractions, the empty
/// ones left out.
fn effects(sound: &Sound) -> Data {
    let blocks = sound.synth().get(&settings::EFFECTS);
    blocks_spec(blocks.as_list(), effects::EFFECT_BLOCKS as usize)
}

/// The Modulators slots a Mod Matrix route reads, by number, as its source or its via.
fn lfos_read(sound: &Sound) -> Vec<usize> {
    let mut read = Vec::new();
    for slot in 1..=matrix_slots(sound) {
        let route = sound.matrix_route(slot);
        for end in [&matrix::SOURCE, &matrix::VIA] {
            read.extend(modulators::slot_read(&route.get(end)));
        }
    }
    read
}

/// How many Mod Matrix slots the sound holds.
fn matrix_slots(sound: &Sound) -> usize {
    sound.synth().items(MATRIX).len()
}

/// The matrix's slots, each as its route's object reads and writes it.
fn matrix(sound: &Sound) -> Data {
    let routes = (1..=matrix_slots(sound)).map(|number| sound.matrix_route(number).to_data());
    Data::List(routes.collect())
}

/// A number as a fraction of a whole, such as a percentage of 100, always a float as the backend reads one.
fn share(value: &Data, whole: f64) -> Data {
    Data::Float(value.as_f64().unwrap_or(0.0) / whole)
}

/// A value's text, or nothing where it holds none.
fn text_of(value: &Data) -> String {
    value.as_str().unwrap_or_default().to_string()
}

/// A described part with each of its settings as the set holds it: its type, then each setting.
fn written_settings(
    kind: &'static str,
    names: &[&'static str],
    value_of: &dyn Fn(&str) -> Data,
) -> Data {
    let mut pairs = vec![(TYPE, Data::text(kind))];
    let valued = names.iter().map(|name| (*name, value_of(name)));
    pairs.extend(valued.filter(|(_, value)| !value.is_null()));
    Data::map_of(pairs)
}
