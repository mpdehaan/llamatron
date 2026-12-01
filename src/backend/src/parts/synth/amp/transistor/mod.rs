// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Transistor amp: the classic monosynths' discrete VCA, warming its loudest notes and leaking a little when
//! shut. Its settings are its own circuit's, set only in the file.

use llamatron_names::spec;

use super::{texts, DRIVE, RESPONSE};
use crate::parts::{Layout, Offers, Part, Preset, Setting};

pub static BLEED: Setting = Setting::percent(spec::BLEED, texts::MSG_BLEED, 5);

pub static TRANSISTOR: Part = Part {
    name: spec::TRANSISTOR,
    shown_name: texts::MSG_TRANSISTOR_NAME,
    settings: &[&RESPONSE, &DRIVE, &BLEED],
    layout: Layout::Items(&[]),
    starts_on: &[(spec::RESPONSE, Preset::Whole(30))],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
