// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The songs a test asks a subgenre for, so that a part of the subgenre that only some songs read is read by some.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::value_error::ValueError;

use crate::choices::{WizardChoices, SONG_TYPE};
use crate::song_type::SongType;
use crate::subgenre::Subgenre;

/// How many songs are asked for of each type.
const SEEDS: i64 = 60;

/// A song asked for: its seed, and its type of song where it is not left to the subgenre.
#[derive(Clone, Copy)]
pub struct AskedSong {
    seed: i64,
    song_type: Option<SongType>,
}

impl AskedSong {
    /// The choices that ask the song of a subgenre.
    pub fn choices(&self, style: &'static Subgenre) -> Result<WizardChoices, ValueError> {
        let mut choices = WizardChoices::new(style, self.seed);
        if self.song_type.is_some() {
            choices.set(&SONG_TYPE, self.song_type)?;
        }
        Ok(choices)
    }

    /// Every song of some seeds, of one type.
    fn of_each_seed(song_type: Option<SongType>) -> impl Iterator<Item = AskedSong> {
        (1..=SEEDS).map(move |seed| AskedSong { seed, song_type })
    }
}

/// Songs of a subgenre as the wizard draws them, and as many of each type of song it lists where it lists several.
pub fn asked_songs(style: &Subgenre) -> Vec<AskedSong> {
    let entries = style.song_types.entries();
    let each_type = entries.iter().map(|entry| Some(entry.value)).filter(|_| entries.len() > 1);
    let song_types = std::iter::once(None).chain(each_type);
    song_types.flat_map(AskedSong::of_each_seed).collect()
}
