// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The OTA amp: the chip VCA of the polysynths and modulars, opening exponentially and saturating rounder. Its
//! settings are its own circuit's, set only in the file.

use llamatron_names::spec;

use super::texts;
use super::{DRIVE, RESPONSE};
use crate::parts::{Layout, Offers, Part, Preset};

pub static OTA: Part = Part {
    name: spec::OTA_VCA,
    shown_name: texts::MSG_OTA_NAME,
    settings: &[&RESPONSE, &DRIVE],
    layout: Layout::Items(&[]),
    starts_on: &[
        (spec::RESPONSE, Preset::Whole(60)),
        (spec::DRIVE, Preset::Whole(10)),
    ],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
