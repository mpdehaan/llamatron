// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Clean amp: a perfect VCA, its Character gently rounding off its loudest moments. Its settings are its own
//! circuit's, set only in the file.

use llamatron_names::spec;

use super::texts;
use super::RESPONSE;
use crate::parts::{Control, Layout, Offers, Part, Preset, Read, Setting, Unit};

pub static AMP_CHARACTER: Setting = Setting {
    key: spec::AMP_CHARACTER,
    label: texts::MSG_AMP_CHARACTER,
    shown: None,
    control: Control::Gauge {
        lowest: 0,
        highest: 100,
        unit: Unit::Percent,
    },
    default: Preset::Whole(0),
    read: Read::Fraction,
};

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
