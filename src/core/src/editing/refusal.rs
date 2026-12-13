// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Why an object refused a value a setter was given: the text a person reads.

use llamatron_strings::errors;

use crate::data::Data;

/// Why an object refused a value, as the text a person reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    message: String,
}

impl Refusal {
    pub fn new(message: String) -> Refusal {
        Refusal { message }
    }

    /// The refusal of a value of another kind than the setting holds, or for a setting the object has not, which a
    /// front end never sends.
    pub fn wrong_kind() -> Refusal {
        Refusal::new(errors::ERR_WRONG_KIND_OF_VALUE.to_string())
    }

    /// The refusal's text, taken out of it.
    pub fn into_message(self) -> String {
        self.message
    }
}

/// A value refused, and the value nearest it the setting takes, which a file's reading puts in its place; None where
/// the setting is best left out.
#[derive(Clone, Debug, PartialEq)]
pub struct RefusalWithNearest {
    pub refusal: Refusal,
    pub nearest: Option<Data>,
}

impl RefusalWithNearest {
    /// A refusal, as the text a person reads, with no value near enough to put in its place.
    pub fn new(message: String) -> RefusalWithNearest {
        RefusalWithNearest::without_nearest(Refusal::new(message))
    }

    /// A refusal with no value near enough to put in its place.
    pub fn without_nearest(refusal: Refusal) -> RefusalWithNearest {
        RefusalWithNearest { refusal, nearest: None }
    }
}
