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
use crate::editing::setting::Wording;
use crate::editing::value_error::{NearestValueError, ValueError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WholeKind {
    lowest: i64,
    highest: i64,
}

impl WholeKind {
    pub const fn between(lowest: i64, highest: i64) -> WholeKind {
        WholeKind { lowest, highest }
    }

    /// Its lowest and highest values.
    pub const fn limits(&self) -> (i64, i64) {
        (self.lowest, self.highest)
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

    fn taken(&self, wording: &Wording, data: &Data) -> Result<i64, NearestValueError> {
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

    fn typed(&self, text: &str) -> Result<i64, ValueError> {
        Ok(i64::typed(text)?.clamp(self.lowest, self.highest))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOWEST: i64 = 1;
    const HIGHEST: i64 = 16;
    const COUNT: WholeKind = WholeKind::between(LOWEST, HIGHEST);

    #[test]
    fn a_typed_integer_is_taken_and_one_past_the_limits_takes_the_nearest_limit() {
        let inside = 5;
        assert_eq!(COUNT.typed(&inside.to_string()), Ok(inside));
        assert_eq!(COUNT.typed(&(HIGHEST + 1).to_string()), Ok(HIGHEST));
        assert_eq!(COUNT.typed(&(LOWEST - 1).to_string()), Ok(LOWEST));
    }

    #[test]
    fn typed_text_that_is_no_integer_is_refused() {
        let (word, fraction) = ("five", "5/2");
        assert!(COUNT.typed(word).is_err());
        assert!(COUNT.typed(fraction).is_err());
    }
}
