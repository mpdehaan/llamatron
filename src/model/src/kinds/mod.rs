// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kinds of a setting's value only the model's objects hold: an exact number, and a value held to one of the
//! model's own checks, such as a scale's name or a shape's length.

pub mod checked;
pub mod exact;
pub mod written_length;

use llamatron_core::editing::refusal::{Refusal, Refused};

use crate::schema::validation::InvalidValue;

/// A check's refusal as a key's, with the nearest value the check names.
fn refused_by(invalid: InvalidValue) -> Refused {
    use crate::schema::validation::NearestValue;
    let nearest = match &invalid.nearest {
        NearestValue::Value(nearest) => Some(nearest.clone()),
        NearestValue::None | NearestValue::LeftOut => None,
    };
    Refused { refusal: Refusal::from(invalid), nearest }
}
