// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The templates of the names of the key tour's folders and reports, each filled by name.

/// The folders the tour's walkers and a WAV export work in.
pub(crate) const TOUR_WALKER_FOLDER: &str = "walker_{number}";
/// A binding as the tour names it, its key and what its legend says it does; and the tour's report of a binding offered
/// that did nothing, on its page after its keys.
pub(crate) const TOUR_BINDING: &str = "{key} {what}";
pub(crate) const TOUR_INERT_BINDING: &str = "inert on {page} after {keys}: {name} does nothing";
