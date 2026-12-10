// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A whole number between two limits.

use crate::data::Data;
use crate::editing::allowed::Allowed;
use crate::editing::control::Control;
use crate::editing::kind::Kind;
use crate::editing::kinds::out_of_range;
use crate::editing::plain::{AsPlain, Plain};
use crate::editing::refusal::Refusal;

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

    fn read(&self, data: &Data) -> Option<i64> {
        data.as_i64()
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

    fn checked(&self, name: &str, value: &i64) -> Result<(), Refusal> {
        if (self.lowest..=self.highest).contains(value) {
            return Ok(());
        }
        Err(out_of_range(name, self.lowest, self.highest, *value))
    }

    fn allowed<O>(&self) -> Allowed<O, ()> {
        Allowed::Between(self.lowest, self.highest)
    }

    fn control(&self) -> Control {
        Control::Stepped
    }
}
