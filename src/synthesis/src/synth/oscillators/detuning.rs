// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Detune and Fine of a type of one oscillator, such as the SID's, which move the voice's notes: declared once for
//! every type that has them, which each lists last, in this order.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasSettings, ObjectSetting};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::row::SettingRow;
use llamatron_core::editing::setting_declaration::SettingDeclaration;

use super::text;
use crate::constants::spec;
use crate::dsp::TENTHS_A_CENT;
use crate::settings::{Whole, Written};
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

/// A type's Detune in cents and its Fine in tenths of a cent, as a type on its description holds them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DetuneAndFine {
    detune: Whole,
    fine: Whole,
}

impl DetuneAndFine {
    pub fn read(data: &Data) -> DetuneAndFine {
        DetuneAndFine {
            detune: Whole::read(&super::DETUNE, data),
            fine: Whole::read(&super::FINE, data),
        }
    }

    pub fn detune(&self) -> i64 {
        self.detune.played()
    }

    pub fn set_detune(&mut self, cents: Option<i64>) -> Result<(), Refusal> {
        self.detune.set(cents)
    }

    pub fn fine(&self) -> i64 {
        self.fine.played()
    }

    pub fn set_fine(&mut self, tenths: Option<i64>) -> Result<(), Refusal> {
        self.fine.set(tenths)
    }

    /// How far the Detune with its Fine moves the notes, in cents.
    pub fn cents(&self) -> f64 {
        self.detune() as f64 + self.fine() as f64 / TENTHS_A_CENT
    }

    pub fn write(&self, written: &mut Written) {
        self.detune.write(written);
        self.fine.write(written);
    }

    /// The Detune's row and the Fine's, reaching them in the object through `get` and `get_mut`.
    pub fn rows<O: 'static>(
        &self,
        get: fn(&O) -> &DetuneAndFine,
        get_mut: fn(&mut O) -> &mut DetuneAndFine,
    ) -> Vec<SettingRow<O, ()>> {
        vec![
            self.detune.row(
                move |object| &get(object).detune,
                move |object, cents| get_mut(object).set_detune(cents),
            ),
            self.fine.row(
                move |object| &get(object).fine,
                move |object, tenths| get_mut(object).set_fine(tenths),
            ),
        ]
    }
}
