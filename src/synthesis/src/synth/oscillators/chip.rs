// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The choices the handheld chip's voice and the console chip's voice share: a pulse's duty, the noise's length, and
//! which way the sweep moves the pitch; and the Duty and the Noise both chips' voices hold.

use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::word::ClosedSet;

use super::text;
use crate::constants::{file_format, spec};

pub(crate) static DUTY: Setting<ChoiceKind<Duty>> =
    Setting::new(spec::DUTY, text::MSG_DUTY, ChoiceKind::named(text::MSG_DUTY_NAMES))
        .defaulting_to(Duty::Quarter);
pub(crate) static NOISE: Setting<ChoiceKind<NoiseLength>> =
    Setting::new(spec::NOISE, text::MSG_NOISE, ChoiceKind::named(text::MSG_NOISE_NAMES))
        .defaulting_to(NoiseLength::Long);

/// The share of each cycle a pulse is high.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Duty {
    Eighth,
    Quarter,
    Half,
    ThreeQuarters,
}

impl ClosedSet for Duty {
    const ALL: &'static [Duty] = &[Duty::Eighth, Duty::Quarter, Duty::Half, Duty::ThreeQuarters];
    const WORDS: &'static [&'static str] = &[
        file_format::DutyWords::EIGHTH,
        file_format::DutyWords::QUARTER,
        file_format::DutyWords::HALF,
        file_format::DutyWords::THREE_QUARTERS,
    ];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// The share of each cycle the pulse is high at each duty, in the duties' order.
const DUTY_SHARES: [f64; 4] = [0.125, 0.25, 0.5, 0.75];

impl Duty {
    /// The share of each cycle the pulse is high.
    pub(crate) fn share(self) -> f64 {
        DUTY_SHARES[self.index()]
    }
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
