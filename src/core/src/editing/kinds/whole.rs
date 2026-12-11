// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A whole number between two limits.

use crate::data::Data;
use crate::editing::allowed::KindValues;
use crate::editing::control::ControlKind;
use crate::editing::kind::ValueKind;
use crate::editing::kinds::out_of_range;
use crate::editing::plain::{AsPlain, PlainValue};
use crate::editing::refusal::RefusalWithNearest;
use crate::editing::setting_declaration::Wording;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WholeKind {
    lowest: i64,
    highest: i64,
}

impl WholeKind {
    pub const fn between(lowest: i64, highest: i64) -> WholeKind {
        WholeKind { lowest, highest }
    }
}

impl ValueKind for WholeKind {
    type Value = i64;
    type Default = i64;

    fn default_value(&self, default: i64) -> i64 {
        default
    }

    fn kind_default(&self) -> i64 {
        0
    }

    fn taken(&self, wording: &Wording, data: &Data) -> Result<i64, RefusalWithNearest> {
        let bounds = (self.lowest, self.highest);
        let fits = data.as_i64().filter(|value| (self.lowest..=self.highest).contains(value));
        fits.ok_or_else(|| out_of_range(wording, data, bounds))
    }

    fn written(&self, value: &i64) -> Data {
        Data::whole(*value)
    }

    fn to_plain(&self, value: &i64) -> PlainValue {
        value.to_plain()
    }

    fn value_of(&self, plain: &PlainValue) -> Option<i64> {
        i64::from_plain(plain)
    }

    fn offered(&self) -> KindValues {
        KindValues::Between(self.lowest, self.highest)
    }

    fn control(&self) -> ControlKind {
        ControlKind::Stepped
    }
}
