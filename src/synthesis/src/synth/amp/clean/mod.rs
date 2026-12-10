// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Clean amp: a perfect VCA, its Character gently rounding off its loudest moments. Its settings are its own
//! circuit's, set only in the file.

mod settings;

pub use self::settings::CleanAmp;
use super::{text, RESPONSE};
use crate::constants::spec;
use crate::{Layout, Offers, Part, Setting};

pub static AMP_CHARACTER: Setting =
    Setting::percent(spec::AMP_CHARACTER, text::MSG_AMP_CHARACTER, 0);

pub static CLEAN: Part = Part {
    name: spec::CLEAN,
    shown_name: text::MSG_CLEAN_NAME,
    settings: &[&RESPONSE, &AMP_CHARACTER],
    layout: Layout::Items(&[]),
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
