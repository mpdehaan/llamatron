// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Ladder: four poles of transistors, its slope from 6 to 24 dB, giving back the bass its Resonance thins.

mod settings;
mod sound;
pub(crate) mod text;

use llamatron_core::editing::kinds::listed_number::ListedNumberKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_strings::shown;

pub(crate) use self::settings::LadderFilter;
pub(crate) use self::sound::*;
use super::{pictures, ENV_AMOUNT, KEY_TRACK, USUAL_STARTS};
use crate::constants::spec;
use crate::pictures::{MovedBy, PicturePlan};
use crate::{declared, Part};

/// The slopes a Ladder may take, in decibels an octave, and the one it starts on.
const SLOPES: [i64; 4] = [6, 12, 18, 24];
const STARTING_SLOPE: i64 = 24;
/// Only the Ladder gives back the bass its Resonance thins: by default most of it, so that a resonant bass keeps its
/// weight, a little of the circuit's own thinning still heard.
const STARTING_BASS_COMPENSATION: i64 = 80;

/// The Slope sets how many of its poles it runs, 6 dB a pole.
pub(crate) static SLOPE: Setting<ListedNumberKind> =
    declared::steps(spec::SLOPE, text::MSG_SLOPE, &SLOPES, shown::slope)
        .defaulting_to(STARTING_SLOPE);
pub(crate) static BASS_COMPENSATION: Setting<WholeKind> = declared::percent(
    spec::BASS_COMPENSATION,
    text::MSG_BASS_COMPENSATION,
    STARTING_BASS_COMPENSATION,
);

pub(crate) const PICTURES: PicturePlan = PicturePlan::Pictures(&[
    pictures::response(MovedBy::EveryBut(const { &[KEY_TRACK.id(), USUAL_STARTS.drive.id()] })),
    pictures::saw(MovedBy::EveryBut(const { &[ENV_AMOUNT.id(), KEY_TRACK.id()] })),
]);

pub static LADDER: Part = Part {
    name: spec::LADDER,
    shown_name: text::MSG_LADDER_NAME,
    offers: super::OFFERS,
    unhooks: &[],
};
