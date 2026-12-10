// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A built-in instrument's sound as the backend compiles it: read a part at a
//! time from the sound as it is stored, its engine's preset and its types' defaults filling what it leaves out, its times
//! in seconds and its shares as fractions.

use llamatron_backend::constants::spec;
use llamatron_backend::mixers::{MIXER_EFFECT_BLOCKS, SUBMIXERS};
use llamatron_core::data::Data;
use llamatron_model::file::constants::file_format::MixerSetting;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::song::Song;
use llamatron_model::schema::tables::limits::{LFO_COUNT, MAX_PERCENT};
use llamatron_synthesis::constants::file_format::{FilterSharing, MatrixSetting, SoundSetting};
use llamatron_synthesis::constants::spec::{
    AMP, CHARACTER, DISCONNECT_AMP, DISCONNECT_FILTER, EFFECTS, FILTER_SHARING, GLIDE, GLIDES,
    GLIDE_SHAPE, LFOS, MATRIX, ON, OSCILLATORS, TYPE, VOICES, VOLUME,
};
use llamatron_synthesis::dsp::{MILLISECONDS_A_SECOND, PERCENT};
use llamatron_synthesis::synth::sound::{self, described};
use llamatron_synthesis::synth::{self, amp, matrix, modulators};
use llamatron_synthesis::{effects, Part, Preset};

use crate::constants::spec::KIND;
use crate::playback::effect_blocks::blocks_spec;
use crate::playback::instrument_sound::{Sound, ENVELOPE_PARTS};

/// The sound as the backend compiles it; a drum plays at its own pitch on drums_from, the set's drum tuning note.
pub fn synth_spec(sound: &Sound, drums_from: i64) -> Data {
    let value = |name: &str| sound.value(name);
    let oscillators = part(sound, OSCILLATORS);
    let mut spec = vec![
        (KIND, value(SoundSetting::ENGINE)),
        (VOLUME, share(&value(VOLUME), PERCENT)),
        (spec::MIXER, Data::whole(sound.mixer())),
        (spec::PAN, share(&Data::whole(sound.pan()), PERCENT)),
        (VOICES, value(VOICES)),
        (GLIDES, Data::Bool(value(GLIDES).is_true())),
        (GLIDE, glide(sound)),
        (GLIDE_SHAPE, value(GLIDE_SHAPE)),
        (
            spec::FILTER_PER_NOTE,
            Data::Bool(value(FILTER_SHARING).as_str() == Some(FilterSharing::PER_NOTE)),
        ),
        (DISCONNECT_FILTER, Data::Bool(sound.connection_off(DISCONNECT_FILTER))),
        (DISCONNECT_AMP, Data::Bool(sound.connection_off(DISCONNECT_AMP))),
        (OSCILLATORS, oscillators.clone()),
        (
            spec::ENVELOPES,
            Data::List(ENVELOPE_PARTS.iter().map(|slot| part(sound, slot)).collect()),
        ),
        (SoundSetting::FILTER, part(sound, SoundSetting::FILTER)),
        (AMP, part(sound, AMP)),
        (LFOS, lfos(sound)),
        (EFFECTS, effects(sound)),
        (MATRIX, matrix(sound)),
    ];
    // A drum plays at its own pitch, from the set's drum tuning note.
    let kind = oscillators.get(TYPE).and_then(Data::as_str).unwrap_or_default();
    if synth::oscillators::range(kind) == synth::oscillators::Range::Drum {
        spec.push((spec::TUNED_FROM, Data::whole(drums_from)));
    }
    Data::map_of(spec)
}

/// The voice's Glide time, in seconds, the Voice column's on every engine, Oh3's included.
fn glide(sound: &Sound) -> Data {
    share(&sound.value(GLIDE), MILLISECONDS_A_SECOND)
}

/// A part of the voice as the backend reads it: its type alone where its type is none or has no description, else
/// each of its settings, as the set holds them where the part converts its own, or as its description says the backend
/// reads it.
fn part(sound: &Sound, part: &str) -> Data {
    let kind = sound.part_type(part);
    let Some(described) = described(&kind) else {
        return Data::map_of(vec![(TYPE, Data::text(&kind))]);
    };
    let value_of = |key: &str| sound.part_value(part, key);
    if converts_own(part, &kind) {
        return written_settings(described, &value_of);
    }
    described_settings(described, &value_of)
}

/// Whether a part of the voice converts its own settings as it is built: one whose type is an object of its own, and
/// every oscillator, the drum's and the kit's among them, whose compile in the backend converts theirs.
fn converts_own(part: &str, kind: &str) -> bool {
    part == OSCILLATORS || sound::editor(part, kind).is_some()
}

/// The modulators in their places, every slot of the four, None for one that is off or that no Mod Matrix route reads,
/// so that the matrix finds each by its number and the engine works out only what something hears; each other slot
/// its type and every setting of its type's description, as the description says the backend reads it.
fn lfos(sound: &Sound) -> Data {
    let read = lfos_read(sound);
    let mut lfos = Vec::new();
    for number in 1..=LFO_COUNT as usize {
        let setting = |name: &str| sound.lfo_setting(number, name);
        let kind = text_of(&setting(TYPE));
        let described = modulators::modulator(&kind);
        let Some(described) =
            described.filter(|_| !is_falsy(&setting(ON)) && read.contains(&number))
        else {
            lfos.push(Data::Null);
            continue;
        };
        lfos.push(described_settings(described, &setting));
    }
    Data::List(lfos)
}

/// What each FluidSynth channel, counted from 0, plays into: the submixer its instrument chose, counted from 1, and
/// its instrument's effect blocks as the backend compiles them.
#[derive(Clone, Debug, Default)]
pub struct FluidChannels {
    pub submixers: Vec<i64>,
    pub effects: Vec<Data>,
}

/// An instrument's effect blocks as the backend compiles them, as a FluidSynth channel plays them.
pub fn instrument_effects(instrument: &Instrument) -> Data {
    effects(&Sound::of(instrument))
}

/// A song's mixers as the backend compiles them: the four submixers' list and the master, each its Volume as a
/// fraction, its Character as an Amp's spec and its effect blocks; a mixer the song does not hold changes nothing. With
/// them, the submixer and the effect blocks of each FluidSynth channel.
pub fn mixers_spec(song: &Song, fluid: &FluidChannels) -> Data {
    let stored = song.mixers().and_then(Data::as_list).unwrap_or_default();
    let master = song.master();
    let submixers = (0..SUBMIXERS).map(|place| mixer_spec(stored.get(place))).collect();
    let fluid_submixers = fluid.submixers.iter().copied().map(Data::whole).collect();
    Data::map_of(vec![
        (spec::MIXERS, Data::List(submixers)),
        (spec::MASTER, mixer_spec(master)),
        (spec::FLUID_SUBMIXERS, Data::List(fluid_submixers)),
        (spec::FLUID_EFFECTS, Data::List(fluid.effects.clone())),
    ])
}

/// One mixer as the backend compiles it.
fn mixer_spec(stored: Option<&Data>) -> Data {
    let own = |name: &str| stored.and_then(|mixer| mixer.get(name));
    // A muted submixer passes nothing, whatever its Volume says.
    let muted = own(MixerSetting::MUTE).is_some_and(Data::is_true);
    let volume = if muted {
        Data::whole(0)
    } else {
        own(MixerSetting::VOLUME).cloned().unwrap_or_else(|| Data::whole(MAX_PERCENT))
    };
    // A Character with no type of its own, or one no registry holds, is the engine's default, a clean pass.
    let character = own(MixerSetting::CHARACTER);
    let described =
        character.and_then(|held| held.get(TYPE)).and_then(Data::as_str).and_then(amp::amp_type);
    let character_spec = match described {
        Some(described) => described_settings(described, &|key| {
            character
                .and_then(|held| held.get(key))
                .cloned()
                .or_else(|| described.default_of(key).map(Preset::to_data))
                .unwrap_or(Data::Null)
        }),
        None => Data::Map(Vec::new()),
    };
    Data::map_of(vec![
        (VOLUME, share(&volume, PERCENT)),
        (CHARACTER, character_spec),
        (
            EFFECTS,
            blocks_spec(own(MixerSetting::EFFECTS).and_then(Data::as_list), MIXER_EFFECT_BLOCKS),
        ),
    ])
}

/// The instrument's effect blocks in order, as many as it has, every setting given, shares as fractions, the empty
/// ones left out.
fn effects(sound: &Sound) -> Data {
    blocks_spec(sound.value(EFFECTS).as_list(), effects::EFFECT_BLOCKS as usize)
}

/// The Modulators slots a Mod Matrix route reads, by number, as its source or its via.
fn lfos_read(sound: &Sound) -> Vec<usize> {
    let count = sound.value(MATRIX).as_list().map_or(0, <[Data]>::len);
    let mut read = Vec::new();
    for slot in 1..=count {
        let settings = matrix_slot(sound, slot);
        for end in [MatrixSetting::SOURCE, MatrixSetting::VIA] {
            let number = settings.get(end).and_then(Data::as_str).and_then(modulators::slot_read);
            if let Some(number) = number {
                read.push(number);
            }
        }
    }
    read
}

/// The matrix's slots, each setting as the slot's description says the backend reads it, the amount a fraction either
/// way.
fn matrix(sound: &Sound) -> Data {
    let count = sound.value(MATRIX).as_list().map_or(0, <[Data]>::len);
    Data::List((1..=count).map(|number| matrix_slot(sound, number)).collect())
}

/// One Mod Matrix slot as the backend reads it, by its number from 1.
fn matrix_slot(sound: &Sound, number: usize) -> Data {
    described_values(&matrix::slot::SLOT, &|key| sound.matrix_setting(number, key))
}

/// A number as a fraction of a whole, such as a percentage of 100, always a float as the backend reads one.
fn share(value: &Data, whole: f64) -> Data {
    Data::Float(value.as_f64().unwrap_or(0.0) / whole)
}

/// A value's text, or nothing where it holds none.
fn text_of(value: &Data) -> String {
    value.as_str().unwrap_or_default().to_string()
}

/// Whether a value counts as nothing, as Python's truth does: none, false, zero or empty.
fn is_falsy(value: &Data) -> bool {
    match value {
        Data::Null | Data::Bool(false) => true,
        Data::Bool(true) => false,
        Data::Whole(whole) => *whole == 0,
        Data::Float(float) => *float == 0.0,
        Data::Text(text) => text.is_empty(),
        Data::List(items) => items.is_empty(),
        Data::Map(pairs) => pairs.is_empty(),
    }
}

/// A described part with each of its settings as the set holds it: its type, then each setting.
fn written_settings(described: &Part, value_of: &dyn Fn(&str) -> Data) -> Data {
    let mut pairs = vec![(TYPE, Data::text(described.name))];
    pairs.extend(described.settings.iter().map(|setting| (setting.key, value_of(setting.key))));
    Data::map_of(pairs)
}

/// A described part or slot as the backend reads it, each setting read by its key: its type, then each setting as its
/// description says the backend reads it.
fn described_settings(described: &Part, value_of: &dyn Fn(&str) -> Data) -> Data {
    let mut pairs = vec![(TYPE, Data::text(described.name))];
    pairs.extend(read_values(described, value_of));
    Data::map_of(pairs)
}

/// A described item, such as a Mod Matrix slot, as the backend reads it: each setting as its description says.
fn described_values(described: &Part, value_of: &dyn Fn(&str) -> Data) -> Data {
    Data::map_of(read_values(described, value_of))
}

/// Each of a description's settings by its key, as its Read says the backend reads it.
fn read_values(described: &Part, value_of: &dyn Fn(&str) -> Data) -> Vec<(&'static str, Data)> {
    let mut pairs = Vec::new();
    for setting in described.settings {
        let value = value_of(setting.key);
        let read = match setting.read.divisor() {
            Some(divisor) => share(&value, divisor),
            None => value,
        };
        pairs.push((setting.key, read));
    }
    pairs
}
