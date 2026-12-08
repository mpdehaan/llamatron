// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Why an object refused a value a setter was given: the text a person reads.

/// Why an object refused a value, as the text a person reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    message: String,
}

impl Refusal {
    pub fn new(message: String) -> Refusal {
        Refusal { message }
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    /// The refusal's text, taken out of it.
    pub fn into_message(self) -> String {
        self.message
    }
}
