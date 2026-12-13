// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A list, each place a value of one kind or blank, of any length, such as a section's chords chosen bar by bar or
//! whether each player plays in it, or of a count between two, such as a draw's slots: a blank place is the one a
//! person left to the level above, or one that holds nothing.

use llamatron_strings::errors;
use llamatron_strings::text::fill;

use crate::data::Data;
use crate::editing::allowed::KindValues;
use crate::editing::control::ControlKind;
use crate::editing::kind::{TakesEveryValue, ValueKind};
use crate::editing::kinds::kind_error;
use crate::editing::kinds::whole::WholeKind;
use crate::editing::kinds::whole_list::NumberList;
use crate::editing::plain::PlainValue;
use crate::editing::setting::Wording;
use crate::editing::value_error::NearestValueError;

/// A place of a list as read: its value, or blank; or, where its kind refuses it, the nearest value it takes, or blank.
type IndexRead<V> = Result<Option<V>, Option<V>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OptionalListKind<K> {
    place: K,
    fewest: usize,
    most: usize,
}

impl<K: ValueKind> OptionalListKind<K> {
    /// A list of any length each place of which is of a kind, or blank.
    pub const fn of(place: K) -> OptionalListKind<K> {
        OptionalListKind { place, fewest: 0, most: usize::MAX }
    }

    /// A list of between the fewest and the most places, each of a kind or blank; a new one holds the fewest, blank.
    pub const fn counted(place: K, (fewest, most): (usize, usize)) -> OptionalListKind<K> {
        OptionalListKind { place, fewest, most }
    }

    /// A place's value as a page shows it among the list's: its text, blank as nothing.
    fn index_text(&self, value: &Option<K::Value>) -> String {
        match value.as_ref().map(|value| self.place.to_plain(value)) {
            None => String::new(),
            Some(PlainValue::Flag(flag)) => flag.to_string(),
            Some(PlainValue::Whole(whole)) => whole.to_string(),
            Some(plain) => plain.choice_text().unwrap_or_default(),
        }
    }

    /// The value a place's text stands for, as the place's kind reads it, as text, a whole number or a flag; blank for
    /// no text, None where the place's kind takes no such value.
    fn index_value(&self, text: &str) -> Option<Option<K::Value>> {
        if text.is_empty() {
            return Some(None);
        }
        let readings = [PlainValue::Text(text.to_string())]
            .into_iter()
            .chain(text.parse().ok().map(PlainValue::Whole))
            .chain(text.parse().ok().map(PlainValue::Flag));
        readings.filter_map(|plain| self.place.value_of(&plain)).next().map(Some)
    }

    /// A place's value, blank where the data is null; where its kind refuses it, the nearest value it takes, or blank.
    fn index_read(&self, wording: &Wording, place: &Data) -> IndexRead<K::Value> {
        if place.is_null() {
            return Ok(None);
        }
        self.place.taken(wording, place).map(Some).map_err(|error| {
            error.nearest.and_then(|nearest| self.place.taken(wording, &nearest).ok())
        })
    }

    /// The refusal of a list, filled with its counts and its places' limits, and the list nearest it the kind takes.
    fn list_error(
        &self,
        wording: &Wording,
        data: &Data,
        nearest: Option<Data>,
    ) -> NearestValueError {
        let mut bounds = vec![(fill::FEWEST, self.fewest.into()), (fill::MOST, self.most.into())];
        if let KindValues::Between(lowest, highest) = self.place.offered() {
            bounds.extend([(fill::LOWEST, lowest.into()), (fill::HIGHEST, highest.into())]);
        }
        let error = kind_error(wording, errors::ERR_NOT_A_LIST_OF_PLACES, data, &bounds);
        NearestValueError { nearest, ..error }
    }
}

impl<K: TakesEveryValue> TakesEveryValue for OptionalListKind<K> {}

impl<K: ValueKind> ValueKind for OptionalListKind<K> {
    type Value = Vec<Option<K::Value>>;
    type Default = ();

    fn default_value(&self, _default: ()) -> Vec<Option<K::Value>> {
        self.kind_default()
    }

    fn kind_default(&self) -> Vec<Option<K::Value>> {
        (0..self.fewest).map(|_| None).collect()
    }

    /// Each place blank where the data's is null, else the value its kind takes there; a list of another count, or with
    /// a place its kind refuses, is refused, its nearest the list with each such place at its kind's nearest or blank.
    fn taken(
        &self,
        wording: &Wording,
        data: &Data,
    ) -> Result<Vec<Option<K::Value>>, NearestValueError> {
        let counted =
            data.as_list().filter(|places| (self.fewest..=self.most).contains(&places.len()));
        let Some(places) = counted else {
            return Err(self.list_error(wording, data, None));
        };
        let read: Vec<IndexRead<K::Value>> =
            places.iter().map(|place| self.index_read(wording, place)).collect();
        let is_refused = read.iter().any(Result::is_err);
        let held: Vec<Option<K::Value>> =
            read.into_iter().map(|place| place.unwrap_or_else(|nearest| nearest)).collect();
        match is_refused {
            false => Ok(held),
            true => Err(self.list_error(wording, data, Some(self.written(&held)))),
        }
    }

    fn written(&self, value: &Vec<Option<K::Value>>) -> Data {
        let place = |place: &Option<K::Value>| {
            place.as_ref().map_or(Data::Null, |value| self.place.written(value))
        };
        Data::List(value.iter().map(place).collect())
    }

    fn to_plain(&self, value: &Vec<Option<K::Value>>) -> PlainValue {
        PlainValue::Names(value.iter().map(|place| self.index_text(place)).collect())
    }

    fn value_of(&self, plain: &PlainValue) -> Option<Vec<Option<K::Value>>> {
        let PlainValue::Names(places) = plain else { return None };
        places.iter().map(|text| self.index_value(text)).collect()
    }

    /// What each of its places offers.
    fn offered(&self) -> KindValues {
        self.place.offered()
    }

    fn control(&self) -> ControlKind {
        self.place.control()
    }
}

impl NumberList for OptionalListKind<WholeKind> {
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
    use crate::editing::kinds::flag::FlagKind;
    use crate::editing::kinds::listed_word::ListedWordKind;

    /// The made-up words of a list's places, and the list's name.
    mod test_names {
        pub(super) const LOW: &str = "low";
        pub(super) const HIGH: &str = "high";
        pub(super) const PLACES: &str = "places";
    }
    use test_names::{HIGH, LOW, PLACES};

    const WORDS: &[&str] = &[LOW, HIGH];
    const WORDING: Wording = Wording { name: PLACES, text: None };

    #[test]
    fn blank_places_stand_between_values_and_come_back_as_written() {
        let kind = OptionalListKind::of(ListedWordKind::as_written(WORDS));
        let places = vec![None, Some(WORDS[1]), None];
        let written = kind.written(&places);
        assert_eq!(written, Data::List(vec![Data::Null, Data::text(WORDS[1]), Data::Null]));
        assert_eq!(kind.taken(&WORDING, &written), Ok(places.clone()));
        assert_eq!(kind.value_of(&kind.to_plain(&places)), Some(places));
    }

    #[test]
    fn a_flag_at_a_place_comes_back_through_its_plain_value() {
        let kind = OptionalListKind::of(FlagKind);
        let places = vec![Some(false), None, Some(true)];
        assert_eq!(kind.value_of(&kind.to_plain(&places)), Some(places));
    }

    #[test]
    fn counted_places_take_blanks_and_hold_a_number_past_their_limits_or_of_another_kind_to_their_nearest(
    ) {
        const COUNTS: (usize, usize) = (1, 3);
        let (lowest, highest) = (0, 10);
        let slots = OptionalListKind::counted(WholeKind::between(lowest, highest), COUNTS);
        let within = vec![Some(highest), None];
        assert_eq!(slots.taken(&WORDING, &slots.written(&within)).ok(), Some(within));
        assert!(slots.taken(&WORDING, &Data::List(Vec::new())).is_err(), "too few places");
        let given = Data::List(vec![Data::whole(highest + 1), Data::text(PLACES)]);
        let nearest = slots.taken(&WORDING, &given).err().and_then(|error| error.nearest);
        assert_eq!(nearest, Some(slots.written(&vec![Some(highest), None])));
        assert_eq!(slots.kind_default(), vec![None], "a new list holds the fewest places, blank");
    }

    #[test]
    fn a_word_that_reads_as_a_number_or_a_flag_stays_a_word_where_the_places_hold_words() {
        let words: &[&str] = &["1", "true"];
        let kind = OptionalListKind::of(ListedWordKind::as_written(words));
        let places = vec![Some(words[0]), Some(words[1])];
        assert_eq!(kind.value_of(&kind.to_plain(&places)), Some(places));
    }

    #[test]
    fn a_place_its_kind_refuses_and_data_that_is_no_list_are_refused() {
        let kind = OptionalListKind::of(FlagKind);
        assert!(kind.taken(&WORDING, &Data::List(vec![Data::text(WORDS[0])])).is_err());
        assert!(kind.taken(&WORDING, &Data::text(WORDS[0])).is_err());
    }
}
