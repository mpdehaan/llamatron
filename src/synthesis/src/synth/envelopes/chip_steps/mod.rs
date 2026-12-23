// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The handheld chip's envelope: sixteen steps of level, stepping up or down at its pace, or held.

mod settings;
mod sound;
pub(crate) mod text;

use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::format::Format;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_strings::marks;
use llamatron_strings::text::fill;

pub(crate) use self::settings::{ChipStepDirection, ChipStepsEnvelope};
pub(crate) use self::sound::*;
use super::pictures;
use crate::constants::spec;
use crate::pictures::{MovedBy, PicturePlan};
use crate::{declared, Part};

/// The Chip steps' loudest level, where it starts, and its slowest pace, at whose zero it holds its level.
const LOUDEST_LEVEL: i64 = 15;
const SLOWEST_PACE: i64 = 7;

pub(crate) static START_LEVEL: Setting<WholeKind> = declared::bounded(
    spec::START_LEVEL,
    text::MSG_START_LEVEL,
    (0, LOUDEST_LEVEL),
    marks::MSG_LEVEL_SHOWN,
)
.defaulting_to(LOUDEST_LEVEL);
pub(crate) static LEVEL_PACE: Setting<WholeKind> =
    Setting::new(spec::LEVEL_PACE, text::MSG_LEVEL_PACE, WholeKind::between(0, SLOWEST_PACE))
        .drawn(ControlKind::GAUGE)
        .formatted_as(
            Format::filled(marks::MSG_PACE_SHOWN, fill::NUMBER).with_zero(Some(spec::HELD)),
        );
pub(crate) static LEVEL_DIRECTION: Setting<ChoiceKind<ChipStepDirection>> = Setting::new(
    spec::LEVEL_DIRECTION,
    text::MSG_LEVEL_DIRECTION,
    ChoiceKind::named(text::MSG_CHIP_STEPS_LEVEL_DIRECTION_NAMES),
)
.defaulting_to(ChipStepDirection::Down);

pub(crate) const PICTURES: PicturePlan = PicturePlan::Pictures(&[pictures::note(MovedBy::Every)]);

pub(crate) static CHIP_STEPS: Part = Part {
    name: spec::CHIP_STEPS,
    shown_name: text::MSG_CHIP_STEPS_NAME,
    offers: super::OFFERS,
    unhooks: &[],
};
