// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Tilt EQ: one knob that tips the whole spectrum around a pivot, lifting the treble and lowering the bass by as
//! much, or the other way round, with no character of its own.

pub mod names;
mod sound;
#[cfg(test)]
mod tests;
pub mod texts;

use llamatron_names::spec;

pub use self::sound::*;
use crate::effects::frequency_steps::FrequencySteps;
use crate::{Control, Layout, Offers, Part, Preset, Setting};

/// How far Tilt tips either end, in decibels, and how many of its steps make a decibel.
const MOST_DECIBELS: i64 = 6;
const STEPS_A_DECIBEL: i64 = 2;

/// The Pivot's steps, 1 kHz by default.
const PIVOT_STEPS: FrequencySteps =
    FrequencySteps { hertz: &[250, 500, 1_000, 2_000], start: 1_000 };

pub static TILT: Setting = Setting {
    shown: Some(texts::MSG_TILT_SHOWN),
    ..Setting::new(
        names::TILT,
        texts::MSG_TILT_LABEL,
        Control::Shelf { most: MOST_DECIBELS, steps_a_decibel: STEPS_A_DECIBEL },
        Preset::Whole(0),
    )
};
pub static PIVOT: Setting = Setting {
    shown: Some(texts::MSG_PIVOT_SHOWN),
    ..Setting::new(
        names::PIVOT,
        texts::MSG_PIVOT_LABEL,
        PIVOT_STEPS.control(),
        Preset::Whole(PIVOT_STEPS.start),
    )
};

pub static TILT_EQ: Part = Part {
    name: names::NAME,
    shown_name: texts::MSG_NAME_SHOWN,
    settings: &[&TILT, &PIVOT],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: Offers { sources: &[], destinations: &[spec::BLOCK_TILT, spec::BLOCK_PIVOT] },
    unhooks: &[],
};
