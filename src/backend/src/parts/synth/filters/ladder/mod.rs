// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Ladder: four poles of transistors, its slope from 6 to 24 dB, giving back the bass its Resonance thins.

mod sound;

use llamatron_names::spec;

pub use self::sound::*;
use super::texts;
use super::{CUTOFF, DRIVE, ENV_AMOUNT, KEY_TRACK, RESONANCE};
use crate::parts::{Control, Layout, Offers, Part, Preset, Read, Setting, Unit};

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
