// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Ladder: four poles of transistors, its slope from 6 to 24 dB, giving back the bass its Resonance thins.

mod settings;
mod sound;

pub use self::settings::LadderFilter;
pub use self::sound::*;
use super::{text, CUTOFF, DRIVE, ENV_AMOUNT, KEY_TRACK, RESONANCE};
use crate::constants::spec;
use crate::{Control, Layout, Offers, Part, Preset, Setting, StepFormat};

/// The Slope sets how many of its poles it runs, 6 dB a pole.
pub static SLOPE: Setting = Setting::new(
    spec::SLOPE,
    text::MSG_SLOPE,
    Control::Steps { values: &SLOPES, format: StepFormat::Slope },
    Preset::Whole(24),
);
/// Only the Ladder gives back the bass its Resonance thins: by default most of it, so that a resonant bass keeps its
/// weight, a little of the circuit's own thinning still heard.
pub static BASS_COMPENSATION: Setting =
    Setting::percent(spec::BASS_COMPENSATION, text::MSG_BASS_COMPENSATION, 80);
/// The slopes a Ladder may take, in decibels an octave.
const SLOPES: [i64; 4] = [6, 12, 18, 24];

pub static LADDER: Part = Part {
    name: spec::LADDER,
    shown_name: text::MSG_LADDER_NAME,
    settings: &[&CUTOFF, &RESONANCE, &SLOPE, &ENV_AMOUNT, &KEY_TRACK, &DRIVE, &BASS_COMPENSATION],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
