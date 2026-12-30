// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Detune and Fine of a type of one oscillator, such as the SID's, which move the voice's notes: declared once for
//! every type that has them, which each lists last, in this order. Their limits and units are held here once, for them
//! and for Basic's oscillators, which label theirs by their number.

use llamatron_core::editing::described::{HasSettings, ObjectSetting};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;

use super::text;
use crate::constants::spec;
use crate::dsp::TENTHS_A_CENT;
use crate::{declared, Unit};

/// How far the Detune reaches either way, in cents, and the Fine, in tenths of a cent.
const MOST_DETUNE_CENTS: i64 = 100;
const MOST_FINE_TENTHS: i64 = 100;

pub(crate) static DETUNE: Setting<WholeKind> = detune(text::MSG_DETUNE);
pub(crate) static FINE: Setting<WholeKind> = fine(text::MSG_FINE);

/// A Detune under a label, in cents, reaching a semitone either way.
pub(crate) const fn detune(label: &'static str) -> Setting<WholeKind> {
    declared::bounded(
        spec::DETUNE,
        label,
        (-MOST_DETUNE_CENTS, MOST_DETUNE_CENTS),
        text::MSG_DETUNE_UNIT,
    )
}

/// A Fine under a label, in tenths of a cent, reaching ten cents either way.
pub(crate) const fn fine(label: &'static str) -> Setting<WholeKind> {
    declared::gauge(spec::FINE, label, (-MOST_FINE_TENTHS, MOST_FINE_TENTHS), Unit::TenthCents)
}

/// The Detune's entry and the Fine's, in that order.
pub(crate) fn entries<O: HasSettings>() -> Vec<ObjectSetting<O>> {
    vec![ObjectSetting::of(&DETUNE), ObjectSetting::of(&FINE)]
}

/// How far a type's Detune with its Fine moves the notes, in cents.
pub(crate) fn cents(oscillators: &impl HasSettings) -> f64 {
    cents_of(oscillators.get(&DETUNE), oscillators.get(&FINE))
}

/// How far a Detune in cents with a Fine in tenths of a cent moves the notes, in cents.
pub(crate) fn cents_of(detune: i64, fine: i64) -> f64 {
    detune as f64 + fine_cents(fine)
}

/// How far a Fine in tenths of a cent moves the notes, in cents.
pub(crate) fn fine_cents(fine: i64) -> f64 {
    fine as f64 / TENTHS_A_CENT
}
