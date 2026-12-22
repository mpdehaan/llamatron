// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A set adds its songs and items by name: a name its section already holds, in any spelling, is refused, and the set
//! offers the next free one.

use llamatron_core::editing::value_error::NearestValueError;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::{Item, Setlist};
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::pages::lists::songs_by_name;

const SONG: &str = "a made song";
const SECOND_SONG: &str = "a made song-2";
const TEMPO: i64 = 128;
const RIFF: &str = "main riff";
const SECOND_RIFF: &str = "main riff-2";
const EIGHTHS_IN_A_BAR: i128 = 8;

/// A riff of a bar of eighths, or why a pattern refuses it.
fn riff() -> Result<Pattern, NearestValueError> {
    let eighth = Rational::new(1, EIGHTHS_IN_A_BAR);
    let steps = EIGHTHS_IN_A_BAR as i64;
    Pattern::blank(steps, None, TrackType::Normal, eighth)
}

#[test]
fn a_song_name_the_set_holds_is_refused_and_the_next_free_one_is_offered() {
    let mut set = Setlist::empty().expect("an empty set");
    set.add_song(SONG, TEMPO).expect("the first song");
    assert!(set.add_song(SONG, TEMPO).is_err());
    assert!(set.add_song(&SONG.to_uppercase(), TEMPO).is_err());
    let second = set.free_name(SetSectionWords::SONGS, SONG);
    assert_eq!(second, SECOND_SONG);
    set.add_song(&second, TEMPO).expect("the second song");
    assert_eq!(set.song_names(), vec![SONG, SECOND_SONG]);
}

#[test]
fn an_item_name_its_section_holds_is_refused_and_the_next_free_one_is_offered() {
    let mut set = Setlist::empty().expect("an empty set");
    set.add_item(SetSectionWords::PATTERNS, RIFF, Item::Pattern(riff().expect("a riff")))
        .expect("the riff");
    assert!(set
        .add_item(SetSectionWords::PATTERNS, RIFF, Item::Pattern(riff().expect("a riff")))
        .is_err());
    let free = set.free_name(SetSectionWords::PATTERNS, RIFF);
    assert_eq!(free, SECOND_RIFF);
    set.add_item(SetSectionWords::PATTERNS, &free, Item::Pattern(riff().expect("a riff")))
        .expect("the riff under its free name");
    let names: Vec<&str> =
        set.items(SetSectionWords::PATTERNS).iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, vec![RIFF, SECOND_RIFF]);
}

/// The songs' list counts, as every list of names does: a second song before a tenth.
#[test]
fn songs_are_listed_by_name_with_their_numbers_counted() {
    let in_order = ["song 2", "Song 10", "song 11"];
    let mut set = Setlist::empty().expect("an empty set");
    for name in in_order.iter().rev() {
        set.add_song(name, TEMPO).expect("the song");
    }
    assert_eq!(songs_by_name(&set), in_order);
}
