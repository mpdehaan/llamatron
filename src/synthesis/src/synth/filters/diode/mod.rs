// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Diode: a ladder of diodes, softer and squelchier, and in its Modded circuit the oscillator moving its cutoff.

mod settings;
mod sound;
pub(crate) mod text;

use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;

pub(crate) use self::settings::DiodeFilter;
pub(crate) use self::sound::*;
use super::{pictures, KEY_TRACK, USUAL_STARTS};
use crate::constants::spec;
use crate::pictures::{MovedBy, PicturePlan};
use crate::synth::circuit::CircuitRevision;
use crate::synth::constants::part_values;
use crate::synth::text as synth_text;
use crate::{declared, Part};

/// How much harder Drive pushes the Diode than the other filters.
const DIODE_PUSH: f64 = 1.5;
/// How far an Env amount below zero closes the Diode, in octaves at full.
const ENV_MOD_DIP: f64 = 0.5;
/// How many octaves Filter FM moves the cutoff at full, by the oscillator at full level.
const FM_OCTAVES: f64 = 2.0;

pub(crate) static CIRCUIT: Setting<ChoiceKind<CircuitRevision>> = Setting::new(
    part_values::CIRCUIT,
    synth_text::MSG_CIRCUIT,
    ChoiceKind::named(text::MSG_CIRCUITS),
)
.defaulting_to(CircuitRevision::Stock);
pub(crate) static FILTER_FM: Setting<WholeKind> =
    declared::percent(spec::FILTER_FM, text::MSG_FILTER_FM, 0);

/// Filter FM moves the cutoff by the sound itself, which a quiet sine does not.
pub(crate) const PICTURES: PicturePlan = PicturePlan::Pictures(&[
    pictures::response(MovedBy::EveryBut(
        const { &[CIRCUIT.id(), FILTER_FM.id(), KEY_TRACK.id(), USUAL_STARTS.drive.id()] },
    )),
    pictures::saw(MovedBy::EveryBut(const { &[KEY_TRACK.id()] })),
]);

pub(crate) static DIODE: Part = Part {
    name: spec::DIODE,
    shown_name: text::MSG_DIODE_NAME,
    offers: super::OFFERS,
    unhooks: &[],
};
