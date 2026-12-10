// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A whole number as its row's format shows it: numbered as the set numbers octaves where it is an octave, filled into
//! the row's text, or with its sign.

use llamatron_math::rational::Rational;
use llamatron_model::editing::format::{Format, Numbering, Sign};
use llamatron_model::editing::plain::Plain;
use llamatron_model::objects::setlist::Setlist;
use llamatron_strings::shown;

use crate::document::settings::{exact_text, shown_octave};
use crate::prelude::*;

/// A number as the field shows it, from the number the object holds.
pub(crate) fn shown_number(format: &Format, held: i64, setlist: &Setlist) -> String {
    let number = numbered(format, held, setlist);
    if let Some(template) = format.template() {
        return named(template.text, &[(template.field, number.into())]);
    }
    match format.sign() {
        Sign::Always if number != 0 => shown::signed(number),
        _ => number.to_string(),
    }
}

/// A value as the field shows it: a whole number as its format shows it, an exact one in full filled into the format's
/// text; None for a value that is not a number.
pub(crate) fn shown_value(format: &Format, value: &Plain, setlist: &Setlist) -> Option<String> {
    match value {
        Plain::Whole(whole) => Some(shown_number(format, *whole, setlist)),
        Plain::Exact(exact) => Some(shown_exact(format, *exact)),
        _ => None,
    }
}

/// An exact number shown in full, filled into the format's text where it has one.
fn shown_exact(format: &Format, exact: Rational) -> String {
    let text = exact_text(exact);
    match format.template() {
        Some(template) => named(template.text, &[(template.field, text.as_str().into())]),
        None => text,
    }
}

/// The whole number a field steps from for a value: an exact one down to the whole number below it; None for a value that is not
/// a number.
pub(crate) fn whole_part(value: &Plain) -> Option<i64> {
    match value {
        Plain::Whole(whole) => Some(*whole),
        Plain::Exact(exact) => i64::try_from(exact.floor()).ok(),
        _ => None,
    }
}

/// A number the object holds in the numbering the field shows and takes typed.
pub(crate) fn numbered(format: &Format, held: i64, setlist: &Setlist) -> i64 {
    match format.numbering() {
        Numbering::AsHeld => held,
        Numbering::Octave => shown_octave(setlist, held),
    }
}

/// The number the object holds for one typed or stepped in the field's numbering.
pub(crate) fn held_number(format: &Format, number: i64, setlist: &Setlist) -> i64 {
    match format.numbering() {
        Numbering::AsHeld => number,
        Numbering::Octave => number - shown_octave(setlist, 0),
    }
}
