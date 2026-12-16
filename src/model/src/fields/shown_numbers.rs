// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A number as its row's format shows it: numbered as the set numbers octaves where it is an octave, filled into the
//! row's text, with its measure beside it, such as a frequency in hertz, or with its sign.

use llamatron_core::editing::format::{Format, Numbering, ReadoutField, ReadoutKind, Sign};
use llamatron_core::editing::plain::PlainValue;
use llamatron_math::rational::Rational;
use llamatron_strings::text::fill;
use llamatron_strings::{marks, named, shown, synths, TemplateValue};

use crate::objects::pattern::keyswitches::note_name;
use crate::objects::setlist::shown::{exact_text, shown_octave};
use crate::objects::setlist::Setlist;

/// A time in whole seconds as a clock shows it, in minutes and seconds, such as 3:05.
pub fn clock_text(seconds: i64) -> String {
    let minute = llamatron_math::constants::units::SECONDS_A_MINUTE;
    named(
        marks::MSG_CLOCK,
        &[(fill::MINUTES, (seconds / minute).into()), (fill::SECONDS, (seconds % minute).into())],
    )
}

/// A time in seconds as a clock shows it, rounded half to even.
pub fn clock_from_rational(seconds: Rational) -> String {
    clock_text(i64::try_from(seconds.round()).unwrap_or(i64::MAX))
}

/// A number as the field shows it, from the number the object holds.
pub fn shown_number(format: &Format, held: i64, setlist: &Setlist) -> String {
    shown_measured(format, ReadoutNumber { held, measured: None }, setlist)
}

/// A number the object holds, and the measure its row works out beside it, where it has one.
#[derive(Clone, Copy)]
pub struct ReadoutNumber {
    pub held: i64,
    pub measured: Option<f64>,
}

/// A number as the field shows it: by its format's word at zero, filled into its zone's text or its template, divided
/// as its format says, with its measure beside it, or with its sign.
pub fn shown_measured(format: &Format, number: ReadoutNumber, setlist: &Setlist) -> String {
    let shown = numbered(format, number.held, setlist);
    if let Some(zero) = format.zero().filter(|_| shown == 0) {
        return zero.to_string();
    }
    if let Some(template) = format.template_for(shown) {
        let mut fields = vec![(template.field, divided(format, shown))];
        let measure =
            format.measure().and_then(|field| measure_value(field, shown, number, setlist));
        fields.extend(measure);
        return named(template.text, &fields);
    }
    match format.sign() {
        Sign::Always if shown != 0 => shown::signed(shown),
        _ => shown.to_string(),
    }
}

/// The measure beside a number, by the template's field it fills, as its kind is written: the frequency the object
/// worked out, in hertz or kilohertz, the whole number the format lists at the number's place, or the name of the note
/// the number is; None where there is none to show.
fn measure_value(
    measure: ReadoutField,
    shown: i64,
    number: ReadoutNumber,
    setlist: &Setlist,
) -> Option<(&'static str, TemplateValue)> {
    let value: TemplateValue = match measure.kind {
        ReadoutKind::Hertz => hertz_text(number.measured?).into(),
        ReadoutKind::Exact => exact_text(Rational::from_float(number.measured?)).into(),
        ReadoutKind::Listed(values) => (*values.get(usize::try_from(shown).ok()?)?).into(),
        ReadoutKind::NoteName => note_name(setlist, shown).into(),
    };
    Some((measure.field, value))
}

/// A number divided as its format says, such as tenths shown to a tenth.
fn divided(format: &Format, number: i64) -> TemplateValue {
    match format.divisor() {
        1 => number.into(),
        divisor => (number as f64 / divisor as f64).into(),
    }
}

/// A value as the field shows it, with the measure its row works out beside it: a whole number as its format shows it,
/// an exact one filled into the format's text; None for a value that is not a number.
pub fn shown_value(
    format: &Format,
    value: &PlainValue,
    measured: Option<f64>,
    setlist: &Setlist,
) -> Option<String> {
    match value {
        PlainValue::Whole(whole) => {
            Some(shown_measured(format, ReadoutNumber { held: *whole, measured }, setlist))
        }
        PlainValue::Exact(exact) => Some(shown_exact(format, *exact, measured, setlist)),
        _ => None,
    }
}

/// An exact number, whole as it is and to two places where it is not, filled into the format's text with its measure
/// beside it where the format has one.
fn shown_exact(
    format: &Format,
    exact: Rational,
    measured: Option<f64>,
    setlist: &Setlist,
) -> String {
    let text = if exact.is_whole() {
        exact.numerator().to_string()
    } else {
        named(marks::MSG_FRACTION_SHOWN, &[(fill::NUMBER, exact.to_float().into())])
    };
    let Some(template) = format.template() else {
        return text;
    };
    let mut fields = vec![(template.field, text.as_str().into())];
    let number = ReadoutNumber { held: whole_number(exact), measured };
    fields.extend(
        format.measure().and_then(|field| measure_value(field, number.held, number, setlist)),
    );
    named(template.text, &fields)
}

/// The whole number nearest an exact one, a half going up, as a field steps from it.
fn whole_number(exact: Rational) -> i64 {
    exact.to_float().round() as i64
}

/// The whole number a field steps from for a value: an exact one to the nearest whole number; None for a value that is
/// not a number.
pub fn whole_part(value: &PlainValue) -> Option<i64> {
    match value {
        PlainValue::Whole(whole) => Some(*whole),
        PlainValue::Exact(exact) => Some(whole_number(*exact)),
        _ => None,
    }
}

/// A number the object holds in the numbering the field shows and takes typed.
pub fn numbered(format: &Format, held: i64, setlist: &Setlist) -> i64 {
    match format.numbering() {
        Numbering::AsHeld => held,
        Numbering::Octave => shown_octave(setlist, held),
    }
}

/// A typed text as the object holds it: a whole number typed in the field's numbering in the object's, any other text
/// as typed.
pub fn held_text(format: &Format, text: &str, setlist: &Setlist) -> String {
    match (format.numbering(), text.parse::<i64>()) {
        (Numbering::Octave, Ok(number)) => held_number(format, number, setlist).to_string(),
        _ => text.to_string(),
    }
}

/// The number the object holds for one typed or stepped in the field's numbering.
pub fn held_number(format: &Format, number: i64, setlist: &Setlist) -> i64 {
    match format.numbering() {
        Numbering::AsHeld => number,
        Numbering::Octave => number - shown_octave(setlist, 0),
    }
}

/// A frequency as a field shows it: to a tenth of a hertz below ten, in whole hertz below a thousand, else in kilohertz.
pub fn hertz_text(hertz: f64) -> String {
    let (tens, thousand) = (10.0, 1000.0);
    if hertz < tens {
        named(synths::MSG_TENTHS_HERTZ_SHOWN, &[(fill::NUMBER, hertz.into())])
    } else if hertz < thousand {
        shown::hertz(hertz.round() as i64)
    } else {
        named(synths::MSG_KILOHERTZ_SHOWN, &[(fill::NUMBER, (hertz / thousand).into())])
    }
}
