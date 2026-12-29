// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the tests read of a subgenre: the songs asked of it, the rhythms it gives its players, whether a made song plays
//! one, and a subgenre that no song can be made of.

mod given;
mod played;
mod refused_strums;
mod songs;

pub use self::given::{given_rhythms, GivenRhythm};
pub use self::played::MadeFrom;
pub use self::refused_strums::{with_refused_strums, REFUSED_SPREAD};
pub use self::songs::{asked_songs, AskedSong};
