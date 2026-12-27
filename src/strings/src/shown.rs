// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Values as the program shows them, where one template is filled the same way in several places: each is filled
//! here once, by a function that takes the value by its type.

use llamatron_math::Rational;

use crate::spoken::as_words;
use crate::template::{named, TemplateValue};
use crate::text::{fill, labels, marks, messages, synths};

/// The hertz in a kilohertz, past which a frequency step is shown in kilohertz.
const HERTZ_A_KILOHERTZ: i64 = 1000;
/// The frequency below which a measured frequency is shown to a tenth of a hertz.
const HERTZ_SHOWN_IN_TENTHS_BELOW: f64 = 10.0;

/// A percentage, such as a velocity's or a share's, a whole number or an exact one: "80%", "12.5%".
pub fn percent(percent: impl Into<TemplateValue>) -> String {
    named(marks::MSG_PERCENT_SHOWN, &[(fill::PERCENT, percent.into())])
}

/// A length in bars, its unit after it: "bar" for one bar or less, "bars" for more, such as "1/4 bar", "1 bar" and "2
/// bars" (3326, the user); a file saves only the number.
pub fn bars(length: Rational) -> String {
    let unit =
        if length <= Rational::whole(1) { marks::MSG_BAR_SHOWN } else { marks::MSG_BARS_SHOWN };
    named(unit, &[(fill::BARS, length.to_string().into())])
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

/// A frequency as a field shows it: to a tenth of a hertz below ten, in whole hertz below a kilohertz, else in
/// kilohertz to a tenth.
pub fn measured_hertz(hertz_measured: f64) -> String {
    let kilohertz = HERTZ_A_KILOHERTZ as f64;
    if hertz_measured < HERTZ_SHOWN_IN_TENTHS_BELOW {
        named(synths::MSG_TENTHS_HERTZ_SHOWN, &[(fill::NUMBER, hertz_measured.into())])
    } else if hertz_measured < kilohertz {
        hertz(hertz_measured.round() as i64)
    } else {
        named(synths::MSG_KILOHERTZ_SHOWN, &[(fill::NUMBER, (hertz_measured / kilohertz).into())])
    }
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
