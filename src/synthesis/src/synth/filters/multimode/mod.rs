// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Multimode: one filter as a low-pass, a band-pass, a high-pass or a notch.

mod settings;
mod sound;

use llamatron_core::editing::key::Key;
use llamatron_core::editing::kinds::choice::Choice;

pub use self::settings::MultimodeFilter;
pub use self::sound::*;
use super::{text, FilterMode};
use crate::constants::spec;
use crate::{Layout, Offers, Part};

pub static MODE: Key<Choice<FilterMode>> =
    Key::new(spec::MODE, text::MSG_MODE, Choice::named(text::MSG_MULTIMODE_MODES))
        .starting(FilterMode::Low);

pub static MULTIMODE: Part = Part {
    name: spec::MULTIMODE,
    shown_name: text::MSG_MULTIMODE_NAME,
    settings: &[],
    layout: Layout::Object,
    starts_on: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
