// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The volume envelope of the old sound chips: sixteen steps of level, up or down over its length, once or again and
//! again, or held at full.

mod settings;
mod sound;
pub(crate) mod text;

use llamatron_core::editing::control::{ControlKind, Gauge, Growth, Strides};
use llamatron_core::editing::format::{Format, Readout};
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_strings::synths;
use llamatron_strings::text::fill;

pub(crate) use self::settings::{ChipStepDirection, ChipStepsEnvelope};
pub(crate) use self::sound::*;
use super::pictures;
use crate::constants::spec;
use crate::pictures::{MovedBy, PicturePlan};
use crate::Part;

/// A length is in 64ths of a second, the handheld chip's clock, and 0 is held. The shortest is the home console's and
/// the longest the handheld's.
const LENGTHS_A_SECOND: i64 = 64;
const SHORTEST_LENGTH: i64 = 4;
const LONGEST_LENGTH: i64 = 105;
/// A step up from held goes to the shortest length.
const LENGTH_STRIDES: Strides =
    Strides { bounds: &[(SHORTEST_LENGTH, SHORTEST_LENGTH)], longest: 1 };

pub(crate) static LENGTH: Setting<WholeKind> =
    Setting::new(spec::LENGTH, text::MSG_LENGTH, WholeKind::between(0, LONGEST_LENGTH))
        .drawn(ControlKind::Gauge(Gauge { growth: Growth::Logarithmic, strides: LENGTH_STRIDES }))
        .formatted_as(
            Format::filled(synths::MSG_HUNDREDTH_SECONDS_SHOWN, fill::NUMBER)
                .read_as(Readout::Decimal)
                .with_zero(Some(text::MSG_HELD)),
        );
pub(crate) static LEVEL_DIRECTION: Setting<ChoiceKind<ChipStepDirection>> = Setting::new(
    spec::LEVEL_DIRECTION,
    text::MSG_LEVEL_DIRECTION,
    ChoiceKind::named(text::MSG_CHIP_STEPS_LEVEL_DIRECTION_NAMES),
)
.defaulting_to(ChipStepDirection::Down);
pub(crate) static LOOP: Setting<FlagKind> = Setting::new(spec::LOOP, text::MSG_LOOP, FlagKind);

pub(crate) const PICTURES: PicturePlan = PicturePlan::Pictures(&[pictures::note(MovedBy::Every)]);

pub(crate) static CHIP_STEPS: Part = Part {
    name: spec::CHIP_STEPS,
    shown_name: text::MSG_CHIP_STEPS_NAME,
    offers: super::OFFERS,
    unhooks: &[],
};
