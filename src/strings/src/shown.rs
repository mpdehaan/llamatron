// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Values as the program shows them, where one template is filled the same way in several places: each is filled
//! here once, by a function that takes the value by its type.

use llamatron_math::Rational;

use crate::spoken::as_words;
use crate::template::{named, TemplateValue};
use crate::text::{fill, labels, marks, messages, synths};
use crate::value_text::ValueText;

/// The hertz in a kilohertz, past which a frequency step is shown in kilohertz.
const HERTZ_A_KILOHERTZ: i64 = 1000;
/// The decimal places a measured frequency is shown to below each number of hertz; none from the last on.
const HERTZ_PLACES: &[(f64, i64)] = &[(0.023, 4), (0.23, 3), (2.3, 2), (23.0, 1)];
/// A frequency shown to the most decimal places, and the highest of an LFO's.
const WIDEST_HERTZ: [f64; 2] = [0.01, 5000.0];

/// A percentage, such as a velocity's or a share's, a whole number or an exact one: "80%", "12.5%".
pub fn percent(percent: impl Into<TemplateValue>) -> String {
    percent_text(percent).whole()
}

/// A percentage as its number and its unit.
pub fn percent_text(percent: impl Into<TemplateValue>) -> ValueText {
    let fields = [(fill::PERCENT, percent.into())];
    ValueText::from_template(marks::MSG_PERCENT_SHOWN, fill::PERCENT, &fields)
}

/// A length in bars, its unit after it: "bar" for one bar or less, "bars" for more, such as "1/4 bar", "1 bar" and "2
/// bars" (3326, the user); a file saves only the number.
pub fn bars(length: Rational) -> String {
    bars_text(length).whole()
}

/// A length in bars as its number and its unit.
pub fn bars_text(length: Rational) -> ValueText {
    let template =
        if length <= Rational::whole(1) { marks::MSG_BAR_SHOWN } else { marks::MSG_BARS_SHOWN };
    ValueText::from_template(template, fill::BARS, &[(fill::BARS, length.to_string().into())])
}

/// Items as text for a message, separated by commas.
pub fn listed<T: AsRef<str>>(items: &[T]) -> String {
    items
        .iter()
        .map(|item| item.as_ref().to_string())
        .collect::<Vec<_>>()
        .join(messages::MSG_LIST_JOIN)
}

/// Names separated by commas, at most so many of them, the rest counted: "bass, kick, ... (3 more)".
pub fn first_names(names: &[String], most: usize) -> String {
    let rest = names.len().saturating_sub(most);
    let first = listed(&names[..names.len() - rest]);
    match rest {
        0 => first,
        _ => {
            let fills = [(fill::NAMES, first.as_str().into()), (fill::COUNT, rest.into())];
            named(synths::MSG_NAMES_AND_MORE, &fills)
        }
    }
}

/// Items as words of a sentence, separated by commas, the last joined by "and".
pub fn joined_in_sentence<T: AsRef<str>>(items: &[T]) -> String {
    match items.split_last() {
        Some((last, others)) if !others.is_empty() => {
            format!("{}{}{}", listed(others), messages::MSG_LIST_LAST_JOIN, last.as_ref())
        }
        _ => listed(items),
    }
}

/// A whole number with its sign, a plus above zero: "+3".
pub fn signed(number: i64) -> String {
    named(marks::MSG_SIGNED_NUMBER_SHOWN, &[(fill::NUMBER, number.into())])
}

/// A whole number of hertz: "440 Hz".
pub fn hertz(hertz: i64) -> String {
    named(synths::MSG_HERTZ_SHOWN, &[(fill::NUMBER, hertz.into())])
}

/// A frequency as a field shows it, in hertz at any size, so that a number typed is always hertz, such as "5.0 Hz": with as
/// many decimal places as tell it from one a twentieth higher, the least step of a Rate.
pub fn measured_hertz(hertz: f64) -> ValueText {
    let places = HERTZ_PLACES.iter().find(|(below, _)| hertz < *below);
    let places = places.map_or(0, |(_, places)| *places);
    let fields = [(fill::NUMBER, hertz.into()), (fill::PLACES, places.into())];
    ValueText::from_template(synths::MSG_HERTZ_TO_PLACES_SHOWN, fill::NUMBER, &fields)
}

/// The texts of measured frequencies as wide as any of an LFO's, whatever its Speed.
pub fn widest_hertz() -> impl Iterator<Item = ValueText> {
    WIDEST_HERTZ.into_iter().map(measured_hertz)
}

/// A mark along the foot of a picture over frequency: hertz as its number under a kilohertz, else in kilohertz, such
/// as "100" and "10k".
pub fn frequency_mark(hertz: i64) -> String {
    if hertz < HERTZ_A_KILOHERTZ {
        return hertz.to_string();
    }
    named(synths::MSG_KILOHERTZ_MARK, &[(fill::NUMBER, (hertz / HERTZ_A_KILOHERTZ).into())])
}

/// A frequency step as its picker shows it: Off for 0, hertz under a kilohertz, else kilohertz, such as "6.5 kHz".
pub fn frequency(step: i64) -> String {
    if step == 0 {
        return synths::MSG_STEP_OFF.to_string();
    }
    if step < HERTZ_A_KILOHERTZ {
        return hertz(step);
    }
    let kilohertz = if step % HERTZ_A_KILOHERTZ == 0 {
        TemplateValue::Whole(step / HERTZ_A_KILOHERTZ)
    } else {
        TemplateValue::Float(step as f64 / HERTZ_A_KILOHERTZ as f64)
    };
    named(synths::MSG_STEP_KILOHERTZ_SHOWN, &[(fill::NUMBER, kilohertz)])
}

/// A filter's slope as its picker shows it, in decibels an octave: "12 dB".
pub fn slope(decibels: i64) -> String {
    named(synths::MSG_DECIBELS_SHOWN, &[(fill::NUMBER, decibels.into())])
}

/// An organ's footage as its picker shows it, such as "16'", or LO for 0, the third oscillator's low range.
pub fn footage(feet: i64) -> String {
    if feet == 0 {
        return synths::MSG_LOW_RANGE_SHOWN.to_string();
    }
    named(synths::MSG_FOOTAGE_SHOWN, &[(fill::NUMBER, feet.into())])
}

/// A sub's octaves under its oscillator as its picker shows them: Off for 0, "-1 octave", "-2 octaves".
pub fn sub_octaves(octaves: i64) -> String {
    match octaves {
        0 => synths::MSG_STEP_OFF.to_string(),
        1 => named(synths::MSG_SUB_OCTAVE_SHOWN, &[(fill::NUMBER, octaves.into())]),
        _ => named(synths::MSG_SUB_OCTAVES_SHOWN, &[(fill::NUMBER, octaves.into())]),
    }
}

/// A shift by whole octaves, its sign shown, such as a shimmer's or a sub's: "+1 oct", "-2 oct".
pub fn octaves(octaves: i64) -> String {
    named(synths::MSG_OCTAVES_SHOWN, &[(fill::NUMBER, octaves.into())])
}

/// A plain count as its picker shows it, or Off for 0.
pub fn count(number: i64) -> String {
    if number == 0 {
        return synths::MSG_STEP_OFF.to_string();
    }
    number.to_string()
}

/// The mark of how many times a clip or a scene repeats: "×4".
pub fn repeat_mark(repeat: i64) -> String {
    named(marks::MSG_REPEAT_MARK, &[(fill::REPEAT, repeat.into())])
}

/// A flyout's row holding the choice made inside it: "[ Common ▸ Major ]".
pub fn flyout_chosen(name: &str, chosen: &str) -> String {
    named(marks::MSG_FLYOUT_CHOSEN, &[(fill::NAME, name.into()), (fill::CHOSEN, chosen.into())])
}

/// Whether a part that opens and closes shows what it holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectionState {
    Open,
    Closed,
}

impl SectionState {
    /// The state of a part that is open or not.
    pub fn from_is_open(is_open: bool) -> Self {
        if is_open {
            Self::Open
        } else {
            Self::Closed
        }
    }
}

/// The heading of a part that opens and closes, with its open or closed mark: "▾ Basics", "▸ chords".
pub fn section_heading(name: &str, state: SectionState) -> String {
    let mark = section_mark(state);
    named(labels::MSG_SECTION_LABEL, &[(fill::MARK, mark.into()), (fill::NAME, name.into())])
}

/// The mark a section's heading starts with: open or closed.
pub fn section_mark(state: SectionState) -> &'static str {
    match state {
        SectionState::Open => marks::MSG_SECTION_OPEN_MARK,
        SectionState::Closed => marks::MSG_SECTION_CLOSED_MARK,
    }
}

/// A flyout's row with no choice made inside it: "[ Common ]".
pub fn flyout_closed(name: &str) -> String {
    named(marks::MSG_FLYOUT_CLOSED, &[(fill::NAME, name.into())])
}

/// A scale's notes said as its root and its kind in words: "C harmonic minor".
pub fn scale_root_and_kind(root: &str, kind: &str) -> String {
    named(
        marks::MSG_SCALE_NOTES_TEXT,
        &[(fill::ROOT, root.into()), (fill::KIND, as_words(kind).as_str().into())],
    )
}
