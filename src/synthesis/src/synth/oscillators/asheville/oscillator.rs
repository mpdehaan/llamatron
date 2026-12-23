// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One of Asheville's three oscillators as its settings are declared, once for all three: its Speed, its Rate at an
//! LFO's speed or its Range at the Audio speed, its Wave or its Shape, its Tune and Fine, its Mix, its Sub and the Sub's
//! level, and whether it is on. Each takes its settings' words and labels by its number, and Osc 3 offers waves and a range of its own.

use llamatron_core::editing::kinds::choice::{ChoiceKind, NamedWords};
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::listed_number::ListedNumberKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::shown;

use super::sound::Wave;
use super::text;
use crate::constants::spec;
use crate::synth::constants::part_values;
use crate::synth::oscillators::text as shared;
use crate::synth::text as synth_text;
use crate::{declared, Unit};

/// How many settings one oscillator has.
const SETTINGS_AN_OSCILLATOR: usize = 11;
/// How far an oscillator's Tune reaches either way, in cents: two octaves; and its Fine, in tenths of a cent.
const MOST_TUNE_CENTS: i64 = 2400;
const MOST_FINE_TENTHS: i64 = 100;
/// The octaves a sub falls under its oscillator, none first.
const SUB_OCTAVES: [i64; 3] = [NO_SUB, 1, 2];
const NO_SUB: i64 = 0;
/// A sub's level where it starts, in percent of full: as loud as an oscillator's sub was at full Mix before each sub had
/// a level of its own.
const STARTING_SUB_LEVEL: i64 = 70;
/// Each oscillator's Shape where it starts, in percent from triangle to a narrow pulse.
const STARTING_SHAPE: i64 = 33;
/// Every oscillator starts switched on.
const STARTS_ON: bool = true;

/// How fast an oscillator runs: at one of an LFO's speeds whatever the note, or at the note.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AshevilleSpeed {
    Low,
    Medium,
    High,
    Audio,
}

impl ClosedSet for AshevilleSpeed {
    const ALL: &'static [AshevilleSpeed] =
        &[AshevilleSpeed::Low, AshevilleSpeed::Medium, AshevilleSpeed::High, AshevilleSpeed::Audio];
    const WORDS: &'static [&'static str] =
        &[spec::LOW, spec::MEDIUM, spec::HIGH, part_values::AUDIO];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

impl ClosedSet for Wave {
    const ALL: &'static [Wave] = &[
        Wave::Sine,
        Wave::Triangle,
        Wave::SharkTooth,
        Wave::Saw,
        Wave::ReverseSaw,
        Wave::Square,
        Wave::WidePulse,
        Wave::NarrowPulse,
    ];
    const WORDS: &'static [&'static str] = &[
        spec::SINE,
        spec::TRIANGLE,
        spec::SHARK,
        spec::SAW,
        spec::REVERSE_SAW,
        spec::SQUARE,
        spec::WIDE,
        spec::NARROW,
    ];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// The declared settings of one oscillator.
pub(crate) struct AshevilleOscillatorSettings {
    pub(crate) speed: Setting<ChoiceKind<AshevilleSpeed>>,
    pub(crate) rate: Setting<WholeKind>,
    pub(crate) range: Setting<ListedNumberKind>,
    pub(crate) wave: Setting<ChoiceKind<Wave, NamedWords>>,
    pub(crate) shape: Setting<WholeKind>,
    pub(crate) tune: Setting<WholeKind>,
    pub(crate) fine: Setting<WholeKind>,
    pub(crate) mix: Setting<WholeKind>,
    pub(crate) sub: Setting<ListedNumberKind>,
    pub(crate) sub_level: Setting<WholeKind>,
    pub(crate) on: Setting<FlagKind>,
}

impl AshevilleOscillatorSettings {
    /// One oscillator's settings, each by its word in the file and its label, in the order Speed, Rate, Range, Wave,
    /// Shape, Tune, Fine, Mix, Sub, Sub level, On; the footages its Range offers and the waves its Wave offers with their
    /// names; and where it starts: its Range in feet, its Wave, its Tune in cents and its Mix in percent.
    pub(crate) const fn of(
        named: [(&'static str, &'static str); SETTINGS_AN_OSCILLATOR],
        (footages, waves): (&'static [i64], &'static [(&'static str, &'static str)]),
        (starting_range, starting_wave, starting_tune, starting_mix): (i64, Wave, i64, i64),
    ) -> AshevilleOscillatorSettings {
        let [speed, rate, range, wave, shape, tune, fine, mix, sub, sub_level, on] = named;
        AshevilleOscillatorSettings {
            speed: Setting::new(
                speed.0,
                speed.1,
                ChoiceKind::named(text::MSG_ASHEVILLE_SPEED_NAMES),
            )
            .defaulting_to(AshevilleSpeed::Audio)
            .short(synth_text::MSG_SHORT_SPEED),
            rate: declared::lfo_rate(rate.0, rate.1).short(synth_text::MSG_SHORT_RATE),
            range: declared::steps(range.0, range.1, footages, shown::footage)
                .defaulting_to(starting_range)
                .short(text::MSG_SHORT_RANGE),
            wave: Setting::new(wave.0, wave.1, ChoiceKind::only_named(waves))
                .defaulting_to(starting_wave)
                .short(shared::MSG_SHORT_WAVE),
            shape: declared::percent(shape.0, shape.1, STARTING_SHAPE)
                .short(synth_text::MSG_SHORT_SHAPE),
            tune: declared::bounded(
                tune.0,
                tune.1,
                (-MOST_TUNE_CENTS, MOST_TUNE_CENTS),
                text::MSG_ASHEVILLE_TUNE_UNIT,
            )
            .defaulting_to(starting_tune)
            .short(text::MSG_SHORT_TUNE),
            fine: declared::gauge(
                fine.0,
                fine.1,
                (-MOST_FINE_TENTHS, MOST_FINE_TENTHS),
                Unit::TenthCents,
            )
            .short(shared::MSG_SHORT_FINE),
            mix: declared::percent(mix.0, mix.1, starting_mix).short(text::MSG_SHORT_MIX),
            sub: declared::steps(sub.0, sub.1, &SUB_OCTAVES, shown::sub_octaves)
                .defaulting_to(NO_SUB)
                .short(text::MSG_SHORT_SUB),
            sub_level: declared::percent(sub_level.0, sub_level.1, STARTING_SUB_LEVEL)
                .short(text::MSG_SHORT_SUB_LEVEL),
            on: Setting::new(on.0, on.1, FlagKind)
                .defaulting_to(STARTS_ON)
                .short(synth_text::MSG_SHORT_ON),
        }
    }
}
