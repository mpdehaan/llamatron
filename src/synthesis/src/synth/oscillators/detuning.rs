// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Detune and Fine of a type of one oscillator, such as the SID's, which move the voice's notes: declared once for
//! every type that has them, which each lists last, in this order.

use llamatron_core::editing::described::{HasSettings, ObjectSetting};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;

use super::text;
use crate::constants::spec;
use crate::dsp::TENTHS_A_CENT;
use crate::{declared, Unit};

/// How far the Detune reaches either way, in cents, and the Fine, in tenths of a cent.
const MOST_DETUNE_CENTS: i64 = 100;
const MOST_FINE_TENTHS: i64 = 100;

pub static DETUNE: SettingDeclaration<WholeKind> = declared::bounded(
    spec::DETUNE,
    text::MSG_DETUNE,
    (-MOST_DETUNE_CENTS, MOST_DETUNE_CENTS),
    text::MSG_DETUNE_UNIT,
);
pub static FINE: SettingDeclaration<WholeKind> = declared::gauge(
    spec::FINE,
    text::MSG_FINE,
    (-MOST_FINE_TENTHS, MOST_FINE_TENTHS),
    Unit::TenthCents,
);

/// The Detune's entry and the Fine's, in that order.
pub fn entries<O: HasSettings>() -> Vec<ObjectSetting<O>> {
    vec![ObjectSetting::of(&DETUNE), ObjectSetting::of(&FINE)]
}

/// How far a type's Detune with its Fine moves the notes, in cents.
pub fn cents(oscillators: &impl HasSettings) -> f64 {
    oscillators.get(&DETUNE) as f64 + oscillators.get(&FINE) as f64 / TENTHS_A_CENT
}
