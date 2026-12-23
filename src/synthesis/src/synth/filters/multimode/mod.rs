// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Multimode: one filter as a low-pass, a band-pass, a high-pass or a notch.

mod settings;
mod sound;
pub(crate) mod text;

use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::setting::Setting;

pub(crate) use self::settings::MultimodeFilter;
pub(crate) use self::sound::*;
use super::{pictures, FilterMode, ENV_AMOUNT, KEY_TRACK, USUAL_STARTS};
use crate::constants::spec;
use crate::pictures::{MovedBy, PicturePlan};
use crate::synth::text as synth_text;
use crate::Part;

pub(crate) static MODE: Setting<ChoiceKind<FilterMode>> =
    Setting::new(spec::MODE, synth_text::MSG_MODE, ChoiceKind::named(text::MSG_MULTIMODE_MODES))
        .defaulting_to(FilterMode::Low);

pub(crate) const PICTURES: PicturePlan = PicturePlan::Pictures(&[
    pictures::response(MovedBy::EveryBut(const { &[KEY_TRACK.id(), USUAL_STARTS.drive.id()] })),
    pictures::saw(MovedBy::EveryBut(const { &[ENV_AMOUNT.id(), KEY_TRACK.id()] })),
]);

pub(crate) static MULTIMODE: Part = Part {
    name: spec::MULTIMODE,
    shown_name: text::MSG_MULTIMODE_NAME,
    offers: super::OFFERS,
    unhooks: &[],
};
