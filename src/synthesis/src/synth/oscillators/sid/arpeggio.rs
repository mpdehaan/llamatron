// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The SID's Arpeggio's kind: the half steps from the note it steps through, 50 times a second, typed as numbers apart
//! and written as a list of whole numbers.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::KindValues;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::plain::{AsPlain, PlainValue};
use llamatron_core::editing::refusal::{Refusal, RefusalWithNearest};
use llamatron_core::editing::setting_declaration::Wording;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named, synths, TemplateValue};

/// The most steps an arpeggio holds, and the most half steps one moves from the note either way.
pub(crate) const MOST_STEPS: i64 = 8;
pub(crate) const MOST_INTERVAL: i64 = 24;

/// The steps as typed, numbers apart; written as the list of their numbers, or as the text where one is no whole number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ArpeggioKind;

/// The steps typed as numbers apart; None where one is not a whole number.
pub(crate) fn steps(typed: &str) -> Option<Vec<i64>> {
    typed.split_whitespace().map(|word| word.parse().ok()).collect()
}

/// Steps as they are typed, numbers apart.
fn typed(steps: &[i64]) -> String {
    let words: Vec<String> = steps.iter().map(i64::to_string).collect();
    words.join(synths::MSG_ARPEGGIO_SEPARATOR)
}

/// The refusal of an arpeggio, as it was typed or written, its nearest the steps it may take.
fn refusal(value: TemplateValue, nearest: Option<Vec<i64>>) -> RefusalWithNearest {
    let words = [
        (fill::MOST, MOST_STEPS.into()),
        (fill::HIGHEST, MOST_INTERVAL.into()),
        (fill::VALUE, value),
    ];
    let refusal = Refusal::new(named(errors::ERR_BAD_ARPEGGIO, &words));
    let nearest = nearest.map(|steps| ArpeggioKind.written(&typed(&steps)));
    RefusalWithNearest { refusal, nearest }
}

impl ValueKind for ArpeggioKind {
    type Value = String;
    type Default = &'static str;

    fn default_value(&self, default: &'static str) -> String {
        default.to_string()
    }

    fn kind_default(&self) -> String {
        String::new()
    }

    /// Up to the most steps, each moving within the most half steps; a list with more, or one moving further, is refused,
    /// its nearest its first steps held to the most.
    fn taken(&self, _wording: &Wording, data: &Data) -> Result<String, RefusalWithNearest> {
        let numbers = data.as_list().and_then(|items| items.iter().map(Data::as_i64).collect());
        let Some(numbers): Option<Vec<i64>> = numbers else {
            // Text is written only for steps typed with a word that is no number, refused as it was typed.
            let shown =
                data.as_str().map_or_else(|| TemplateValue::from(data), TemplateValue::from);
            return Err(refusal(shown, None));
        };
        let is_short_enough = numbers.len() as i64 <= MOST_STEPS;
        let are_in_range = numbers.iter().all(|step| step.abs() <= MOST_INTERVAL);
        if is_short_enough && are_in_range {
            return Ok(typed(&numbers));
        }
        let held = numbers.iter().take(MOST_STEPS as usize);
        let nearest = held.map(|step| (*step).clamp(-MOST_INTERVAL, MOST_INTERVAL)).collect();
        Err(refusal(typed(&numbers).as_str().into(), Some(nearest)))
    }

    fn written(&self, value: &String) -> Data {
        steps(value).map_or_else(
            || Data::text(value),
            |steps| Data::List(steps.into_iter().map(Data::whole).collect()),
        )
    }

    fn to_plain(&self, value: &String) -> PlainValue {
        value.to_plain()
    }

    fn value_of(&self, plain: &PlainValue) -> Option<String> {
        String::from_plain(plain)
    }

    fn offered(&self) -> KindValues {
        KindValues::Text
    }

    fn control(&self) -> ControlKind {
        ControlKind::Prompted
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::spec;

    const WORDING: Wording = Wording { name: spec::ARPEGGIO, text: None };

    fn listed(steps: &[i64]) -> Data {
        Data::List(steps.iter().copied().map(Data::whole).collect())
    }

    #[test]
    fn an_arpeggio_is_typed_as_its_steps_apart_and_written_as_their_list() {
        let (octave, fifth) = (12, 7);
        assert_eq!(ArpeggioKind.written(&"0  12 7".to_string()), listed(&[0, octave, fifth]));
        let taken = ArpeggioKind.taken(&WORDING, &listed(&[0, octave, fifth])).ok();
        assert_eq!(taken.as_deref(), Some("0 12 7"));
    }

    #[test]
    fn an_arpeggio_refuses_too_many_steps_a_step_too_far_and_a_word_that_is_no_number() {
        let past_two_octaves = MOST_INTERVAL + 1;
        let too_far = ArpeggioKind.taken(&WORDING, &listed(&[0, past_two_octaves])).err();
        let nearest = too_far.and_then(|refused| refused.nearest);
        assert_eq!(nearest, Some(listed(&[0, MOST_INTERVAL])));
        let too_many = listed(&[0; MOST_STEPS as usize + 1]);
        assert!(ArpeggioKind.taken(&WORDING, &too_many).is_err());
        let typed = "0 up";
        let refused = ArpeggioKind.taken(&WORDING, &ArpeggioKind.written(&typed.to_string()));
        let message = refused.err().map(|refused| refused.refusal.into_message());
        assert!(message.is_some_and(|message| message.contains(typed)));
    }
}
