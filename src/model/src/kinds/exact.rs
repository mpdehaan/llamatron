// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An exact number between two whole limits, written like 2 or 1/8, such as a scene's tempo as a percentage of its
//! song's.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::KindValues;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::plain::{AsPlain, PlainValue};
use llamatron_core::editing::refusal::{Refusal, RefusalWithNearest};
use llamatron_core::editing::setting_declaration::Wording;
use llamatron_math::rational::Rational;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named, TemplateValue};

use super::refused_by;
use crate::schema::validation::{fraction_data, number};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExactKind {
    lowest: i64,
    highest: i64,
}

impl ExactKind {
    pub const fn between(lowest: i64, highest: i64) -> ExactKind {
        ExactKind { lowest, highest }
    }
}

impl ValueKind for ExactKind {
    type Value = Rational;
    type Default = i64;

    fn default_value(&self, default: i64) -> Rational {
        Rational::whole(default.into())
    }

    fn kind_default(&self) -> Rational {
        Rational::ZERO
    }

    /// A number within the limits; a number past them is refused with the limit it passed nearest, anything that is no
    /// number in the number's own words.
    fn taken(&self, wording: &Wording, data: &Data) -> Result<Rational, RefusalWithNearest> {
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
            (fill::VALUE, TemplateValue::from(data)),
        ];
        let refusal = Refusal::new(named(wording.text_or(errors::ERR_BAD_NUMBER), &words));
        Err(RefusalWithNearest {
            refusal,
            nearest: Some(fraction_data(found.clamp(lowest, highest))),
        })
    }

    fn written(&self, value: &Rational) -> Data {
        Data::exact(*value)
    }

    fn to_plain(&self, value: &Rational) -> PlainValue {
        value.to_plain()
    }

    fn value_of(&self, plain: &PlainValue) -> Option<Rational> {
        Rational::from_plain(plain)
    }

    fn offered(&self) -> KindValues {
        KindValues::Between(self.lowest, self.highest)
    }

    fn control(&self) -> ControlKind {
        ControlKind::Stepped
    }
}
