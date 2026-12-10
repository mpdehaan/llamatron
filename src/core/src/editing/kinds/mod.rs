// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kinds of a setting's value that every crate shares, and the refusals they give in one wording.

pub mod choice;
pub mod flag;
pub mod one_of;
pub mod step;
pub mod whole;

use llamatron_strings::shown::listed;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named, Value};

use crate::editing::refusal::Refusal;

/// The refusal of a whole number past a setting's limits.
pub(crate) fn out_of_range(name: &str, lowest: i64, highest: i64, value: i64) -> Refusal {
    let words = [
        (fill::NAME, name.into()),
        (fill::LOWEST, lowest.into()),
        (fill::HIGHEST, highest.into()),
        (fill::VALUE, value.into()),
    ];
    Refusal::new(named(errors::ERR_BAD_VALUE, &words))
}

/// The refusal of a value that is none of a setting's choices.
pub(crate) fn not_a_choice<T: AsRef<str>>(name: &str, choices: &[T], value: Value) -> Refusal {
    let words =
        [(fill::NAME, name.into()), (fill::CHOICES, listed(choices).into()), (fill::VALUE, value)];
    Refusal::new(named(errors::ERR_NOT_A_CHOICE, &words))
}
