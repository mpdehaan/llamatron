// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Growl: the two-pole filter whose integrators are starved programmable op-amps, tearing into its slew limit the
//! lower its cutoff, its low-pass or band-pass out, its peak hard or softened, and its two halves as uneven as asked.

pub mod constants;
mod settings;
mod sound;
pub(crate) mod text;

use llamatron_core::editing::kinds::choice::{ChoiceKind, NamedWords};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::word::ClosedSet;

pub(crate) use self::settings::GrowlFilter;
pub(crate) use self::sound::*;
use super::{pictures, FilterMode, StartedSettings, ENV_AMOUNT, KEY_TRACK};
use crate::constants::spec;
use crate::pictures::{MovedBy, PicturePlan};
use crate::synth::text as synth_text;
use crate::{declared, Part};

/// How uneven a Growl starts: the circuit's own spread of offsets and mismatch, as two chips and two resistors give it.
const STARTING_UNEVEN: i64 = 50;
/// Where a Growl starts its Resonance and Drive, in percent: halfway, so that a new Growl already growls.
const STARTING_RESONANCE: i64 = 50;
const STARTING_DRIVE: i64 = 50;
/// The shared Resonance and Drive as a Growl starts them.
pub(crate) static STARTS: StartedSettings =
    StartedSettings::new(STARTING_RESONANCE, STARTING_DRIVE);

/// How a Growl's peak behaves when loud: the plain circuit's, or with the clamping diodes that add damping as the
/// band-pass grows.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum GrowlPeak {
    #[default]
    Hard,
    Soft,
}

impl ClosedSet for GrowlPeak {
    const ALL: &'static [GrowlPeak] = &[GrowlPeak::Hard, GrowlPeak::Soft];
    const WORDS: &'static [&'static str] = &[constants::HARD, constants::SOFT];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// Its Mode, by the Multimode's file key and words, offering the circuit's two outputs.
pub(crate) static MODE: Setting<ChoiceKind<FilterMode, NamedWords>> =
    Setting::new(spec::MODE, synth_text::MSG_MODE, ChoiceKind::only_named(text::MSG_GROWL_MODES))
        .defaulting_to(FilterMode::Low);
pub(crate) static PEAK: Setting<ChoiceKind<GrowlPeak>> =
    Setting::new(constants::PEAK, text::MSG_PEAK, ChoiceKind::named(text::MSG_PEAKS))
        .defaulting_to(GrowlPeak::Hard);
pub(crate) static UNEVEN: Setting<WholeKind> =
    declared::percent(constants::UNEVEN, text::MSG_UNEVEN, STARTING_UNEVEN);

pub(crate) const PICTURES: PicturePlan = PicturePlan::Pictures(&[
    pictures::response(MovedBy::EveryBut(
        const { &[PEAK.id(), KEY_TRACK.id(), STARTS.drive.id()] },
    )),
    pictures::saw(MovedBy::EveryBut(const { &[ENV_AMOUNT.id(), KEY_TRACK.id()] })),
]);

pub(crate) static GROWL: Part = Part {
    name: constants::NAME,
    shown_name: text::MSG_GROWL_NAME,
    offers: super::OFFERS,
    unhooks: &[],
};
