// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A built-in instrument's sound as the backend compiles it: read a part at a
//! time from the sound as it is stored, its engine's preset and its types' defaults filling what it leaves out, its times
//! in seconds and its shares as fractions.

use llamatron_backend::dsp::{MILLISECONDS_A_SECOND, PERCENT};
use llamatron_backend::mixers::{MIXER_EFFECT_BLOCKS, SUBMIXERS};
use llamatron_backend::parts::synth::{self, amp, matrix, modulators};
use llamatron_backend::parts::{effects, Part};
use llamatron_model::file::data::Data;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::song::Song;
use llamatron_model::schema::tables::limits::{LFO_COUNT, MAX_PERCENT};
use llamatron_names::file_format::{MatrixSetting, MixerSetting, SongSetting};
use llamatron_names::spec;

use crate::playback::effect_blocks::blocks_spec;
use crate::playback::instrument_sound::{PresetData, Sound, ENVELOPE_PARTS};

/// The sound as the backend compiles it; a drum plays at its own pitch on drums_from, the set's drum tuning note.
pub fn synth_spec(sound: &Sound, drums_from: i64) -> Data {
    let value = |name: &str| sound.value(name);
    let oscillators = part(sound, spec::OSCILLATORS);
    let mut spec = vec![
        (spec::KIND, value(spec::ENGINE)),
        (spec::VOLUME, share(&value(spec::VOLUME), PERCENT)),
        (spec::MIXER, Data::whole(sound.mixer())),
        (spec::PAN, share(&Data::whole(sound.pan()), PERCENT)),
        (spec::VOICES, value(spec::VOICES)),
        (spec::GLIDES, Data::Bool(value(spec::GLIDES).is_true())),
        (spec::GLIDE, glide(sound)),
        (spec::GLIDE_SHAPE, value(spec::GLIDE_SHAPE)),
        (
            spec::FILTER_PER_NOTE,
            Data::Bool(value(spec::FILTER_SHARING).as_str() == Some(spec::PER_NOTE)),
        ),
        (
            spec::DISCONNECT_FILTER,
            Data::Bool(sound.connection_off(spec::DISCONNECT_FILTER)),
        ),
        (
            spec::DISCONNECT_AMP,
            Data::Bool(sound.connection_off(spec::DISCONNECT_AMP)),
        ),
        (spec::OSCILLATORS, oscillators.clone()),
        (
            spec::ENVELOPES,
            Data::List(
                ENVELOPE_PARTS
                    .iter()
                    .map(|slot| part(sound, slot))
                    .collect(),
            ),
        ),
        (spec::FILTER, part(sound, spec::FILTER)),
        (spec::AMP, part(sound, spec::AMP)),
        (spec::LFOS, lfos(sound)),
        (spec::EFFECTS, effects(sound)),
        (spec::MATRIX, matrix(sound)),
    ];
    // A drum plays at its own pitch, from the set's drum tuning note.
    let kind = oscillators
        .get(spec::TYPE)
        .and_then(Data::as_str)
        .unwrap_or_default();
    if synth::oscillators::range(kind) == synth::oscillators::Range::Drum {
        spec.push((spec::TUNED_FROM, Data::whole(drums_from)));
    }
    Data::map_of(spec)
}

/// The voice's Glide time, in seconds, the Voice column's on every engine, Oh3's included.
fn glide(sound: &Sound) -> Data {
    share(&sound.value(spec::GLIDE), MILLISECONDS_A_SECOND)
}

/// A part of the voice as the backend reads it: its type alone where its type is none or has no description, else
/// each of its settings as its description says the backend reads it.
fn part(sound: &Sound, part: &str) -> Data {
    let kind = sound.part_type(part);
    match crate::tables::sounds::described(&kind) {
        Some(described) => described_part(described, sound, part),
        None => Data::map_of(vec![(spec::TYPE, Data::text(&kind))]),
    }
}

/// The modulators in their places, every slot of the four, None for one that is off or that no Mod Matrix route reads,
/// so that the matrix finds each by its number and the engine works out only what something hears; each other slot
/// its type and every setting of its type's description, as the description says the backend reads it.
fn lfos(sound: &Sound) -> Data {
    let read = lfos_read(sound);
    let mut lfos = Vec::new();
    for number in 1..=LFO_COUNT as usize {
        let setting = |name: &str| sound.lfo_setting(number, name);
        let kind = text_of(&setting(spec::TYPE));
        let described = modulators::modulator(&kind);
        let Some(described) =
            described.filter(|_| !is_falsy(&setting(spec::ON)) && read.contains(&number))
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
    let stored = song
        .stored_value(SongSetting::MIXERS)
        .and_then(Data::as_list)
        .unwrap_or_default();
    let master = song.stored_value(SongSetting::MASTER);
    let submixers = (0..SUBMIXERS)
        .map(|place| mixer_spec(stored.get(place)))
        .collect();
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
        own(MixerSetting::VOLUME)
            .cloned()
            .unwrap_or_else(|| Data::whole(MAX_PERCENT))
    };
    // A Character with no type of its own, or one no registry holds, is the engine's default, a clean pass.
    let character = own(MixerSetting::CHARACTER);
    let described = character
        .and_then(|held| held.get(spec::TYPE))
        .and_then(Data::as_str)
        .and_then(amp::amp_type);
    let character_spec = match described {
        Some(described) => described_settings(described, &|key| {
            character
                .and_then(|held| held.get(key))
                .cloned()
                .or_else(|| described.default_of(key).map(PresetData::to_data))
                .unwrap_or(Data::Null)
        }),
        None => Data::Map(Vec::new()),
    };
    Data::map_of(vec![
        (spec::VOLUME, share(&volume, PERCENT)),
        (spec::CHARACTER, character_spec),
        (
            spec::EFFECTS,
            blocks_spec(
                own(MixerSetting::EFFECTS).and_then(Data::as_list),
                MIXER_EFFECT_BLOCKS,
            ),
        ),
    ])
}

/// The instrument's effect blocks in order, as many as it has, every setting given, shares as fractions, the empty
/// ones left out.
fn effects(sound: &Sound) -> Data {
    blocks_spec(
        sound.value(spec::EFFECTS).as_list(),
        effects::EFFECT_BLOCKS as usize,
    )
}

/// The Modulators slots a Mod Matrix route reads, by number, as its source or its via.
fn lfos_read(sound: &Sound) -> Vec<usize> {
    let count = sound.value(spec::MATRIX).as_list().map_or(0, <[Data]>::len);
    let mut read = Vec::new();
    for slot in 1..=count {
        let settings = matrix_slot(sound, slot);
        for end in [MatrixSetting::SOURCE, MatrixSetting::VIA] {
            let number = settings
                .get(end)
                .and_then(Data::as_str)
                .and_then(modulators::slot_read);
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
    let count = sound.value(spec::MATRIX).as_list().map_or(0, <[Data]>::len);
    Data::List(
        (1..=count)
            .map(|number| matrix_slot(sound, number))
            .collect(),
    )
}

/// One Mod Matrix slot as the backend reads it, by its number from 1.
fn matrix_slot(sound: &Sound, number: usize) -> Data {
    described_values(&matrix::slot::SLOT, &|key| {
        sound.matrix_setting(number, key)
    })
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

/// A described part as the backend reads it: its type, then each of its settings, each as its description says the
/// backend reads it.
fn described_part(described: &Part, sound: &Sound, part: &str) -> Data {
    described_settings(described, &|key| sound.part_value(part, key))
}

/// A described part or slot as the backend reads it, each setting read by its key: its type, then each setting as its
/// description says the backend reads it.
fn described_settings(described: &Part, value_of: &dyn Fn(&str) -> Data) -> Data {
    let mut pairs = vec![(spec::TYPE, Data::text(described.name))];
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
