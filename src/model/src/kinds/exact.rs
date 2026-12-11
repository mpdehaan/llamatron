// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An exact number between two whole limits, written like 2 or 1/8, such as a scene's tempo as a percentage of its
//! song's.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::Offered;
use llamatron_core::editing::control::Control;
use llamatron_core::editing::kind::Kind;
use llamatron_core::editing::plain::{AsPlain, Plain};
use llamatron_core::editing::refusal::{Refusal, Refused};
use llamatron_core::editing::setting_declaration::Wording;
use llamatron_math::rational::Rational;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named, Value};

use super::refused_by;
use crate::schema::validation::{fraction_data, number};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Exact {
    lowest: i64,
    highest: i64,
}

impl Exact {
    pub const fn between(lowest: i64, highest: i64) -> Exact {
        Exact { lowest, highest }
    }
}

impl Kind for Exact {
    type Value = Rational;
    type Start = i64;

    fn started(&self, start: i64) -> Rational {
        Rational::whole(start.into())
    }

    fn unset(&self) -> Rational {
        Rational::ZERO
    }

    /// A number within the limits; a number past them is refused with the limit it passed nearest, anything that is no
    /// number in the number's own words.
    fn taken(&self, wording: &Wording, data: &Data) -> Result<Rational, Refused> {
        let found = number(data).map_err(refused_by)?;
        let (lowest, highest) =
            (Rational::whole(self.lowest.into()), Rational::whole(self.highest.into()));
        if (lowest..=highest).contains(&found) {
            return Ok(found);
        }
        let words = [
            (fill::NAME, wording.name.into()),
            (fill::LOWEST, self.lowest.into()),
            (fill::HIGHEST, self.highest.into()),
            (fill::VALUE, Value::from(data)),
        ];
        let refusal = Refusal::new(named(wording.text_or(errors::ERR_BAD_NUMBER), &words));
        Err(Refused { refusal, nearest: Some(fraction_data(found.clamp(lowest, highest))) })
    }

    fn written(&self, value: &Rational) -> Data {
        Data::exact(*value)
    }

    fn to_plain(&self, value: &Rational) -> Plain {
        value.to_plain()
    }

    fn value_of(&self, plain: &Plain) -> Option<Rational> {
        Rational::from_plain(plain)
    }

    fn offered(&self) -> Offered {
        Offered::Between(self.lowest, self.highest)
    }

    fn control(&self) -> Control {
        Control::Stepped
    }
}
