// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A number as its row's format shows it, its unit apart from it: numbered as the pages number octaves where it is an
//! octave, by what a person hears in its place, such as a frequency in hertz, filled into the row's text, with its
//! measure beside it, or with its sign.

use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::format::{
    Format, Numbering, Readout, ReadoutField, ReadoutKind, Sign,
};
use llamatron_core::editing::plain::PlainValue;
use llamatron_math::rational::Rational;
use llamatron_strings::text::fill;
use llamatron_strings::{marks, named, shown, TemplateValue, ValueText};

use crate::objects::pattern::keyswitches::note_name;
use crate::objects::setlist::shown::{exact_text, shown_octave};

/// A time in whole seconds as a clock shows it, in minutes and seconds, such as 3:05.
pub fn clock_text(seconds: i64) -> String {
    let minute = llamatron_math::constants::units::SECONDS_A_MINUTE;
    named(
        marks::MSG_CLOCK,
        &[(fill::MINUTES, (seconds / minute).into()), (fill::SECONDS, (seconds % minute).into())],
    )
}

/// A number as the field shows it, from the number the object stores.
pub fn shown_number(format: &Format, held: i64) -> String {
    shown_measured(format, ReadoutNumber { held, measured: None }).whole()
}

/// A number the object stores, and what its row works out from it, where it works out anything: the measure shown beside
/// it, or what a person hears at it, shown in its place.
#[derive(Clone, Copy)]
pub struct ReadoutNumber {
    pub held: i64,
    pub measured: Option<f64>,
}

impl ReadoutNumber {
    /// A number of a row's range, with what the row works out from it.
    pub fn of_row(row: &ResolvedRow, held: i64) -> ReadoutNumber {
        ReadoutNumber { held, measured: row.heard_at(held).or(row.measured) }
    }
}

/// A number the object stores as its row's box takes it typed, with no unit: what a person hears at it where the row
/// shows that in its place, else the number in the numbering the row shows. Zero is typed as a number, also where the
/// row shows a word for it.
pub fn typed_number(row: &ResolvedRow, held: i64) -> String {
    let is_shown_by_word = held == 0 && row.format.zero().is_some();
    if row.heard_at(held).is_some() && !is_shown_by_word {
        shown_measured(&row.format, ReadoutNumber::of_row(row, held)).number
    } else {
        numbered(&row.format, held).to_string()
    }
}

/// A number as the field shows it, with its unit apart: by its format's word at zero, by what a person hears in its
/// place, filled into its zone's text or its template, divided as its format says, with its measure beside it, or with
/// its sign.
pub fn shown_measured(format: &Format, number: ReadoutNumber) -> ValueText {
    let shown = numbered(format, number.held);
    if let Some(zero) = format.zero().filter(|_| shown == 0) {
        return ValueText::from_word(zero);
    }
    let read: TemplateValue = match (format.readout(), number.measured) {
        (Some(Readout::Hertz), Some(hertz)) => return shown::measured_hertz(hertz),
        (Some(Readout::Whole), Some(heard)) => (heard.round() as i64).into(),
        (Some(Readout::Decimal), Some(heard)) => heard.into(),
        _ => divided(format, shown),
    };
    if let Some(template) = format.template_for(shown) {
        let mut fields = vec![(template.field, read)];
        let measure = format.measure().and_then(|field| measure_value(field, shown, number));
        fields.extend(measure);
        return ValueText::from_template(template.text, template.field, &fields);
    }
    ValueText::from_word(match format.sign() {
        Sign::Always if shown != 0 => shown::signed(shown),
        _ => shown.to_string(),
    })
}

/// The measure beside a number, by the template's field it fills, as its kind is written: a number the object worked
/// out, or the name of the note the number is; None where there is none to show.
fn measure_value(
    measure: ReadoutField,
    shown: i64,
    number: ReadoutNumber,
) -> Option<(&'static str, TemplateValue)> {
    let value: TemplateValue = match measure.kind {
        ReadoutKind::Exact => exact_text(Rational::from_float(number.measured?)).into(),
        ReadoutKind::NoteName => note_name(shown).into(),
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

/// A value as its row shows it, with what the row works out from it: a whole number as its format shows it, an exact one
/// filled into the format's text; None for a value that is not a number.
pub fn shown_value(row: &ResolvedRow, value: &PlainValue) -> Option<ValueText> {
    match value {
        PlainValue::Whole(whole) => {
            Some(shown_measured(&row.format, ReadoutNumber::of_row(row, *whole)))
        }
        PlainValue::Exact(exact) => Some(shown_exact(&row.format, *exact, row.measured)),
        _ => None,
    }
}

/// An exact number, whole as it is and to two places where it is not, filled into the format's text with its measure
/// beside it where the format has one.
fn shown_exact(format: &Format, exact: Rational, measured: Option<f64>) -> ValueText {
    let text = if exact.is_whole() {
        exact.numerator().to_string()
    } else {
        named(marks::MSG_FRACTION_SHOWN, &[(fill::NUMBER, exact.to_float().into())])
    };
    let Some(template) = format.template() else {
        return ValueText::from_word(text);
    };
    let mut fields = vec![(template.field, text.as_str().into())];
    let number = ReadoutNumber { held: whole_number(exact), measured };
    fields.extend(format.measure().and_then(|field| measure_value(field, number.held, number)));
    ValueText::from_template(template.text, template.field, &fields)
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

/// A number the object stores in the numbering the field shows and takes typed.
pub fn numbered(format: &Format, held: i64) -> i64 {
    match format.numbering() {
        Numbering::AsHeld => held,
        Numbering::Octave => shown_octave(held),
    }
}

/// A typed text as the object stores it: a whole number typed in the field's numbering in the object's, any other text
/// as typed.
pub fn held_text(format: &Format, text: &str) -> String {
    match (format.numbering(), Rational::parse_whole::<i64>(text)) {
        (Numbering::Octave, Ok(number)) => held_number(format, number).to_string(),
        _ => text.to_string(),
    }
}

/// The number the object stores for one typed or stepped in the field's numbering.
pub fn held_number(format: &Format, number: i64) -> i64 {
    match format.numbering() {
        Numbering::AsHeld => number,
        Numbering::Octave => number - shown_octave(0),
    }
}
