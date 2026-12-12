// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The OTA amp: the chip VCA of the polysynths and modulars, opening exponentially and saturating rounder. Its
//! settings are its own circuit's, set only in the file.

pub(crate) mod text;

use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;

use crate::constants::spec;
use crate::synth::text as synth_text;
use crate::{declared, MatrixOffers, Part};

/// Where this circuit's Response, from linear to exponential, and its Drive start, in percent.
const STARTING_RESPONSE: i64 = 60;
const STARTING_DRIVE: i64 = 10;

pub(crate) static RESPONSE: SettingDeclaration<WholeKind> =
    declared::percent(spec::RESPONSE, synth_text::MSG_RESPONSE, STARTING_RESPONSE);
pub(crate) static DRIVE: SettingDeclaration<WholeKind> =
    declared::percent(spec::DRIVE, synth_text::MSG_DRIVE, STARTING_DRIVE);

pub(crate) static OTA: Part = Part {
    name: spec::OTA_VCA,
    shown_name: text::MSG_OTA_NAME,
    offers: MatrixOffers::NOTHING,
    unhooks: &[],
};
