// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The OTA amp: the chip VCA of the polysynths and modulars, opening exponentially and saturating rounder. Its
//! settings are its own circuit's, set only in the file.

use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;

use super::text;
use crate::constants::spec;
use crate::{declared, Layout, MatrixOffers, Part};

/// Where this circuit's Response, from linear to exponential, and its Drive start, in percent.
const STARTING_RESPONSE: i64 = 60;
const STARTING_DRIVE: i64 = 10;

pub static RESPONSE: SettingDeclaration<WholeKind> =
    declared::percent(spec::RESPONSE, text::MSG_RESPONSE, STARTING_RESPONSE);
pub static DRIVE: SettingDeclaration<WholeKind> =
    declared::percent(spec::DRIVE, text::MSG_DRIVE, STARTING_DRIVE);

pub static OTA: Part = Part {
    name: spec::OTA_VCA,
    shown_name: text::MSG_OTA_NAME,
    settings: &[],
    layout: Layout::Object,
    starts_on: &[],
    offers: MatrixOffers::NOTHING,
    unhooks: &[],
};
