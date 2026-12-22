// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample for the walk the reports of repeated code share: a file that declares one module only for the tests and
//! one only for the `testing` feature, each a file of its own, whose closures are not the program's.

#[cfg(test)]
mod described;
#[cfg(feature = "testing")]
pub mod clock;

/// A closure written in three places of the program, and one written in two, each in both modules too.
fn tracks(song: &Song, id: TrackId, name: &str) -> bool {
    song.first.iter().any(|track| track.id() == id) // flagged
        && song.second.iter().any(|track| track.id() == id) // flagged
        && song.third.iter().any(|track| track.id() == id) // flagged
        && song.fourth.iter().any(|track| track.name() == name)
        && song.fifth.iter().any(|track| track.name() == name)
}
