// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A list of whole numbers, each between two limits, of a set count, such as a drum's knobs, each place of which a page
//! shows as a field of its own, or of a count between two, such as a groove's cells.

use llamatron_strings::errors;
use llamatron_strings::text::fill;

use crate::data::Data;
use crate::editing::allowed::KindValues;
use crate::editing::control::ControlKind;
use crate::editing::kind::ValueKind;
use crate::editing::kinds::kind_error;
use crate::editing::plain::{AsPlain, PlainValue};
use crate::editing::setting::Wording;
use crate::editing::value_error::NearestValueError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WholeListKind {
    fewest: usize,
    most: usize,
    lowest: i64,
    highest: i64,
}

impl WholeListKind {
    pub const fn of(count: usize, lowest: i64, highest: i64) -> WholeListKind {
        WholeListKind { fewest: count, most: count, lowest, highest }
    }

    /// A list of between the fewest and the most numbers, each between two limits.
    pub const fn counted(
        (fewest, most): (usize, usize),
        lowest: i64,
        highest: i64,
    ) -> WholeListKind {
        WholeListKind { fewest, most, lowest, highest }
    }

    /// The numbers some data lists, where it lists as many whole numbers as the kind holds; None otherwise.
    fn numbers(&self, data: &Data) -> Option<Vec<i64>> {
        let numbers: Option<Vec<i64>> = data.as_list()?.iter().map(Data::as_i64).collect();
        numbers.filter(|numbers| (self.fewest..=self.most).contains(&numbers.len()))
    }

    /// The refusal of a value, filled with the kind's counts and limits, and the value nearest it the kind takes.
    fn list_error(
        &self,
        wording: &Wording,
        data: &Data,
        nearest: Option<Data>,
    ) -> NearestValueError {
        let bounds = [
            (fill::LOWEST, self.lowest.into()),
            (fill::HIGHEST, self.highest.into()),
            (fill::FEWEST, self.fewest.into()),
            (fill::MOST, self.most.into()),
        ];
        NearestValueError { nearest, ..kind_error(wording, errors::ERR_BAD_VALUE, data, &bounds) }
    }
}

impl ValueKind for WholeListKind {
    type Value = Vec<i64>;
    type Default = &'static [i64];

    fn default_value(&self, default: &'static [i64]) -> Vec<i64> {
        default.to_vec()
    }

    fn kind_default(&self) -> Vec<i64> {
        vec![self.lowest; self.fewest]
    }

    /// The numbers, where the data lists as many as the kind holds and each is within its limits; a list with one past
    /// them is refused for that one, its nearest the list with each held to its limits.
    fn taken(&self, wording: &Wording, data: &Data) -> Result<Vec<i64>, NearestValueError> {
        let Some(numbers) = self.numbers(data) else {
            return Err(self.list_error(wording, data, None));
        };
        let Some(past) =
            numbers.iter().find(|number| !(self.lowest..=self.highest).contains(number))
        else {
            return Ok(numbers);
        };
        let held =
            numbers.iter().map(|number| Data::whole((*number).clamp(self.lowest, self.highest)));
        Err(self.list_error(wording, &Data::whole(*past), Some(Data::List(held.collect()))))
    }

    fn written(&self, value: &Vec<i64>) -> Data {
        Data::List(value.iter().copied().map(Data::whole).collect())
    }

    fn to_plain(&self, value: &Vec<i64>) -> PlainValue {
        PlainValue::List(value.iter().copied().map(PlainValue::Whole).collect())
    }

    fn value_of(&self, plain: &PlainValue) -> Option<Vec<i64>> {
        match plain {
            PlainValue::List(numbers) => numbers.iter().map(i64::from_plain).collect(),
            _ => None,
        }
    }

    /// What each of its places offers.
    fn offered(&self) -> KindValues {
        KindValues::Between(self.lowest, self.highest)
    }

    fn control(&self) -> ControlKind {
        ControlKind::Stepped
    }
}

/// A list kind each place of which holds a whole number, or nothing, and a page may show as a field of its own.
pub trait NumberList: ValueKind {
    /// The number at a place; None where the place is blank or past the list's end.
    fn number_at(&self, list: &Self::Value, place: usize) -> Option<i64>;

    /// The list with the number at a place, nothing leaving the place blank where the kind has blanks.
    fn put_number(&self, list: &mut Self::Value, place: usize, number: Option<i64>);
}

impl NumberList for WholeListKind {
    fn number_at(&self, list: &Vec<i64>, place: usize) -> Option<i64> {
        list.get(place).copied()
    }

    fn put_number(&self, list: &mut Vec<i64>, place: usize, number: Option<i64>) {
        if let Some(held) = list.get_mut(place) {
            *held = number.unwrap_or_default();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAME: &str = "Levels";
    const LOWEST: i64 = 0;
    const HIGHEST: i64 = 10;
    const KIND: WholeListKind = WholeListKind::of(3, LOWEST, HIGHEST);
    const WORDING: Wording = Wording { name: NAME, text: None };

    fn listed(numbers: &[i64]) -> Data {
        KIND.written(&numbers.to_vec())
    }

    #[test]
    fn a_list_of_its_count_within_its_limits_is_taken_and_any_other_refused() {
        let within = [LOWEST, HIGHEST, LOWEST];
        assert_eq!(KIND.taken(&WORDING, &listed(&within)).ok(), Some(within.to_vec()));
        assert!(KIND.taken(&WORDING, &listed(&[LOWEST, HIGHEST])).is_err(), "a list too short");
        assert!(KIND.taken(&WORDING, &Data::whole(LOWEST)).is_err(), "no list");
    }

    #[test]
    fn a_lists_plain_value_is_its_numbers_and_stores_them_as_numbers() {
        let numbers = vec![LOWEST, HIGHEST, LOWEST];
        let plain = KIND.to_plain(&numbers);
        let each = numbers.iter().copied().map(PlainValue::Whole).collect();
        assert_eq!(plain, PlainValue::List(each));
        assert_eq!(KIND.value_of(&plain), Some(numbers.clone()));
        assert_eq!(plain.into_data(), Some(listed(&numbers)));
    }

    #[test]
    fn a_list_with_a_number_past_its_limits_is_refused_with_each_held_to_them_as_its_nearest() {
        let error = KIND.taken(&WORDING, &listed(&[LOWEST, HIGHEST + 1, LOWEST - 1])).err();
        let nearest = error.and_then(|error| error.nearest);
        assert_eq!(nearest, Some(listed(&[LOWEST, HIGHEST, LOWEST])));
    }
}
