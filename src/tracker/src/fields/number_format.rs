// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A whole number as its row's format shows it: numbered as the set numbers octaves where it is an octave, filled into
//! the row's text, or with its sign.

use llamatron_description::format::{Format, Numbering, Sign};
use llamatron_model::objects::setlist::Setlist;
use llamatron_strings::{named, shown};

use crate::document::settings::shown_octave;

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
