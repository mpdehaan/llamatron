// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! When a row shows: always, or while a yes-or-no method of the object says so (an oscillator's Rate only while it
//! runs as an LFO).

/// When a row shows.
pub enum Shown<O> {
    Always,
    When(fn(&O) -> bool),
}

impl<O> Shown<O> {
    pub fn is_shown(&self, object: &O) -> bool {
        match self {
            Shown::Always => true,
            Shown::When(shows) => shows(object),
        }
    }
}
