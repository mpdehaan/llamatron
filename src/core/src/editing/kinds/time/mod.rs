// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A time setting, such as an Arp's Step or an Accompaniment's Bar: an amount and its unit, bars or whole notes, saved
//! under two words, the setting's own for the amount (`step: 2`, `step: 1/16`) and the same word with `_unit` after it
//! for the unit (`step_unit: bars`, `step_unit: whole_notes`), so that a count of bars and a length of whole notes are
//! never mistaken for each other; a page picks it from the plain times, each shown by its name ("2 bars", "1/16").

pub mod constants;

use llamatron_math::Rational;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, labels, named, shown};

use crate::data::Data;
use crate::editing::allowed::{KindValues, LabeledChoice};
use crate::editing::control::ControlKind;
use crate::editing::kind::ValueKind;
use crate::editing::picker::PickerOrder;
use crate::editing::plain::{AsPlain, PlainValue};
use crate::editing::setting::Wording;
use crate::editing::value_error::{NearestValueError, ValueError};
use crate::editing::word::ClosedSet;

/// What a time's amount counts: bars of the song it plays in, whatever their meter, or whole notes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeUnit {
    Bars,
    WholeNotes,
}

impl ClosedSet for TimeUnit {
    const ALL: &'static [TimeUnit] = &[TimeUnit::Bars, TimeUnit::WholeNotes];
    const WORDS: &'static [&'static str] = &[constants::BARS, constants::WHOLE_NOTES];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// What follows a time setting's word in the word its unit is saved under.
pub const UNIT_SUFFIX: &str = "_unit";

/// The words after a time setting's own that it is saved under, in order: its amount under its own word, its unit
/// under the word with the unit's suffix.
const SAVED_SUFFIXES: &[&str] = &["", UNIT_SUFFIX];

/// An amount of time and its unit, such as 2 bars or 1/16 of a whole note.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Time {
    amount: Rational,
    unit: TimeUnit,
}

impl Time {
    pub const fn new(amount: Rational, unit: TimeUnit) -> Time {
        Time { amount, unit }
    }

    pub fn amount(self) -> Rational {
        self.amount
    }

    pub fn unit(self) -> TimeUnit {
        self.unit
    }

    /// The time in whole notes, a count of bars at the length of a bar of the meter it plays in, so that 2 bars in 3/4
    /// last two bars of 3/4.
    pub fn to_whole_notes(self, bar: Rational) -> Rational {
        match self.unit {
            TimeUnit::Bars => self.amount * bar,
            TimeUnit::WholeNotes => self.amount,
        }
    }

    /// A count of bars.
    pub const fn bars(count: i128) -> Time {
        Time::new(Rational::whole(count), TimeUnit::Bars)
    }

    /// A length in whole notes, such as 1/16, given as its numerator and denominator in lowest terms.
    pub const fn whole_notes(numerator: i128, denominator: i128) -> Time {
        Time::new(Rational::from_lowest_terms(numerator, denominator), TimeUnit::WholeNotes)
    }

    /// The time as a page shows it: a count of bars with its unit ("2 bars"), a length of whole notes by its name where
    /// it has one ("1/8 triplet"), else as its fraction ("1/16").
    pub fn shown(self) -> String {
        match self.unit {
            TimeUnit::Bars => shown::bars(self.amount),
            TimeUnit::WholeNotes => {
                let named = NAMED_LENGTHS.iter().find(|(length, _)| *length == self.amount);
                named.map_or_else(|| self.amount.to_string(), |(_, name)| (*name).to_string())
            }
        }
    }
}

/// One bar, the time a kind's value starts at where its setting names no default of its own.
impl Default for Time {
    fn default() -> Time {
        Time::bars(1)
    }
}

/// The triplet and dotted lengths the plain times offer, in whole notes, each with the name it is shown by.
const NAMED_LENGTHS: [(Rational, &str); 5] = [
    (Rational::from_lowest_terms(1, 24), labels::MSG_SIXTEENTH_TRIPLET_NAME),
    (Rational::from_lowest_terms(3, 32), labels::MSG_DOTTED_SIXTEENTH_NAME),
    (Rational::from_lowest_terms(1, 12), labels::MSG_EIGHTH_TRIPLET_NAME),
    (Rational::from_lowest_terms(3, 16), labels::MSG_DOTTED_EIGHTH_NAME),
    (Rational::from_lowest_terms(1, 6), labels::MSG_QUARTER_TRIPLET_NAME),
];

/// The plain times a page offers: lengths of whole notes, shortest first, then counts of bars.
const PLAIN_TIMES: [Time; 16] = [
    Time::whole_notes(1, 64),
    Time::whole_notes(1, 32),
    Time::whole_notes(1, 16),
    Time::whole_notes(1, 24),
    Time::whole_notes(3, 32),
    Time::whole_notes(1, 8),
    Time::whole_notes(1, 12),
    Time::whole_notes(3, 16),
    Time::whole_notes(1, 4),
    Time::whole_notes(1, 6),
    Time::whole_notes(1, 2),
    Time::bars(1),
    Time::bars(2),
    Time::bars(4),
    Time::bars(8),
    Time::bars(16),
];

impl AsPlain for Time {
    /// The amount as its saved number reads back, beside its unit's word.
    fn to_plain(&self) -> PlainValue {
        let amount = PlainValue::of(Some(&Data::fraction(self.amount)));
        PlainValue::List(vec![amount, PlainValue::Text(self.unit.word().to_string())])
    }

    fn from_plain(plain: &PlainValue) -> Option<Time> {
        let PlainValue::List(parts) = plain else { return None };
        let [amount, PlainValue::Text(unit)] = parts.as_slice() else { return None };
        let time = Time::new(Rational::from_plain(amount)?, TimeUnit::from_word(unit)?);
        is_time(time).then_some(time)
    }

    /// A time typed as a number, matched against the plain times a page offers by its amount: 2 is the list's 2 bars,
    /// 1/16 its sixteenth; a number the list does not offer is refused.
    fn typed(text: &str) -> Result<Time, ValueError> {
        let amount = Rational::typed(text)?;
        let offered = PLAIN_TIMES.iter().find(|time| time.amount == amount);
        offered.copied().ok_or_else(|| refusal(&Data::text(text)).error)
    }
}

/// Whether a time lasts more than nothing.
fn is_time(time: Time) -> bool {
    time.amount > Rational::ZERO
}

/// The refusal of a value that is no time.
fn refusal(value: &Data) -> NearestValueError {
    NearestValueError::new(named(errors::ERR_BAD_TIME, &[(fill::VALUE, value.into())]))
}

/// A time setting's kind: one for every time setting, which names only its word and its label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimeKind;

impl ValueKind for TimeKind {
    type Value = Time;
    type Default = Time;

    fn default_value(&self, default: Time) -> Time {
        default
    }

    fn kind_default(&self) -> Time {
        Time::default()
    }

    /// The amount and the unit as the store gathers them from the setting's two words: a whole number or a fraction
    /// more than nothing, and a unit's word, whole notes where the file names none.
    fn taken(&self, _wording: &Wording, data: &Data) -> Result<Time, NearestValueError> {
        let [amount, unit] = data.items() else { return Err(refusal(data)) };
        let unit = match unit {
            Data::Null => Some(TimeUnit::WholeNotes),
            other => other.as_str().and_then(TimeUnit::from_word),
        };
        let amount = matches!(amount, Data::Whole(_) | Data::Fraction(_))
            .then(|| amount.as_rational())
            .flatten();
        let time = amount.zip(unit).map(|(amount, unit)| Time::new(amount, unit));
        time.filter(|time| is_time(*time)).ok_or_else(|| refusal(amount_of(data)))
    }

    fn written(&self, value: &Time) -> Data {
        Data::List(vec![Data::fraction(value.amount), Data::text(value.unit.word())])
    }

    fn to_plain(&self, value: &Time) -> PlainValue {
        value.to_plain()
    }

    fn value_of(&self, plain: &PlainValue) -> Option<Time> {
        Time::from_plain(plain)
    }

    fn offered(&self) -> KindValues {
        KindValues::Listed(time_choices(&PlainValue::Nothing))
    }

    fn offered_around(&self) -> Option<fn(&PlainValue) -> Vec<LabeledChoice>> {
        Some(time_choices)
    }

    fn saved_suffixes(&self) -> &'static [&'static str] {
        SAVED_SUFFIXES
    }

    fn control(&self) -> ControlKind {
        ControlKind::Chosen
    }

    fn typed(&self, text: &str) -> Result<Time, ValueError> {
        Time::typed(text)
    }
}

/// The amount a time's gathered data names, for a refusal to show: the data under the setting's own word.
fn amount_of(data: &Data) -> &Data {
    data.items().first().unwrap_or(data)
}

/// The plain times, and after them the time stored where they lack it, each shown by its name.
fn time_choices(held: &PlainValue) -> Vec<LabeledChoice> {
    let mut times = PLAIN_TIMES.to_vec();
    if let Some(held) = Time::from_plain(held).filter(|held| !times.contains(held)) {
        times.push(held);
    }
    times.into_iter().map(|time| LabeledChoice::of(time.to_plain(), time.shown())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAME: &str = "Step";
    const WORDING: Wording = Wording { name: NAME, text: None };
    const THREE_QUARTER_BAR: (i128, i128) = (3, 4);
    /// Two bars, a sixteenth note, an eighth triplet and three eighths, the times these tests save, play and show.
    const TWO_BARS: Time = Time::bars(2);
    const SIXTEENTH: Time = Time::whole_notes(1, 16);
    const EIGHTH_TRIPLET: Time = Time::whole_notes(1, 12);
    const THREE_EIGHTHS: Time = Time::whole_notes(3, 8);

    /// A count of bars and a length of whole notes are each saved with their unit and read back as they were.
    #[test]
    fn a_time_is_saved_with_its_unit_and_read_back() {
        for time in [TWO_BARS, SIXTEENTH] {
            let saved = TimeKind.written(&time);
            assert_eq!(TimeKind.taken(&WORDING, &saved), Ok(time));
        }
        let unit_left_out = Data::List(vec![Data::fraction(SIXTEENTH.amount()), Data::Null]);
        assert_eq!(TimeKind.taken(&WORDING, &unit_left_out), Ok(SIXTEENTH));
        let nothing = Data::List(vec![Data::whole(0), Data::text(constants::BARS)]);
        assert!(TimeKind.taken(&WORDING, &nothing).is_err());
    }

    /// A typed number is the time the list offers with that amount, each of the list's times read back from its
    /// number (2 as 2 bars, 1/16 as a sixteenth), and a number the list does not offer, nothing or a word is refused.
    #[test]
    fn a_typed_time_is_the_offered_time_of_its_amount_and_any_other_is_refused() {
        const THREE: Rational = Rational::whole(3);
        for time in PLAIN_TIMES {
            assert_eq!(Time::typed(&time.amount().to_string()), Ok(time), "{}", time.shown());
        }
        let unoffered = [THREE_EIGHTHS.amount(), THREE, Rational::ZERO, -Rational::whole(1)];
        let word = "Two";
        let refused = unoffered.map(|amount| amount.to_string());
        for text in refused.iter().map(String::as_str).chain([word]) {
            assert!(Time::typed(text).is_err(), "{text}");
        }
    }

    /// Two bars last two bars of the meter they play in: in 3/4, three halves of a whole note; a sixteenth stays a
    /// sixteenth.
    #[test]
    fn bars_follow_the_meter_and_a_note_length_does_not() {
        let bar = Rational::new(THREE_QUARTER_BAR.0, THREE_QUARTER_BAR.1);
        assert_eq!(TWO_BARS.to_whole_notes(bar), bar * TWO_BARS.amount());
        assert_eq!(SIXTEENTH.to_whole_notes(bar), SIXTEENTH.amount());
    }

    /// A page shows a count of bars with its unit, a named length by its name and another length as its fraction; a
    /// time stored off the plain list is offered after them.
    #[test]
    fn a_time_is_shown_by_its_name_and_offered_around_the_one_stored() {
        assert_eq!(TWO_BARS.shown(), shown::bars(TWO_BARS.amount()));
        assert_eq!(EIGHTH_TRIPLET.shown(), labels::MSG_EIGHTH_TRIPLET_NAME);
        let offered = time_choices(&THREE_EIGHTHS.to_plain());
        assert_eq!(offered.len(), PLAIN_TIMES.len() + 1);
        assert_eq!(
            offered.last().map(|choice| choice.value.clone()),
            Some(THREE_EIGHTHS.to_plain())
        );
    }
}
