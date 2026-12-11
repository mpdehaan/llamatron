// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A whole number between two limits.

use crate::data::Data;
use crate::editing::allowed::Offered;
use crate::editing::control::Control;
use crate::editing::kind::Kind;
use crate::editing::kinds::out_of_range;
use crate::editing::plain::{AsPlain, Plain};
use crate::editing::refusal::Refused;
use crate::editing::setting_declaration::Wording;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Whole {
    lowest: i64,
    highest: i64,
}

impl Whole {
    pub const fn between(lowest: i64, highest: i64) -> Whole {
        Whole { lowest, highest }
    }
}

impl Kind for Whole {
    type Value = i64;
    type Start = i64;

    fn started(&self, start: i64) -> i64 {
        start
    }

    fn unset(&self) -> i64 {
        0
    }

    fn taken(&self, wording: &Wording, data: &Data) -> Result<i64, Refused> {
        let bounds = (self.lowest, self.highest);
        let fits = data.as_i64().filter(|value| (self.lowest..=self.highest).contains(value));
        fits.ok_or_else(|| out_of_range(wording, data, bounds))
    }

    fn written(&self, value: &i64) -> Data {
        Data::whole(*value)
    }

    fn to_plain(&self, value: &i64) -> Plain {
        value.to_plain()
    }

    fn value_of(&self, plain: &Plain) -> Option<i64> {
        i64::from_plain(plain)
    }

    fn offered(&self) -> Offered {
        Offered::Between(self.lowest, self.highest)
    }

    fn control(&self) -> Control {
        Control::Stepped
    }
}
