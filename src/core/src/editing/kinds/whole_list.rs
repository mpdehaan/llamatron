// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A list of whole numbers, each between two limits, of a set count, such as a drum's knobs, each place of which a page
//! shows as a field of its own, or of a count between two, such as a groove's cells; and a list of slots, each such a
//! number or blank, such as a draw's.

use llamatron_strings::errors;
use llamatron_strings::text::fill;

use crate::data::Data;
use crate::editing::allowed::KindValues;
use crate::editing::control::ControlKind;
use crate::editing::kind::ValueKind;
use crate::editing::kinds::refused;
use crate::editing::plain::PlainValue;
use crate::editing::refusal::RefusalWithNearest;
use crate::editing::setting_declaration::Wording;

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
    fn refused(&self, wording: &Wording, data: &Data, nearest: Option<Data>) -> RefusalWithNearest {
        let bounds = [
            (fill::LOWEST, self.lowest.into()),
            (fill::HIGHEST, self.highest.into()),
            (fill::FEWEST, self.fewest.into()),
            (fill::MOST, self.most.into()),
        ];
        RefusalWithNearest { nearest, ..refused(wording, errors::ERR_BAD_VALUE, data, &bounds) }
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
    fn taken(&self, wording: &Wording, data: &Data) -> Result<Vec<i64>, RefusalWithNearest> {
        let Some(numbers) = self.numbers(data) else {
            return Err(self.refused(wording, data, None));
        };
        let Some(past) =
            numbers.iter().find(|number| !(self.lowest..=self.highest).contains(number))
        else {
            return Ok(numbers);
        };
        let held =
            numbers.iter().map(|number| Data::whole((*number).clamp(self.lowest, self.highest)));
        Err(self.refused(wording, &Data::whole(*past), Some(Data::List(held.collect()))))
    }

    fn written(&self, value: &Vec<i64>) -> Data {
        Data::List(value.iter().copied().map(Data::whole).collect())
    }

    fn to_plain(&self, value: &Vec<i64>) -> PlainValue {
        PlainValue::Names(value.iter().map(i64::to_string).collect())
    }

    fn value_of(&self, plain: &PlainValue) -> Option<Vec<i64>> {
        match plain {
            PlainValue::Names(numbers) => {
                numbers.iter().map(|number| number.parse().ok()).collect()
            }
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

/// A list of slots of a count between two, each a whole number between two limits or blank, such as a draw's slots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlotListKind {
    numbers: WholeListKind,
}

impl SlotListKind {
    pub const fn counted(counts: (usize, usize), lowest: i64, highest: i64) -> SlotListKind {
        SlotListKind { numbers: WholeListKind::counted(counts, lowest, highest) }
    }
}

impl ValueKind for SlotListKind {
    type Value = Vec<Option<i64>>;
    type Default = ();

    fn default_value(&self, _default: ()) -> Vec<Option<i64>> {
        self.kind_default()
    }

    fn kind_default(&self) -> Vec<Option<i64>> {
        vec![None; self.numbers.fewest]
    }

    /// The slots, where the data lists as many as the kind holds, each blank or a number within its limits; a list
    /// holding anything else is refused, its nearest the list with each number held to its limits and the rest blank.
    fn taken(
        &self,
        wording: &Wording,
        data: &Data,
    ) -> Result<Vec<Option<i64>>, RefusalWithNearest> {
        let WholeListKind { fewest, most, lowest, highest } = self.numbers;
        let counted = data.as_list().filter(|slots| (fewest..=most).contains(&slots.len()));
        let Some(slots) = counted else {
            return Err(self.numbers.refused(wording, data, None));
        };
        let held: Vec<Option<i64>> = slots
            .iter()
            .map(|slot| Some(slot.as_whole()?.clamp(lowest.into(), highest.into()) as i64))
            .collect();
        let written = self.written(&held);
        match written == *data {
            true => Ok(held),
            false => Err(self.numbers.refused(wording, data, Some(written))),
        }
    }

    fn written(&self, value: &Vec<Option<i64>>) -> Data {
        Data::List(value.iter().map(|slot| slot.map_or(Data::Null, Data::whole)).collect())
    }

    /// Each slot's number in its digits, a blank slot empty.
    fn to_plain(&self, value: &Vec<Option<i64>>) -> PlainValue {
        let digits =
            |slot: &Option<i64>| slot.map_or_else(String::new, |number| number.to_string());
        PlainValue::Names(value.iter().map(digits).collect())
    }

    fn value_of(&self, plain: &PlainValue) -> Option<Vec<Option<i64>>> {
        let PlainValue::Names(slots) = plain else { return None };
        let slot = |slot: &String| match slot.is_empty() {
            true => Some(None),
            false => slot.parse().ok().map(Some),
        };
        slots.iter().map(slot).collect()
    }

    /// What each of its slots offers.
    fn offered(&self) -> KindValues {
        self.numbers.offered()
    }

    fn control(&self) -> ControlKind {
        self.numbers.control()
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

impl NumberList for SlotListKind {
    fn number_at(&self, list: &Vec<Option<i64>>, place: usize) -> Option<i64> {
        list.get(place).copied().flatten()
    }

    fn put_number(&self, list: &mut Vec<Option<i64>>, place: usize, number: Option<i64>) {
        if let Some(held) = list.get_mut(place) {
            *held = number;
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
    const SLOTS: SlotListKind = SlotListKind::counted((1, 3), LOWEST, HIGHEST);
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
    fn a_list_with_a_number_past_its_limits_is_refused_with_each_held_to_them_as_its_nearest() {
        let refused = KIND.taken(&WORDING, &listed(&[LOWEST, HIGHEST + 1, LOWEST - 1])).err();
        let nearest = refused.and_then(|refused| refused.nearest);
        assert_eq!(nearest, Some(listed(&[LOWEST, HIGHEST, LOWEST])));
    }

    #[test]
    fn slots_take_blanks_and_hold_a_number_past_their_limits_or_of_another_kind_to_their_nearest() {
        let within = vec![Some(HIGHEST), None];
        assert_eq!(SLOTS.taken(&WORDING, &SLOTS.written(&within)).ok(), Some(within));
        assert!(SLOTS.taken(&WORDING, &Data::List(Vec::new())).is_err(), "too few slots");
        let given = Data::List(vec![Data::whole(HIGHEST + 1), Data::text(NAME)]);
        let nearest = SLOTS.taken(&WORDING, &given).err().and_then(|refused| refused.nearest);
        assert_eq!(nearest, Some(SLOTS.written(&vec![Some(HIGHEST), None])));
    }
}
