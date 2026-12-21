// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How every copy is named: a copy of verse is verse-2, a copy of verse-2 is verse-3 and a copy of main1 is main2, for
//! a list's Copy, a scene or a track pasted as a copy and the patterns a song's clips are given of their own; a groove's
//! copy takes its number in parentheses, 8th swing 58 (2), since a factory groove's name ends in a number that means
//! its timing.

use llamatron_model::addresses::listed_item::{ListedItem, COPY};
use llamatron_model::commands::dialog::Answer;
use llamatron_model::commands::operation::Target;
use llamatron_model::commands::outcome::FocusAfter;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::fracturing::FracturedClips;
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::new_generator::ADD_GENERATOR;
use llamatron_model::objects::groove::new_groove::ADD_GROOVE;
use llamatron_model::objects::scale::new_scale::ADD_SCALE;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::clipboard::{
    ArrangeItem, ArrangePlace, CopiedPatterns, Taking, PASTE,
};
use llamatron_model::objects::track::Track;
use llamatron_strings::text::fill;
use llamatron_strings::{named, names};

use crate::list_operations::{add_pattern, add_scene, drop_on, first_cell, focus_after};
use crate::operations::{apply, one_song_set, RIFF, SONG};

/// The names a copy of the riff and a copy of that copy take.
const FIRST_RIFF_COPY: &str = "main riff-2";
const SECOND_RIFF_COPY: &str = "main riff-3";
const THIRD_RIFF_COPY: &str = "main riff-4";
/// The first scale and generator Add makes, and their copies.
const SCALE: &str = "scale-1";
const SCALE_COPY: &str = "scale-2";
const ARP: &str = "arpeggiator-1";
const ARP_COPY: &str = "arpeggiator-2";
/// A factory groove whose name ends in its swing, and its copies.
const SWING: &str = "8th swing 58";
const SWING_COPY: &str = "8th swing 58 (2)";
const SWING_SECOND_COPY: &str = "8th swing 58 (3)";
const SWING_THIRD_COPY: &str = "8th swing 58 (4)";
/// The first groove Add makes, and its copy.
const GROOVE: &str = "groove-1";
const GROOVE_COPY: &str = "groove-1 (2)";
/// The starting song's scene, and its copy pasted.
const SCENE: &str = "scene-1";
const SCENE_COPY: &str = "scene-2";
/// A track's name, and the names its copies pasted take.
const BASS: &str = "low line";
const BASS_COPY: &str = "low line-2";
const BASS_SECOND_COPY: &str = "low line-3";

/// The name of the starting song's melodic track with a number, as the model makes it: main1 for 1.
fn main_track_name(number: i64) -> String {
    let word = names::MSG_NEW_MAIN_TRACK_WORD;
    named(
        names::MSG_JOINED_NUMBERED_NAME,
        &[(fill::BASE, word.into()), (fill::NUMBER, number.into())],
    )
}

/// An item of a section copied by a list's Copy; the copy's name, where the cursor goes.
fn copied(set: &mut Setlist, section: &'static str, name: &str) -> Option<String> {
    let item = ListedItem::Named { section, name: name.to_string() };
    match focus_after(set, &COPY, Target::Listed { item, is_playing: false }, Vec::new())? {
        FocusAfter::SidebarRow(copy) => Some(copy),
        _ => None,
    }
}

/// What Arrange's cursor is on pasted after itself as a copy, its clips playing the same patterns; where the cursor
/// goes.
fn pasted_copy(set: &mut Setlist, place: ArrangePlace) -> Option<FocusAfter> {
    let item = ArrangeItem::of(set.song(SONG)?, place)?;
    let target = Target::Paste { item, taking: Taking::Copy, after: place };
    let answers = vec![Answer::Word(CopiedPatterns::Same.label())];
    apply(set, &PASTE, target, answers).ok()?.focus_after
}

#[test]
fn a_patterns_copy_takes_a_hyphen_and_the_next_free_number_from_2() {
    let mut set = one_song_set().expect("a set of one song");
    add_pattern(&mut set, RIFF).expect("a riff");
    let section = SetSectionWords::PATTERNS;
    assert_eq!(copied(&mut set, section, RIFF).as_deref(), Some(FIRST_RIFF_COPY));
    assert_eq!(copied(&mut set, section, FIRST_RIFF_COPY).as_deref(), Some(SECOND_RIFF_COPY));
    assert_eq!(copied(&mut set, section, RIFF).as_deref(), Some(THIRD_RIFF_COPY));
}

#[test]
fn a_scales_and_a_generators_copy_count_up_the_number_after_the_hyphen() {
    let mut set = one_song_set().expect("a set of one song");
    focus_after(&mut set, &ADD_SCALE, Target::Song, Vec::new()).expect("a scale added");
    let arp = vec![Answer::Word(generators::ARP)];
    focus_after(&mut set, &ADD_GENERATOR, Target::Song, arp).expect("an arp added");
    let scale = copied(&mut set, SetSectionWords::SCALES, SCALE);
    assert_eq!(scale.as_deref(), Some(SCALE_COPY));
    assert_eq!(copied(&mut set, generators::ARPS, ARP).as_deref(), Some(ARP_COPY));
}

#[test]
fn a_grooves_copy_takes_its_number_in_parentheses_keeping_the_number_its_name_ends_in() {
    let mut set = one_song_set().expect("a set of one song");
    let section = SetSectionWords::GROOVES;
    assert_eq!(copied(&mut set, section, SWING).as_deref(), Some(SWING_COPY));
    assert_eq!(copied(&mut set, section, SWING_COPY).as_deref(), Some(SWING_SECOND_COPY));
    assert_eq!(copied(&mut set, section, SWING).as_deref(), Some(SWING_THIRD_COPY));
    focus_after(&mut set, &ADD_GROOVE, Target::Song, Vec::new()).expect("a groove added");
    assert_eq!(copied(&mut set, section, GROOVE).as_deref(), Some(GROOVE_COPY));
}

#[test]
fn a_scene_and_a_track_pasted_as_copies_take_a_hyphen_and_the_next_free_number() {
    let mut set = one_song_set().expect("a set of one song");
    let (scene, track) = first_cell(&set).expect("the first cell");
    set.rename_track(SONG, track, BASS).expect("the track renamed");
    let Some(FocusAfter::Scene(copy)) = pasted_copy(&mut set, ArrangePlace::Scene(scene)) else {
        panic!("the cursor goes to the scene's copy");
    };
    let song = set.song(SONG).expect("the song");
    let place = song.scene_index(copy).expect("the copy is the song's");
    assert_eq!(song.scene_name(place), SCENE_COPY, "a copy of {SCENE}");
    for expected in [BASS_COPY, BASS_SECOND_COPY] {
        let Some(FocusAfter::Track(copy)) = pasted_copy(&mut set, ArrangePlace::Track(track))
        else {
            panic!("the cursor goes to the track's copy");
        };
        let name = set.song(SONG).and_then(|song| song.track(copy)).map(Track::name);
        assert_eq!(name.as_deref(), Some(expected));
    }
}

#[test]
fn a_track_pasted_as_a_copy_counts_up_the_number_its_name_ends_in() {
    let first = 1;
    let next = 2;
    let mut set = one_song_set().expect("a set of one song");
    let (_, track) = first_cell(&set).expect("the first cell");
    let name = set.song(SONG).and_then(|song| song.track(track)).map(Track::name);
    assert_eq!(name.as_deref(), Some(main_track_name(first).as_str()));
    let Some(FocusAfter::Track(copy)) = pasted_copy(&mut set, ArrangePlace::Track(track)) else {
        panic!("the cursor goes to the track's copy");
    };
    let name = set.song(SONG).and_then(|song| song.track(copy)).map(Track::name);
    assert_eq!(name.as_deref(), Some(main_track_name(next).as_str()));
}

#[test]
fn a_pattern_a_second_clip_plays_is_given_to_it_as_a_copy_taking_a_hyphen() {
    let mut set = one_song_set().expect("a set of one song");
    add_pattern(&mut set, RIFF).expect("a riff");
    let (scene, track) = first_cell(&set).expect("the first cell");
    let second = add_scene(&mut set).expect("a second scene");
    assert!(drop_on(&mut set, scene, track, RIFF));
    assert!(drop_on(&mut set, second, track, RIFF));
    let copies = set.fracture(SONG, FracturedClips::Song).expect("each clip given its own pattern");
    assert_eq!(copies, vec![FIRST_RIFF_COPY.to_string()]);
}
