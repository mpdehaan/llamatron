// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A set adds its songs and items by name: a name its section already holds, in any spelling, is refused, and the set
//! offers the next free one.

use llamatron_math::Rational;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::{Item, Setlist};
use llamatron_model::objects::track_kind::TrackKind;
use llamatron_model::schema::validation::InvalidValue;
use llamatron_names::file_format::Section;

const SONG: &str = "a made song";
const SECOND_SONG: &str = "a made song-2";
const TEMPO: i64 = 128;
const RIFF: &str = "main riff";
const SECOND_RIFF: &str = "main riff-2";
const EIGHTHS_IN_A_BAR: i128 = 8;

/// A riff of a bar of eighths, or why a pattern refuses it.
fn riff() -> Result<Pattern, InvalidValue> {
    let eighth = Rational::new(1, EIGHTHS_IN_A_BAR);
    let steps = EIGHTHS_IN_A_BAR as i64;
    Pattern::blank(steps, None, TrackKind::Normal, eighth)
}

#[test]
fn a_song_name_the_set_holds_is_refused_and_the_next_free_one_is_offered() {
    let mut set = Setlist::empty().expect("an empty set");
    set.add_song(SONG, TEMPO).expect("the first song");
    assert!(set.add_song(SONG, TEMPO).is_err());
    assert!(set.add_song(&SONG.to_uppercase(), TEMPO).is_err());
    let second = set.free_name(Section::SONGS, SONG);
    assert_eq!(second, SECOND_SONG);
    set.add_song(&second, TEMPO).expect("the second song");
    assert_eq!(set.song_names(), vec![SONG, SECOND_SONG]);
}

#[test]
fn an_item_name_its_section_holds_is_refused_and_the_next_free_one_is_offered() {
    let mut set = Setlist::empty().expect("an empty set");
    set.add_item(
        Section::PATTERNS,
        RIFF,
        Item::Pattern(riff().expect("a riff")),
    )
    .expect("the riff");
    assert!(set
        .add_item(
            Section::PATTERNS,
            RIFF,
            Item::Pattern(riff().expect("a riff"))
        )
        .is_err());
    let free = set.free_name(Section::PATTERNS, RIFF);
    assert_eq!(free, SECOND_RIFF);
    set.add_item(
        Section::PATTERNS,
        &free,
        Item::Pattern(riff().expect("a riff")),
    )
    .expect("the riff under its free name");
    let names: Vec<&str> = set
        .items(Section::PATTERNS)
        .iter()
        .map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(names, vec![RIFF, SECOND_RIFF]);
}
