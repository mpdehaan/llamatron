// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The songs a test asks a subgenre for, so that a part of the subgenre that only some songs read is read by some.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::value_error::ValueError;

use crate::chart::SectionKind;
use crate::choices::section::ChosenSection;
use crate::choices::{WizardChoices, SONG_TYPE};
use crate::form::{section, FormSection};
use crate::song_type::SongType;
use crate::subgenre::Subgenre;

/// How many songs are asked for of each type.
const SEEDS: i64 = 60;

/// A form of a person's own with every kind of section: each chorus as long as two of twelve bars or three of eight, so
/// that a tune of either length is laid over it.
static EVERY_SECTION: [FormSection; 11] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 8),
    section(SectionKind::PreChorus, 4),
    section(SectionKind::Chorus, 24),
    section(SectionKind::Verse, 8),
    section(SectionKind::PreChorus, 4),
    section(SectionKind::Chorus, 24),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Solo, 12),
    section(SectionKind::Chorus, 24),
    section(SectionKind::Ending, 4),
];

/// A song asked for: its seed, its type of song where it is not left to the subgenre, and a person's form where the
/// form is not.
#[derive(Clone, Copy)]
pub struct AskedSong {
    seed: i64,
    song_type: Option<SongType>,
    form: Option<&'static [FormSection]>,
}

impl AskedSong {
    /// The choices that ask the song of a subgenre.
    pub fn choices(&self, style: &'static Subgenre) -> Result<WizardChoices, ValueError> {
        let mut choices = WizardChoices::new(style, self.seed);
        if self.song_type.is_some() {
            choices.set(&SONG_TYPE, self.song_type)?;
        }
        let form = self.form.map(|form| form.iter().copied().map(ChosenSection::of_form).collect());
        choices.set_form(form);
        Ok(choices)
    }

    /// Every song of some seeds, asked for in one way.
    fn of_each_seed(
        song_type: Option<SongType>,
        form: Option<&'static [FormSection]>,
    ) -> impl Iterator<Item = AskedSong> {
        (1..=SEEDS).map(move |seed| AskedSong { seed, song_type, form })
    }
}

/// Songs of a subgenre in a form of a person's own with every kind of section, so that what the subgenre says of a kind
/// its own forms have none of is read.
pub fn asked_with_every_section() -> impl Iterator<Item = AskedSong> {
    AskedSong::of_each_seed(None, Some(&EVERY_SECTION))
}

/// Songs of a subgenre as the wizard draws them, and as many of each type of song it lists where it lists several.
pub fn asked_songs(style: &Subgenre) -> Vec<AskedSong> {
    let entries = style.song_types.entries();
    let each_type = entries.iter().map(|entry| Some(entry.value)).filter(|_| entries.len() > 1);
    let song_types = std::iter::once(None).chain(each_type);
    song_types.flat_map(|song_type| AskedSong::of_each_seed(song_type, None)).collect()
}
