// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kinds of a setting's value that every crate shares, and the refusals they give, each in its setting's wording
//! where the setting has its own text, otherwise in one wording a kind.

pub mod bytes;
pub mod choice;
pub mod flag;
pub mod listed_number;
pub mod listed_rational;
pub mod listed_word;
pub mod object;
pub mod optional_list;
pub mod text;
pub mod text_lines;
pub mod time;
pub mod whole;
pub mod whole_list;

use llamatron_strings::shown::listed;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named, TemplateValue};

use crate::data::Data;
use crate::editing::setting::Wording;
use crate::editing::value_error::{NearestValueError, ValueError};

/// A refusal in the setting's wording, else the kind's, filled with the setting's name, the value the data gave and what
/// else the text names.
fn kind_error(
    wording: &Wording,
    kind_text: &'static str,
    data: &Data,
    more: &[(&str, TemplateValue)],
) -> NearestValueError {
    let mut words =
        vec![(fill::NAME, wording.name.into()), (fill::VALUE, TemplateValue::from(data))];
    words.extend(more.iter().cloned());
    NearestValueError::without_nearest(ValueError::new(named(wording.text_or(kind_text), &words)))
}

/// The refusal of a whole number past its limits, or of data that is no whole number, its nearest the limit it passed.
pub(crate) fn out_of_range(
    wording: &Wording,
    data: &Data,
    (lowest, highest): (i64, i64),
) -> NearestValueError {
    let bounds = [
        (fill::LOWEST, lowest.into()),
        (fill::HIGHEST, highest.into()),
        (fill::MOST, highest.into()),
    ];
    let nearest =
        data.as_whole().map(|value| Data::Whole(value.clamp(lowest.into(), highest.into())));
    NearestValueError { nearest, ..kind_error(wording, errors::ERR_BAD_VALUE, data, &bounds) }
}

/// The refusal of data that is none of a setting's choices, listed by the words a file writes.
pub(crate) fn not_a_choice<T: AsRef<str>>(
    wording: &Wording,
    choices: &[T],
    data: &Data,
) -> NearestValueError {
    kind_error(wording, errors::ERR_NOT_A_CHOICE, data, &[(fill::CHOICES, listed(choices).into())])
}

/// The refusal of data that is not true or false.
pub(crate) fn not_a_flag(wording: &Wording, data: &Data) -> NearestValueError {
    kind_error(wording, errors::ERR_NOT_TRUE_OR_FALSE, data, &[])
}

/// The refusal of data that is not text.
pub(crate) fn not_text(wording: &Wording, data: &Data) -> NearestValueError {
    kind_error(wording, errors::ERR_NOT_TEXT_VALUE, data, &[])
}

pub(crate) fn not_base64(wording: &Wording, data: &Data) -> NearestValueError {
    kind_error(wording, errors::ERR_NOT_BASE64_VALUE, data, &[])
}
