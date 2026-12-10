// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! When a row shows: always, or while the object says so (an oscillator's Rate only while it runs as an LFO).

/// When a row shows.
pub enum Shown<O> {
    Always,
    When(Box<dyn Fn(&O) -> bool>),
}

/// A row that stands fixed where its object says so, showing a text in place of its value, such as a setting that
/// means nothing on a drum track.
pub struct Locked<O> {
    pub when: fn(&O) -> bool,
    pub text: &'static str,
}

impl<O> Locked<O> {
    /// The text the row shows in place of its value where the object locks it; None where it does not.
    pub fn text_for(&self, object: &O) -> Option<&'static str> {
        (self.when)(object).then_some(self.text)
    }
}

impl<O> Shown<O> {
    /// A row shown while the object says so.
    pub fn when(shows: impl Fn(&O) -> bool + 'static) -> Shown<O> {
        Shown::When(Box::new(shows))
    }

    /// Whether the row shows for the object as it is.
    pub fn is_shown(&self, object: &O) -> bool {
        match self {
            Shown::Always => true,
            Shown::When(shows) => shows(object),
        }
    }
}
