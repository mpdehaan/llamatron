// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The session's names used as values: the keys a dialog's values are held under.

/// The keys a dialog's values are held under.
pub(crate) struct DialogValueWords;

impl DialogValueWords {
    pub(crate) const CHOICE: &'static str = "choice";
    pub(crate) const TEXT: &'static str = "text";
}
