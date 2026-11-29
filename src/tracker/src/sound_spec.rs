// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A built-in instrument's sound as the backend compiles it: read a part at a
//! time from the sound as it is stored, its engine's preset and its types' defaults filling what it leaves out, its times
//! in seconds and its shares as fractions.

use llamatron_backend::modulation::lfo_speed;
use llamatron_backend::parts::{effects, Part, Read};
use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::file_format::MatrixSetting;
use llamatron_model::schema::tables::limits::LFO_COUNT;
use llamatron_names::characters;
use llamatron_names::spec;
use llamatron_strings::synths;

use crate::instrument_sound::Sound;
use crate::tables::sounds::{Preset, SLOT_DEFAULTS};

const MILLISECONDS: f64 = 1000.0;
const PERCENT: f64 = 100.0;
use crate::instrument_sound::ENVELOPE_PARTS;
const OSCILLATORS: &str = spec::OSCILLATORS;
const AMP: &str = spec::AMP;
const FILTER: &str = spec::FILTER;

/// The sound as the backend compiles it; a drum plays at its own pitch on drums_from, the set's drum tuning note.
pub fn synth_spec(sound: &Sound, drums_from: i64) -> Data {
    let value = |name: &str| sound.value(name);
    let oscillators = part(sound, OSCILLATORS);
    let mut spec = vec![
        (spec::KIND, value(spec::ENGINE)),
        (spec::VOLUME, share(&value(spec::VOLUME), PERCENT)),
        (spec::VOICES, value(spec::VOICES)),
        (
            spec::GLIDES,
            Data::Bool(!matches!(value(spec::GLIDES), Data::Bool(false))),
        ),
        (spec::GLIDE, glide(sound)),
        (
            spec::FILTER_PER_NOTE,
            Data::Bool(value(spec::FILTER_SHARING).as_str() == Some(spec::PER_NOTE)),
        ),
        (
            spec::DISCONNECT_FILTER,
            Data::Bool(matches!(value(spec::DISCONNECT_FILTER), Data::Bool(true))),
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
        (spec::FILTER, part(sound, FILTER)),
        (spec::AMP, part(sound, AMP)),
        (spec::LFOS, lfos(sound)),
        (spec::EFFECTS, effects(sound)),
        (spec::MATRIX, matrix(sound)),
    ];
    if oscillators.get(spec::TYPE).and_then(Data::as_str) == Some(spec::DRUM) {
        spec.push((spec::TUNED_FROM, Data::Whole(drums_from as i128)));
    }
    mapping(spec)
}

/// The voice's Glide time, in seconds, the Voice column's on every engine, Oh3's included.
fn glide(sound: &Sound) -> Data {
    share(&sound.value(spec::GLIDE), MILLISECONDS)
}

/// A part of the voice as the backend reads it: its type alone where its type is none or has no description, else
/// each of its settings as its description says the backend reads it.
fn part(sound: &Sound, part: &str) -> Data {
    let kind = sound.part_type(part);
    match crate::tables::sounds::described(&kind) {
        Some(described) => described_part(described, sound, part),
        None => mapping(vec![(spec::TYPE, Data::text(&kind))]),
    }
}

/// How a Mod Matrix source names a Modulators slot, followed by its number and, for one of a Snail's outputs, the
/// output's name.
const LFO_SOURCE_PREFIX: &str = spec::LFO;
/// A slot's Type that holds a Snail.
const SNAIL_TYPE: &str = spec::SNAIL;
/// A Snail's lane's speed: its setting, held as a whole number of its unit, the seconds a unit lasts, its lowest,
/// highest and default in its units, and how its value is shown.
pub struct LaneSpeed {
    pub name: &'static str,
    pub seconds_a_unit: f64,
    pub lowest: i64,
    pub highest: i64,
    pub default: i64,
    pub shown: &'static str,
    pub divisor: i64,
}

/// Slow's speed in seconds, 5 to 60; Slower's in tenths of a minute, 1 to 10 minutes; Slowest's in minutes, 10 to 60:
/// about how long a trip of the lane's from one side to the other takes.
pub const SNAIL_LANES: [LaneSpeed; 3] = [
    LaneSpeed {
        name: spec::SLOW_SPEED,
        seconds_a_unit: 1.0,
        lowest: 5,
        highest: 60,
        default: 30,
        shown: synths::MSG_SECONDS_SHOWN,
        divisor: 1,
    },
    LaneSpeed {
        name: spec::SLOWER_SPEED,
        seconds_a_unit: 6.0,
        lowest: 10,
        highest: 100,
        default: 50,
        shown: synths::MSG_TENTH_MINUTES_SHOWN,
        divisor: 10,
    },
    LaneSpeed {
        name: spec::SLOWEST_SPEED,
        seconds_a_unit: 60.0,
        lowest: 10,
        highest: 60,
        default: 30,
        shown: synths::MSG_MINUTES_SHOWN,
        divisor: 1,
    },
];

/// The LFOs in their places, every slot of the four, None for one that is off or that no Mod Matrix route reads, so that
/// the matrix finds each by its number and the engine works out only the LFOs something hears.
fn lfos(sound: &Sound) -> Data {
    let read = lfos_read(sound);
    let mut lfos = Vec::new();
    for number in 1..=LFO_COUNT as usize {
        // Each setting as the slot's Type plays it: an LFO leaves an LFO+'s own settings out (Sound::lfo_setting).
        let setting = |name: &str| sound.lfo_setting(number, name);
        if is_falsy(&setting(spec::ON)) || !read.contains(&number) {
            lfos.push(Data::Null);
            continue;
        }
        // A Snail has its two weightings, each a fraction either way, and each lane's speed, the seconds its switch
        // chooses.
        if setting(spec::TYPE).as_str() == Some(SNAIL_TYPE) {
            let seconds = SNAIL_LANES.iter().map(|lane| {
                let held = setting(lane.name)
                    .as_whole()
                    .map_or(lane.default, |held| held as i64);
                Data::Float(held as f64 * lane.seconds_a_unit)
            });
            lfos.push(mapping(vec![
                (spec::TYPE, Data::text(SNAIL_TYPE)),
                (spec::SLOW, share(&setting(spec::SLOW), PERCENT)),
                (spec::SLOWER, share(&setting(spec::SLOWER), PERCENT)),
                (spec::SECONDS, Data::List(seconds.collect())),
            ]));
            continue;
        }
        let speed = setting(spec::SPEED)
            .as_str()
            .unwrap_or(lfo_speed::DEFAULT_SPEED)
            .to_string();
        let percent = setting(spec::RATE_PERCENT).as_whole().unwrap_or(0) as f64;
        let mut lfo = vec![
            (spec::SHAPE, setting(spec::SHAPE)),
            (spec::RATE, Data::Float(lfo_speed::hertz(&speed, percent))),
            (spec::RESTART, setting(spec::RESTART)),
            (spec::FADE_IN, share(&setting(spec::FADE_IN), MILLISECONDS)),
        ];
        // A synced LFO's cycle is a length of the beat, which the backend times by the song's tempo.
        if setting(spec::SYNC) == Data::Bool(true) {
            let division = setting(spec::DIVISION)
                .as_str()
                .unwrap_or(lfo_speed::DEFAULT_DIVISION)
                .to_string();
            lfo.push((
                spec::QUARTERS,
                Data::Float(lfo_speed::quarters_of(&division)),
            ));
        }
        // At audio rate an LFO may follow the key, running at its ratio times each note's frequency.
        if speed == lfo_speed::AUDIO_SPEED && setting(spec::KEY) == Data::Bool(true) {
            let ratio = setting(spec::RATIO)
                .as_str()
                .map(lfo_speed::ratio_multiple)
                .unwrap_or(1.0);
            lfo.push((spec::KEY_RATIO, Data::Float(ratio)));
        }
        lfos.push(mapping(lfo));
    }
    Data::List(lfos)
}

/// The effects in order, every setting given, shares as fractions, the empty ones left out.
fn effects(sound: &Sound) -> Data {
    let count = sound
        .value(spec::EFFECTS)
        .as_list()
        .map_or(0, <[Data]>::len);
    let mut effects = Vec::new();
    for number in 1..=count {
        let settings = effects::every_setting();
        let mut effect = mapping(
            settings
                .iter()
                .map(|setting| (setting.key, sound.effect_setting(number, setting.key)))
                .collect(),
        );
        if effect.get(spec::EFFECT).and_then(Data::as_str) == Some(spec::NONE) {
            continue;
        }
        let fractions = settings
            .iter()
            .filter(|setting| setting.read == Read::Fraction)
            .map(|setting| setting.key);
        for name in fractions {
            let scaled = effect
                .get(name)
                .map(|value| share(value, PERCENT))
                .unwrap_or(Data::Float(0.0));
            set(&mut effect, name, scaled);
        }
        effects.push(effect);
    }
    Data::List(effects)
}

/// The Modulators slots a Mod Matrix route reads, by number, as its source or its via.
fn lfos_read(sound: &Sound) -> Vec<usize> {
    let count = sound.value(spec::MATRIX).as_list().map_or(0, <[Data]>::len);
    let mut read = Vec::new();
    for slot in 1..=count {
        let settings = every_setting(sound, spec::MATRIX, slot, SLOT_DEFAULTS);
        for end in [MatrixSetting::SOURCE, MatrixSetting::VIA] {
            let number = settings
                .get(end)
                .and_then(Data::as_str)
                .and_then(|name| name.strip_prefix(LFO_SOURCE_PREFIX))
                .and_then(|rest| rest.split(characters::WORD_JOINER).next())
                .and_then(|number| number.parse::<usize>().ok());
            if let Some(number) = number {
                read.push(number);
            }
        }
    }
    read
}

/// The matrix's slots, each amount a fraction either way.
fn matrix(sound: &Sound) -> Data {
    let count = sound.value(spec::MATRIX).as_list().map_or(0, <[Data]>::len);
    let mut slots = Vec::new();
    for number in 1..=count {
        let mut slot = every_setting(sound, spec::MATRIX, number, SLOT_DEFAULTS);
        let scaled = slot
            .get(spec::AMOUNT)
            .map(|value| share(value, PERCENT))
            .unwrap_or(Data::Float(0.0));
        set(&mut slot, spec::AMOUNT, scaled);
        slots.push(slot);
    }
    Data::List(slots)
}

/// Every setting of an item of one of the sound's lists, its defaults' names in their order.
fn every_setting(sound: &Sound, list: &str, number: usize, defaults: Preset) -> Data {
    let names: Vec<&str> = match defaults {
        Preset::Map(pairs) => pairs.iter().map(|(name, _)| *name).collect(),
        _ => Vec::new(),
    };
    mapping(
        names
            .iter()
            .map(|name| (*name, sound.item(list, number, name, defaults)))
            .collect(),
    )
}

/// A mapping of names to values, in order.
fn mapping(pairs: Vec<(&str, Data)>) -> Data {
    Data::Map(
        pairs
            .into_iter()
            .map(|(name, value)| (Data::text(name), value))
            .collect(),
    )
}

/// Put a value under a name in a mapping, replacing what it held.
fn set(map: &mut Data, name: &str, value: Data) {
    if let Data::Map(pairs) = map {
        if let Some(pair) = pairs.iter_mut().find(|(key, _)| key.as_str() == Some(name)) {
            pair.1 = value;
        }
    }
}

/// A number as a fraction of a whole, such as a percentage of 100, always a float as the backend reads one.
fn share(value: &Data, whole: f64) -> Data {
    Data::Float(number(value) / whole)
}

/// A number, whole or not, as a float.
fn number(value: &Data) -> f64 {
    match value {
        Data::Whole(whole) => *whole as f64,
        Data::Float(float) => *float,
        _ => 0.0,
    }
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
    let mut pairs = vec![(spec::TYPE, Data::text(described.name))];
    for setting in described.settings {
        let value = sound.part_value(part, setting.key);
        let read = match setting.read.divisor() {
            Some(divisor) => share(&value, divisor),
            None => value,
        };
        pairs.push((setting.key, read));
    }
    mapping(pairs)
}
