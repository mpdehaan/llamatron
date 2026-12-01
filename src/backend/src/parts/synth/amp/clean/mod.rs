// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Clean amp: a perfect VCA, its Character gently rounding off its loudest moments. Its settings are its own
//! circuit's, set only in the file.

use llamatron_names::spec;

use super::{texts, RESPONSE};
use crate::parts::{Layout, Offers, Part, Setting};

pub static AMP_CHARACTER: Setting =
    Setting::percent(spec::AMP_CHARACTER, texts::MSG_AMP_CHARACTER, 0);

pub static CLEAN: Part = Part {
    name: spec::CLEAN,
    shown_name: texts::MSG_CLEAN_NAME,
    settings: &[&RESPONSE, &AMP_CHARACTER],
    layout: Layout::Items(&[]),
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
