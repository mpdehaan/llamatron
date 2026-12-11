// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Detune and Fine of a type of one oscillator, such as the SID's, which move the voice's notes: written once for
//! every type that has them.

use llamatron_core::data::Data;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::row::SettingRow;

use super::{DETUNE, FINE};
use crate::dsp::TENTHS_A_CENT;
use crate::settings::{Whole, Written};

/// A type's Detune in cents and its Fine in tenths of a cent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DetuneAndFine {
    detune: Whole,
    fine: Whole,
}

impl DetuneAndFine {
    pub fn read(data: &Data) -> DetuneAndFine {
        DetuneAndFine { detune: Whole::read(&DETUNE, data), fine: Whole::read(&FINE, data) }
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
