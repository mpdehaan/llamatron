// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! When a row shows: always, while the object says so (an oscillator's Rate only while it runs as an LFO), or while the
//! object and where it stands say so (a General MIDI sound only off a drum track).

/// When a row shows.
pub enum Visibility<O, C> {
    Always,
    When(fn(&O) -> bool),
    WhenIn(fn(&O, &C) -> bool),
}

impl<O, C> Clone for Visibility<O, C> {
    fn clone(&self) -> Visibility<O, C> {
        *self
    }
}

impl<O, C> Copy for Visibility<O, C> {}

/// The text a row shows fixed in place of its value where its object, standing where it stands, locks it, such as a
/// setting that means nothing on a drum track; None where it is free.
pub(crate) type LockRule<O, C> = fn(&O, &C) -> Option<&'static str>;

/// The text a row shows in place of a value its object, standing where it stands, leaves out, such as the step size an
/// import works out of its file; None where it shows what it then plays.
pub type UnsetText<O, C> = fn(&O, &C) -> Option<String>;

impl<O, C> Visibility<O, C> {
    /// Whether the row shows for the object as it is, where it stands.
    pub fn is_visible(&self, object: &O, context: &C) -> bool {
        match self {
            Visibility::Always => true,
            Visibility::When(shows) => shows(object),
            Visibility::WhenIn(shows) => shows(object, context),
        }
    }

    /// Whether the row can show for the object as it is, wherever it stands: a row that shows by where it stands may.
    pub fn can_show(&self, object: &O) -> bool {
        match self {
            Visibility::When(shows) => shows(object),
            Visibility::Always | Visibility::WhenIn(_) => true,
        }
    }
}
