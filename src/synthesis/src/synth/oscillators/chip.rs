// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The choices the handheld chip's voice and the console chip's voice share: a pulse's duty, the noise's length, and
//! which way the sweep moves the pitch; and the Duty and the Noise both chips' voices hold.

use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::listed_number::ListedNumberKind;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::Rational;
use llamatron_strings::shown;

use super::text;
use crate::constants::{file_format, spec};
use crate::FULL_PERCENT;

/// The share of each cycle a pulse may be high, in percent, and the share it starts at.
pub(crate) const DUTIES: [Rational; 4] = [
    Rational::from_lowest_terms(25, 2),
    Rational::whole(25),
    Rational::whole(50),
    Rational::whole(75),
];
const STARTING_DUTY: Rational = Rational::whole(25);
pub(crate) static DUTY: Setting<ListedNumberKind<Rational>> =
    Setting::new(spec::DUTY, text::MSG_DUTY, ListedNumberKind::shown_by(&DUTIES, shown::percent))
        .defaulting_to(STARTING_DUTY);
pub(crate) static NOISE: Setting<ChoiceKind<NoiseLength>> =
    Setting::new(spec::NOISE, text::MSG_NOISE, ChoiceKind::named(text::MSG_NOISE_NAMES))
        .defaulting_to(NoiseLength::Long);

/// The share of each cycle a pulse is high at a duty in percent, from none to all.
pub(crate) fn duty_share(duty: Rational) -> f64 {
    duty.to_float() / FULL_PERCENT as f64
}

/// The one of a chip's clocks nearest a wanted one by ratio, from its clocks slowest first.
pub(crate) fn nearest_clock(clocks: &[f64], wanted: f64) -> f64 {
    let faster = clocks.partition_point(|clock| *clock < wanted).min(clocks.len() - 1);
    let (above, below) = (clocks[faster], clocks[faster.saturating_sub(1)]);
    if wanted * wanted < above * below {
        below
    } else {
        above
    }
}

/// How long the noise's shift register runs before it repeats: long, a hiss, or short, a metallic buzz.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NoiseLength {
    Long,
    Short,
}

impl ClosedSet for NoiseLength {
    const ALL: &'static [NoiseLength] = &[NoiseLength::Long, NoiseLength::Short];
    const WORDS: &'static [&'static str] = &[spec::LONG, spec::SHORT];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// Which way a sweep moves the pitch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SweepDirection {
    Down,
    Up,
}

impl ClosedSet for SweepDirection {
    const ALL: &'static [SweepDirection] = &[SweepDirection::Down, SweepDirection::Up];
    const WORDS: &'static [&'static str] =
        &[file_format::ChipDirection::DOWN, file_format::ChipDirection::UP];
    const ORDER: PickerOrder = PickerOrder::ByName;
}
