// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Pitch Shifter: the sound moved in pitch three ways, by grains (Granulate), through a throat that talks
//! (Vocalize), and as a robotic vocoder played by the held notes (Digitize), with copies that swarm around it and a
//! chord of the clip's scale stacked above it. On an instrument it follows the held notes and the clip's scale; on a
//! mixer, which hears neither, what needs them is not offered.

mod following;
mod formants;
mod grains;
pub mod names;
mod sound;
#[cfg(test)]
mod tests;
pub mod texts;
mod vocoder;

use llamatron_names::{divisions, frequency_words as words, spec};

pub use self::sound::*;
use crate::parts::effects::MixerLimits;
use crate::parts::{
    Column, Condition, Control, Layout, LayoutItem, Offers, Part, Preset, Setting, Zone,
};

/// How far Pitch moves either way: two octaves of a seven-note scale, or of half steps; and where it starts, an
/// octave up.
pub const MOST_STEPS: i64 = 14;
pub const MOST_SEMITONES: i64 = 24;
const OCTAVE_UP_STEPS: i64 = 7;
const OCTAVE_UP_SEMITONES: i64 = 12;
/// How far Size moves the throat either way, in half steps.
pub const MOST_SIZE: i64 = 12;
/// How much of the shifted sound a new Pitch Shifter mixes in.
const STARTING_MIX: i64 = 50;
/// Where each of Vowel's zones starts on its gauge of 0 to 100: each vowel a quarter of the way past the last, a pair
/// shown between them.
const VOWEL_TOP: i64 = 100;

const MODES: [&str; 3] = [names::GRANULATE, names::VOCALIZE, names::DIGITIZE];
const COUNTS: [&str; 2] = [names::SCALE_STEPS, names::SEMITONES];
const CHORDS: [&str; 5] = [
    spec::OFF,
    names::THIRD,
    names::FIFTH,
    names::THIRD_AND_FIFTH,
    names::SEVENTH_CHORD,
];
pub const GRAIN_RATES: [&str; 18] = [
    words::HZ_8,
    words::HZ_12,
    words::HZ_16,
    words::HZ_25,
    words::HZ_35,
    words::HZ_50,
    words::HZ_75,
    words::HZ_100,
    words::HZ_150,
    divisions::THIRTY_SECOND,
    divisions::SIXTEENTH,
    divisions::SIXTEENTH_TRIPLET,
    divisions::EIGHTH,
    divisions::EIGHTH_TRIPLET,
    divisions::QUARTER,
    names::HALF_NOTE,
    names::WHOLE_NOTE,
    names::DOUBLE_NOTE,
];
const CARRIERS: [&str; 3] = [spec::SAW, spec::PULSE, spec::NOISE];

pub static MODE: Setting = Setting {
    shown: Some(texts::MSG_MODE_SHOWN),
    ..Setting::new(
        names::MODE,
        texts::MSG_MODE_LABEL,
        Control::named(&MODES, texts::MSG_MODE_NAMES),
        Preset::Text(names::GRANULATE),
    )
};
pub static PITCH_STEPS: Setting = Setting {
    shown: Some(texts::MSG_PITCH_SHOWN),
    ..Setting::new(
        names::PITCH_STEPS,
        texts::MSG_PITCH_LABEL,
        Control::ScaleSteps { most: MOST_STEPS },
        Preset::Whole(OCTAVE_UP_STEPS),
    )
};
pub static PITCH_SEMITONES: Setting = Setting {
    shown: Some(texts::MSG_PITCH_SHOWN),
    ..Setting::new(
        names::PITCH_SEMITONES,
        texts::MSG_PITCH_LABEL,
        Control::bounded(-MOST_SEMITONES, MOST_SEMITONES, texts::MSG_SEMITONES_SHOWN),
        Preset::Whole(OCTAVE_UP_SEMITONES),
    )
};
pub static STEPS: Setting = Setting {
    shown: Some(texts::MSG_STEPS_SHOWN),
    ..Setting::new(
        names::STEPS,
        texts::MSG_STEPS_LABEL,
        Control::named(&COUNTS, texts::MSG_STEPS_NAMES),
        Preset::Text(names::SCALE_STEPS),
    )
};
pub static SWARM: Setting = Setting {
    shown: Some(texts::MSG_SWARM_SHOWN),
    ..Setting::percent(names::SWARM, texts::MSG_SWARM_LABEL, 0)
};
pub static CHORD: Setting = Setting {
    shown: Some(texts::MSG_CHORD_SHOWN),
    ..Setting::new(
        names::CHORD,
        texts::MSG_CHORD_LABEL,
        Control::named(&CHORDS, texts::MSG_CHORD_NAMES),
        Preset::Text(spec::OFF),
    )
};
pub static GRAIN_RATE: Setting = Setting {
    shown: Some(texts::MSG_GRAIN_RATE_SHOWN),
    ..Setting::new(
        names::GRAIN_RATE,
        texts::MSG_GRAIN_RATE_LABEL,
        Control::named(&GRAIN_RATES, texts::MSG_GRAIN_RATE_NAMES),
        Preset::Text(names::WHOLE_NOTE),
    )
};
pub static GRIT: Setting = Setting {
    shown: Some(texts::MSG_GRIT_SHOWN),
    ..Setting::percent(names::GRIT, texts::MSG_GRIT_LABEL, 0)
};
pub static CLIMB: Setting = Setting {
    shown: Some(texts::MSG_CLIMB_SHOWN),
    ..Setting::off(names::CLIMB, texts::MSG_CLIMB_LABEL)
};
pub static SIZE: Setting = Setting {
    shown: Some(texts::MSG_SIZE_SHOWN),
    ..Setting::new(
        names::SIZE,
        texts::MSG_SIZE_LABEL,
        Control::bounded(-MOST_SIZE, MOST_SIZE, texts::MSG_SEMITONES_SHOWN),
        Preset::Whole(0),
    )
};
pub static VOWEL: Setting = Setting {
    shown: Some(texts::MSG_VOWEL_SHOWN),
    read: crate::parts::Read::Fraction,
    ..Setting::new(
        names::VOWEL,
        texts::MSG_VOWEL_LABEL,
        Control::Zoned {
            highest: VOWEL_TOP,
            zones: &[
                Zone::from(0, texts::MSG_VOWEL_A),
                Zone::from(9, texts::MSG_VOWEL_A_E),
                Zone::from(17, texts::MSG_VOWEL_E),
                Zone::from(34, texts::MSG_VOWEL_E_I),
                Zone::from(42, texts::MSG_VOWEL_I),
                Zone::from(59, texts::MSG_VOWEL_I_O),
                Zone::from(67, texts::MSG_VOWEL_O),
                Zone::from(84, texts::MSG_VOWEL_O_U),
                Zone::from(92, texts::MSG_VOWEL_U),
            ],
        },
        Preset::Whole(0),
    )
};
pub static CARRIER: Setting = Setting {
    shown: Some(texts::MSG_CARRIER_SHOWN),
    ..Setting::new(
        names::CARRIER,
        texts::MSG_CARRIER_LABEL,
        Control::named(&CARRIERS, texts::MSG_CARRIER_NAMES),
        Preset::Text(spec::SAW),
    )
};
pub static HOLD: Setting = Setting {
    shown: Some(texts::MSG_HOLD_SHOWN),
    ..Setting::off(names::HOLD, texts::MSG_HOLD_LABEL)
};

pub static PITCH_SHIFTER: Part = Part {
    name: names::NAME,
    shown_name: texts::MSG_NAME_SHOWN,
    settings: &[
        &MODE,
        &PITCH_STEPS,
        &PITCH_SEMITONES,
        &STEPS,
        &SWARM,
        &CHORD,
        &GRAIN_RATE,
        &GRIT,
        &CLIMB,
        &SIZE,
        &VOWEL,
        &CARRIER,
        &HOLD,
    ],
    layout: Layout::Columns(&[
        Column {
            heading: None,
            items: &[
                LayoutItem::Setting(&MODE),
                LayoutItem::When(
                    Condition::Is(names::STEPS, names::SCALE_STEPS),
                    &PITCH_STEPS,
                ),
                LayoutItem::When(
                    Condition::Is(names::STEPS, names::SEMITONES),
                    &PITCH_SEMITONES,
                ),
                LayoutItem::Setting(&STEPS),
                LayoutItem::Setting(&SWARM),
                LayoutItem::Setting(&CHORD),
            ],
        },
        Column {
            heading: Some(texts::MSG_GRANULATE_HEADING),
            items: &[
                LayoutItem::When(Condition::Is(names::MODE, names::GRANULATE), &GRAIN_RATE),
                LayoutItem::When(Condition::Is(names::MODE, names::GRANULATE), &GRIT),
                LayoutItem::When(Condition::Is(names::MODE, names::GRANULATE), &CLIMB),
            ],
        },
        Column {
            heading: Some(texts::MSG_VOCALIZE_HEADING),
            items: &[
                LayoutItem::When(Condition::Is(names::MODE, names::VOCALIZE), &SIZE),
                LayoutItem::When(Condition::Is(names::MODE, names::VOCALIZE), &VOWEL),
            ],
        },
        Column {
            heading: Some(texts::MSG_DIGITIZE_HEADING),
            items: &[
                LayoutItem::When(Condition::Is(names::MODE, names::DIGITIZE), &CARRIER),
                LayoutItem::When(Condition::Is(names::MODE, names::DIGITIZE), &HOLD),
            ],
        },
    ]),
    starts_on: &[(spec::MIX, Preset::Whole(STARTING_MIX))],
    changes: &[],
    offers: Offers {
        sources: &[],
        destinations: &[spec::BLOCK_VOWEL],
    },
    unhooks: &[],
};

/// What a mixer, which hears no notes and no single scale, does not offer of the Pitch Shifter: Steps and Chord stand
/// empty and Pitch counts half steps; Digitize, the grain rates that follow the note, and Climb are left out; and the
/// grain rate starts at 75 Hz.
pub static ON_MIXER: MixerLimits = MixerLimits {
    blocked: &[names::STEPS, names::CHORD],
    shown_instead: &[(names::PITCH_STEPS, &PITCH_SEMITONES)],
    left_out: &[
        (names::MODE, names::DIGITIZE),
        (names::GRAIN_RATE, names::HALF_NOTE),
        (names::GRAIN_RATE, names::WHOLE_NOTE),
        (names::GRAIN_RATE, names::DOUBLE_NOTE),
    ],
    hidden: &[names::CLIMB],
    starts_on: &[(names::GRAIN_RATE, Preset::Text(words::HZ_75))],
};
