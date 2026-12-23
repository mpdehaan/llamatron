// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song that cannot be written as its style asks is refused, and the refusal says why.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::value_error::ValueError;
use llamatron_model::objects::generators::accompaniment::SPREAD;
use llamatron_model::objects::generators::constants::generators::ACCOMPANIMENT;
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::constants::genres::{ARENA_ROCK, ROCK};
use llamatron_song_writing::choices::WizardChoices;
use llamatron_song_writing::genres::presets_of;
use llamatron_song_writing::make_song;
use llamatron_song_writing::testing::{with_refused_strums, REFUSED_SPREAD};

const SEED: i64 = 1;
const SONG: &str = "never made";

/// What the Accompaniment says of a Spread it does not take.
fn accompaniments_refusal() -> Option<String> {
    let mut accompaniment = GeneratorSettings::of_kind(ACCOMPANIMENT)?;
    accompaniment.set(&SPREAD, Some(REFUSED_SPREAD)).err().map(ValueError::into_message)
}

#[test]
fn a_song_with_a_strum_the_accompaniment_refuses_is_refused_with_its_reason() {
    let arena_rock = presets_of(ROCK, ARENA_ROCK).expect("the wizard writes arena rock");
    let choices = WizardChoices::new(with_refused_strums(arena_rock), SEED);
    let set = Setlist::empty().expect("an empty set");
    let refusal = make_song(&set, &choices, SONG).err().map(ValueError::into_message);
    assert!(refusal.is_some(), "the song is made without the guitar's strokes");
    assert_eq!(refusal, accompaniments_refusal());
}
