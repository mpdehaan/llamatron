// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Ladder: four poles of transistors, its slope from 6 to 24 dB, giving back the bass its Resonance thins.

mod sound;

use llamatron_names::spec;
use rmpv::Value;

pub use self::sound::*;
use super::texts;
use super::{
    FilterMode, FilterRate, FilterRules, OwnSettings, CUTOFF, DRIVE, ENV_AMOUNT, KEY_TRACK,
    RESONANCE,
};
use crate::parts::{Control, Layout, Offers, Part, Preset, Read, Setting, Unit};
use crate::protocol::values::{number, word};

/// How much of the bass Resonance thins the Ladder gives back unless set: most of it, so that a resonant bass keeps
/// its weight, a little of the circuit's own thinning still heard.
const DEFAULT_BASS_COMPENSATION: f64 = 0.8;
/// How steep a pole of the Ladder is, in decibels an octave.
const DB_A_POLE: f64 = 6.0;
/// The slope of all four poles, in decibels an octave.
const FULL_SLOPE_DB: f64 = 24.0;

/// How the Ladder is built: low-pass alone, saturating in its loop, its circuit at four times the rate always, four
/// stages, and its Slope and bass compensation its own.
pub(crate) static RULES: FilterRules = FilterRules {
    modes: &[FilterMode::Low],
    push: 1.0,
    saturates: true,
    rate: FilterRate::Own,
    four_stages: true,
    own_settings,
};

/// The Slope sets how many of its poles it runs, 6 dB a pole; and only the Ladder gives back the bass its Resonance
/// thins.
fn own_settings(spec: &Value, own: &mut OwnSettings) {
    let slope = word(spec, spec::SLOPE, "")
        .parse::<f64>()
        .unwrap_or_else(|_| number(spec, spec::SLOPE, FULL_SLOPE_DB));
    own.poles = ((slope / DB_A_POLE).floor() as usize).clamp(1, STAGES);
    own.bass_compensation = number(spec, spec::BASS_COMPENSATION, DEFAULT_BASS_COMPENSATION);
}

pub static SLOPE: Setting = Setting {
    key: spec::SLOPE,
    label: texts::MSG_SLOPE,
    shown: None,
    control: Control::Choice {
        choices: &SLOPES,
        names: &texts::MSG_SLOPES,
    },
    default: Preset::Whole(24),
    read: Read::AsWritten,
};
pub static BASS_COMPENSATION: Setting = Setting {
    key: spec::BASS_COMPENSATION,
    label: texts::MSG_BASS_COMPENSATION,
    shown: None,
    control: Control::Gauge {
        lowest: 0,
        highest: 100,
        unit: Unit::Percent,
    },
    default: Preset::Whole(80),
    read: Read::Fraction,
};
/// The slopes a Ladder may take, in decibels an octave.
const SLOPES: [&str; 4] = ["6", "12", "18", "24"];

pub static LADDER: Part = Part {
    name: spec::LADDER,
    shown_name: texts::MSG_LADDER_NAME,
    settings: &[
        &CUTOFF,
        &RESONANCE,
        &SLOPE,
        &ENV_AMOUNT,
        &KEY_TRACK,
        &DRIVE,
        &BASS_COMPENSATION,
    ],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
