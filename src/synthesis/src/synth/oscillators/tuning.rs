// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Tune and the Fine of an oscillator: their limits, units and short labels, declared once for every type that is
//! tuned by them, and the pair of a type that has one of each.

use llamatron_core::editing::described::{HasSettings, ObjectSetting};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;

use super::text;
use crate::constants::spec;
use crate::dsp::TENTHS_A_CENT;
use crate::{declared, Unit};

/// How far a Tune reaches either way, in cents: two octaves; and a Fine, in tenths of a cent.
const MOST_TUNE_CENTS: i64 = 2400;
const MOST_FINE_TENTHS: i64 = 100;

pub(crate) static TUNE: Setting<WholeKind> = tune(spec::TUNE, text::MSG_TUNE);
pub(crate) static FINE: Setting<WholeKind> = fine(spec::FINE, text::MSG_FINE);

/// A Tune under a key and a label, in cents, reaching two octaves either way.
pub(crate) const fn tune(name: &'static str, label: &'static str) -> Setting<WholeKind> {
    declared::bounded(name, label, (-MOST_TUNE_CENTS, MOST_TUNE_CENTS), text::MSG_TUNE_UNIT)
        .short(text::MSG_TUNE)
}

/// A Fine under a key and a label, in tenths of a cent, reaching ten cents either way.
pub(crate) const fn fine(name: &'static str, label: &'static str) -> Setting<WholeKind> {
    declared::gauge(name, label, (-MOST_FINE_TENTHS, MOST_FINE_TENTHS), Unit::TenthCents)
        .short(text::MSG_FINE)
}

/// The entries of TUNE and FINE, in that order.
pub(crate) fn entries<O: HasSettings>() -> Vec<ObjectSetting<O>> {
    vec![ObjectSetting::of(&TUNE), ObjectSetting::of(&FINE)]
}

/// How far a Tune with its Fine moves the notes of the object that has them, in cents.
pub(crate) fn cents(
    object: &impl HasSettings,
    tune: &Setting<WholeKind>,
    fine: &Setting<WholeKind>,
) -> f64 {
    object.get(tune) as f64 + object.get(fine) as f64 / TENTHS_A_CENT
}
