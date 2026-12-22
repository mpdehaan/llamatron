// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample's module that `mod.rs` beside it declares only for the `testing` feature.

fn is_ticking(song: &Song, id: TrackId, name: &str) -> bool {
    song.first.iter().any(|track| track.id() == id)
        && song.second.iter().any(|track| track.name() == name)
}
