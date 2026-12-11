// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Ladder: four poles of transistors, its slope from 6 to 24 dB, giving back the bass its Resonance thins.

mod settings;
mod sound;

use llamatron_core::editing::kinds::step::ListedNumber;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_strings::shown;

pub use self::settings::LadderFilter;
pub use self::sound::*;
use super::text;
use crate::constants::spec;
use crate::{declared, Layout, MatrixOffers, Part};

/// The slopes a Ladder may take, in decibels an octave, and the one it starts on.
const SLOPES: [i64; 4] = [6, 12, 18, 24];
const STARTING_SLOPE: i64 = 24;
/// Only the Ladder gives back the bass its Resonance thins: by default most of it, so that a resonant bass keeps its
/// weight, a little of the circuit's own thinning still heard.
const STARTING_BASS_COMPENSATION: i64 = 80;

/// The Slope sets how many of its poles it runs, 6 dB a pole.
pub static SLOPE: SettingDeclaration<ListedNumber> =
    declared::steps(spec::SLOPE, text::MSG_SLOPE, &SLOPES, shown::slope)
        .defaulting_to(STARTING_SLOPE);
pub static BASS_COMPENSATION: SettingDeclaration<WholeKind> = declared::percent(
    spec::BASS_COMPENSATION,
    text::MSG_BASS_COMPENSATION,
    STARTING_BASS_COMPENSATION,
);

pub static LADDER: Part = Part {
    name: spec::LADDER,
    shown_name: text::MSG_LADDER_NAME,
    settings: &[],
    layout: Layout::Object,
    starts_on: &[],
    offers: MatrixOffers::NOTHING,
    unhooks: &[],
};
