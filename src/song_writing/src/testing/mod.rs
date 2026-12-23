// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the tests read of a subgenre: every part of its declaration by name, each with the same subgenre saying
//! something else there, and the songs that show whether the difference is heard.

mod band_parts;
mod constants;
mod drum_parts;
mod given;
mod harmony_parts;
mod part_list;
mod parts;
mod played;
mod songs;
mod tune_parts;

pub use self::band_parts::{with_refused_strums, REFUSED_SPREAD};
pub use self::given::{given_rhythms, GivenRhythm};
pub use self::part_list::StylePart;
pub use self::parts::style_parts;
pub use self::played::MadeFrom;
pub use self::songs::{asked_songs, asked_with_every_section, AskedSong};
