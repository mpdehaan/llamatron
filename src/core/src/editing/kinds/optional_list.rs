// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A list of any length, each place a value of one kind or blank, such as a section's chords chosen bar by bar or
//! whether each player plays in it: a blank place is the one a person left to the level above.

use llamatron_strings::errors;

use crate::data::Data;
use crate::editing::allowed::KindValues;
use crate::editing::control::ControlKind;
use crate::editing::kind::{TakesEveryValue, ValueKind};
use crate::editing::kinds::refused;
use crate::editing::plain::PlainValue;
use crate::editing::refusal::RefusalWithNearest;
use crate::editing::setting::Wording;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OptionalListKind<K> {
    place: K,
}

impl<K: ValueKind> OptionalListKind<K> {
    /// A list each place of which is of a kind, or blank.
    pub const fn of(place: K) -> OptionalListKind<K> {
        OptionalListKind { place }
    }

    /// A place's value as a page shows it among the list's: its text, blank as nothing.
    fn place_text(&self, value: &Option<K::Value>) -> String {
        match value.as_ref().map(|value| self.place.to_plain(value)) {
            None => String::new(),
            Some(PlainValue::Flag(flag)) => flag.to_string(),
            Some(plain) => plain.choice_text().unwrap_or_default(),
        }
    }

    /// The value a place's text stands for; blank for no text, None where the place's kind takes no such value.
    fn place_value(&self, text: &str) -> Option<Option<K::Value>> {
        if text.is_empty() {
            return Some(None);
        }
        let plain = match (text.parse::<bool>(), text.parse::<i64>()) {
            (Ok(flag), _) => PlainValue::Flag(flag),
            (_, Ok(whole)) => PlainValue::Whole(whole),
            _ => PlainValue::Text(text.to_string()),
        };
        self.place.value_of(&plain).map(Some)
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
        Vec::new()
    }

    /// Each place blank where the data's is null, else the value its kind takes there, or that kind's refusal.
    fn taken(
        &self,
        wording: &Wording,
        data: &Data,
    ) -> Result<Vec<Option<K::Value>>, RefusalWithNearest> {
        let Some(places) = data.as_list() else {
            return Err(refused(wording, errors::ERR_NOT_A_LIST_OF_PLACES, data, &[]));
        };
        let taken = |place: &Data| match place {
            Data::Null => Ok(None),
            value => self.place.taken(wording, value).map(Some),
        };
        places.iter().map(taken).collect()
    }

    fn written(&self, value: &Vec<Option<K::Value>>) -> Data {
        let place = |place: &Option<K::Value>| {
            place.as_ref().map_or(Data::Null, |value| self.place.written(value))
        };
        Data::List(value.iter().map(place).collect())
    }

    fn to_plain(&self, value: &Vec<Option<K::Value>>) -> PlainValue {
        PlainValue::Names(value.iter().map(|place| self.place_text(place)).collect())
    }

    fn value_of(&self, plain: &PlainValue) -> Option<Vec<Option<K::Value>>> {
        let PlainValue::Names(places) = plain else { return None };
        places.iter().map(|text| self.place_value(text)).collect()
    }

    /// What each of its places offers.
    fn offered(&self) -> KindValues {
        self.place.offered()
    }

    fn control(&self) -> ControlKind {
        self.place.control()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editing::kinds::flag::FlagKind;
    use crate::editing::kinds::one_of::WordListKind;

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
        let kind = OptionalListKind::of(WordListKind::as_written(WORDS));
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
    fn a_place_its_kind_refuses_and_data_that_is_no_list_are_refused() {
        let kind = OptionalListKind::of(FlagKind);
        assert!(kind.taken(&WORDING, &Data::List(vec![Data::text(WORDS[0])])).is_err());
        assert!(kind.taken(&WORDING, &Data::text(WORDS[0])).is_err());
    }
}
