// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One of a list of whole numbers, each shown by a text of its own, such as a sample rate.

use crate::data::Data;
use crate::editing::allowed::{KindValues, LabeledChoice};
use crate::editing::control::ControlKind;
use crate::editing::kind::ValueKind;
use crate::editing::kinds::not_a_choice;
use crate::editing::plain::{AsPlain, PlainValue};
use crate::editing::setting::Wording;
use crate::editing::value_error::NearestValueError;

#[derive(Clone, Copy, Debug)]
pub struct ListedNumberKind {
    values: &'static [i64],
    shown: fn(i64) -> String,
}

impl ListedNumberKind {
    pub const fn shown_by(values: &'static [i64], shown: fn(i64) -> String) -> ListedNumberKind {
        ListedNumberKind { values, shown }
    }
}

impl ValueKind for ListedNumberKind {
    type Value = i64;
    type Default = i64;

    fn default_value(&self, default: i64) -> i64 {
        default
    }

    fn kind_default(&self) -> i64 {
        self.values.first().copied().unwrap_or_default()
    }

    fn taken(&self, wording: &Wording, data: &Data) -> Result<i64, NearestValueError> {
        let found = data.as_i64().filter(|value| self.values.contains(value));
        let written = || self.values.iter().map(i64::to_string).collect::<Vec<_>>();
        found.ok_or_else(|| not_a_choice(wording, &written(), data))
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
        let offered = self
            .values
            .iter()
            .map(|number| LabeledChoice::of(number.to_plain(), (self.shown)(*number)));
        KindValues::Listed(offered.collect())
    }

    fn control(&self) -> ControlKind {
        ControlKind::Chosen
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATES: [i64; 2] = [0, 8000];
    const OFF_SHOWN: &str = "Off";

    /// A rate shown by its digits, but none shown by a word.
    fn rate_shown(rate: i64) -> String {
        if rate == 0 {
            OFF_SHOWN.to_string()
        } else {
            rate.to_string()
        }
    }

    #[test]
    fn a_listed_number_offers_each_value_shown_by_its_text_and_refuses_any_other() {
        let listed = ListedNumberKind::shown_by(&RATES, rate_shown);
        let KindValues::Listed(offered) = listed.offered() else {
            panic!("a listed number offers a list");
        };
        let shown: Vec<String> = offered.into_iter().map(|choice| choice.label).collect();
        assert_eq!(shown, [OFF_SHOWN.to_string(), RATES[1].to_string()]);
        let wording = Wording { name: OFF_SHOWN, text: None };
        assert!(listed.taken(&wording, &Data::whole(RATES[1])).is_ok());
        assert!(listed.taken(&wording, &Data::whole(RATES[1] + 1)).is_err());
        assert_eq!(listed.kind_default(), RATES[0]);
    }
}
