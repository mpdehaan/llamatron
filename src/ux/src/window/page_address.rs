// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which page is open, on which object.

/// A page, by what it shows: Arrange, a track's page by the track's name, a clip's by its track's and scene's names;
/// and, for the speed harness alone, the stress table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageAddress {
    Arrange,
    Track { track: String },
    Clip { track: String, scene: String },
    StressTable,
}
