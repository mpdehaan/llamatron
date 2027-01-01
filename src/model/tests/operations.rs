// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The model's operations asked and applied as a front end runs them: the prompt each asks of its target, the outcome
//! of its answer, and what each refuses.

use std::sync::LazyLock;

use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_math::mersenne_twister::{MersenneTwister, Seed};
use llamatron_model::addresses::listed_item::ListedItem;
use llamatron_model::addresses::scope::{EditScope, ReadScope};
use llamatron_model::commands::dialog::{Answer, Dialog, DialogInput};
use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_model::commands::outcome::{FocusAfter, Outcome, ProgramRequest};
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::file::exports::{ExportOffer, EXPORT};
use llamatron_model::file::set_file::{SetFile, OPEN, QUIT, SAVE};
use llamatron_model::objects::global::GlobalSettings;
use llamatron_model::objects::setlist::new_song::NEW_SONG;
use llamatron_model::objects::setlist::pattern_groups::{
    ADD_GROUP, ADD_PATTERN, DELETE_GROUP, PUT_IN_GROUP, RENAME_GROUP,
};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::clip_patterns::ADD_CLIP;
use llamatron_model::objects::song::clipboard::ArrangePlace;
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::pages::pattern_lists::{pattern_uses, PatternListView};
use llamatron_strings::named;
use llamatron_strings::text::errors::ERR_NAME_RESERVED;
use llamatron_strings::text::fill;
use llamatron_strings::text::window::{
    MSG_PATTERNS_IN_OTHER_SONGS, MSG_PATTERNS_NOT_USED, MSG_WINDOW_UNGROUPED,
};

use crate::list_operations::{add_pattern, add_track, first_cell};

pub(crate) const SONG: &str = "a song";
/// The global settings every test's scope reads, as they start.
pub(crate) static GLOBAL: LazyLock<GlobalSettings> = LazyLock::new(GlobalSettings::new);
const SECOND_SONG: &str = "a second song";
pub(crate) const RIFF: &str = "main riff";
pub(crate) const SECOND_RIFF: &str = "low riff";
const UNGROUPED_RIFF: &str = "spare riff";
/// The row of the patterns in no group.
const UNGROUPED_TITLE: &str = "UNGROUPED";
const BEATS: &str = "the beats";
const BASS_LINES: &str = "bass lines";
const DRUM_LINES: &str = "drum lines";
const SEED: i128 = 7;
/// Two kinds of export a program might offer, each key unlike its label.
const OFFERS: [ExportOffer; 2] = [
    ExportOffer { label: "First kind", key: "Key 1" },
    ExportOffer { label: "Second kind", key: "Key 2" },
];

/// A set of one song with its main track and first scene, as New song adds one.
pub(crate) fn one_song_set() -> Option<Setlist> {
    let mut set = Setlist::empty().ok()?;
    set.add_starting_song(SONG).ok()?;
    Some(set)
}

/// The dialog an operation asks first of a target in a set, on its song; none where it asks nothing or the set has no
/// such song.
pub(crate) fn first_prompt(
    set: &Setlist,
    operation: &Operation,
    target: Target,
) -> Result<Option<Dialog>, Refused> {
    let Some(scope) = ReadScope::new(set, &GLOBAL, SONG) else { return Ok(None) };
    operation.dialog(scope, &Request::new(target))
}

/// An operation applied to a set with its answers, on its song.
pub(crate) fn apply(
    set: &mut Setlist,
    operation: &Operation,
    target: Target,
    answers: Vec<Answer>,
) -> Result<Outcome, Refused> {
    let mut global = GlobalSettings::new();
    let mut scope = EditScope::new(set, &mut global, SONG.to_string());
    let mut random = MersenneTwister::new(Seed::Whole(SEED));
    let request = Request { target, answers };
    operation.apply(&mut scope, &request, &mut random)
}

#[test]
fn export_offers_each_kind_by_its_label_and_asks_the_program_for_the_one_chosen() {
    let mut set = one_song_set().expect("a set of one song");
    let asked = first_prompt(&set, &EXPORT, Target::Exports(OFFERS.to_vec())).expect("not refused");
    let Some(DialogInput::Choice(choice)) = asked.as_ref().and_then(Dialog::input) else {
        panic!("Export asks for a kind");
    };
    let labels: Vec<String> = choice.rows.iter().map(|row| row.cells.concat()).collect();
    assert_eq!(labels, OFFERS.map(|offer| offer.label));
    let chosen = vec![choice.rows[1].answer.clone()];
    let outcome =
        apply(&mut set, &EXPORT, Target::Exports(OFFERS.to_vec()), chosen).expect("a kind chosen");
    assert_eq!(outcome.request, Some(ProgramRequest::Export(OFFERS[1].key)));
}

#[test]
fn export_asks_nothing_of_a_target_that_is_not_the_kinds_offered() {
    let set = one_song_set().expect("a set of one song");
    assert_eq!(first_prompt(&set, &EXPORT, Target::Song), Ok(None));
}

#[test]
fn new_song_asks_a_name_new_to_the_set_and_adds_the_song_named_turning_to_arrange() {
    let mut set = one_song_set().expect("a set of one song");
    let asked = first_prompt(&set, &NEW_SONG, Target::Song).expect("not refused");
    let Some(DialogInput::TextInput(text_box)) = asked.as_ref().and_then(Dialog::input) else {
        panic!("New song asks a name")
    };
    assert!(!set.song_names().contains(&text_box.first_text.as_str()), "the first name is new");
    let typed = vec![Answer::Text(SECOND_SONG.to_string())];
    let outcome = apply(&mut set, &NEW_SONG, Target::Song, typed).expect("the song added");
    assert_eq!(outcome.focus_after, Some(FocusAfter::Arrange));
    assert!(set.song_names().contains(&SECOND_SONG));
}

#[test]
fn new_song_refuses_an_empty_name_and_one_a_song_has() {
    let mut set = one_song_set().expect("a set of one song");
    for refused in [String::new(), SONG.to_string(), SONG.to_uppercase()] {
        let typed = vec![Answer::Text(refused.clone())];
        assert!(apply(&mut set, &NEW_SONG, Target::Song, typed).is_err(), "({refused}) is refused");
    }
    assert_eq!(set.song_names(), [SONG]);
}

#[test]
fn add_pattern_adds_a_pattern_of_the_name_typed_and_refuses_one_a_pattern_has() {
    let mut set = one_song_set().expect("a set of one song");
    let asked = first_prompt(&set, &ADD_PATTERN, Target::Song).expect("not refused");
    let input = asked.as_ref().and_then(Dialog::input);
    assert!(matches!(input, Some(DialogInput::TextInput(_))), "Add asks the new pattern's name");
    let typed = || vec![Answer::Text(RIFF.to_string())];
    let outcome = apply(&mut set, &ADD_PATTERN, Target::Song, typed()).expect("a pattern added");
    assert_eq!(outcome.focus_after, Some(FocusAfter::NewRow(RIFF.to_string())));
    assert!(set.pattern(RIFF).is_some());
    assert!(apply(&mut set, &ADD_PATTERN, Target::Song, typed()).is_err());
}

/// A set of one song and two patterns, each put in a group of its own that Add Group made.
fn two_grouped_patterns() -> Option<Setlist> {
    let mut set = one_song_set()?;
    for (pattern, group) in [(RIFF, BEATS), (SECOND_RIFF, BASS_LINES)] {
        apply(&mut set, &ADD_PATTERN, Target::Song, vec![Answer::Text(pattern.to_string())])
            .ok()?;
        apply(&mut set, &ADD_GROUP, Target::Song, vec![Answer::Text(group.to_string())]).ok()?;
        let joining = vec![Answer::Name(group.to_string())];
        apply(&mut set, &PUT_IN_GROUP, listed_pattern(pattern), joining).ok()?;
    }
    Some(set)
}

/// The patterns that the row of a title shows in a view of a song's list.
fn listed_patterns(set: &Setlist, song: &str, view: PatternListView, title: &str) -> Vec<String> {
    let names = set.names_of(SetSectionWords::PATTERNS);
    let scope = ReadScope::new(set, &GLOBAL, song);
    let rows = scope.map(|scope| view.rows(scope, &names, TrackType::ALL));
    let mut rows = rows.into_iter().flatten();
    rows.find(|row| row.title == title).map(|row| row.names).unwrap_or_default()
}

#[test]
fn the_patterns_are_listed_by_their_groups_and_by_the_tracks_that_play_them() {
    let mut set = two_grouped_patterns().expect("two grouped patterns");
    add_pattern(&mut set, UNGROUPED_RIFF).expect("a third pattern");
    let (scene, track) = first_cell(&set).expect("the first cell");
    let cell = Target::Arranged { place: ArrangePlace::Cell { scene, track }, is_playing: false };
    apply(&mut set, &ADD_CLIP, cell, vec![Answer::Name(RIFF.to_string())]).expect("a clip");
    let typed = vec![Answer::Text(SECOND_SONG.to_string())];
    apply(&mut set, &NEW_SONG, Target::Song, typed).expect("a second song");
    let track = set.song(SONG).map(|song| song.track_name(track)).unwrap_or_default();
    let (by_group, by_track) = (PatternListView::ByGroup, PatternListView::ByTrack);
    let cases: &[(&str, PatternListView, &str, &[&str])] = &[
        (SONG, by_group, BEATS, &[RIFF]),
        (SONG, by_group, UNGROUPED_TITLE, &[UNGROUPED_RIFF]),
        (SONG, by_track, &track, &[RIFF]),
        (SONG, by_track, MSG_PATTERNS_IN_OTHER_SONGS, &[]),
        (SONG, by_track, MSG_PATTERNS_NOT_USED, &[SECOND_RIFF, UNGROUPED_RIFF]),
        (SECOND_SONG, by_track, &track, &[]),
        (SECOND_SONG, by_track, MSG_PATTERNS_IN_OTHER_SONGS, &[RIFF]),
    ];
    for (song, view, title, names) in cases {
        assert_eq!(listed_patterns(&set, song, *view, title), *names, "{title} of {song}");
    }
}

#[test]
fn where_a_pattern_is_used_counts_its_clips_and_names_each_scene_once() {
    let mut set = one_song_set().expect("a set of one song");
    for name in [RIFF, SECOND_RIFF] {
        add_pattern(&mut set, name).expect("a pattern");
    }
    let (scene, first) = first_cell(&set).expect("the first cell");
    let second = add_track(&mut set, TrackType::Normal).expect("a second track");
    for track in [first, second] {
        let place = ArrangePlace::Cell { scene, track };
        let chosen = vec![Answer::Name(RIFF.to_string())];
        apply(&mut set, &ADD_CLIP, Target::Arranged { place, is_playing: false }, chosen)
            .expect("a clip");
    }
    let typed = vec![Answer::Text(SECOND_SONG.to_string())];
    apply(&mut set, &NEW_SONG, Target::Song, typed).expect("a second song");
    let cases = [
        (SONG, RIFF, "Used in 2 clips in scene-1"),
        (SECOND_SONG, RIFF, "Used in 2 clips in scene-1 of a song"),
        (SONG, SECOND_RIFF, "Not used in any clip"),
    ];
    for (song, name, expected) in cases {
        let scope = ReadScope::new(&set, &GLOBAL, song).expect("the song");
        assert_eq!(pattern_uses(scope, name), expected, "{name} seen from {song}");
    }
}

/// A pattern a list shows, by its name, the song stopped.
pub(crate) fn listed_pattern(name: &str) -> Target {
    let item = ListedItem::Named { section: SetSectionWords::PATTERNS, name: name.to_string() };
    Target::Listed { item, is_playing: false }
}

/// Add Group asks the new group's name and makes the group empty, every pattern left in its own, the list's cursor
/// then on the group's heading.
#[test]
fn add_group_makes_an_empty_group_and_puts_the_cursor_on_its_heading() {
    let mut set = two_grouped_patterns().expect("two grouped patterns");
    let asked = first_prompt(&set, &ADD_GROUP, Target::Song).expect("not refused");
    let input = asked.as_ref().and_then(Dialog::input);
    assert!(matches!(input, Some(DialogInput::TextInput(_))), "Add Group asks the group's name");
    let patterns = |set: &Setlist| [set.patterns_in(Some(BEATS)), set.patterns_in(None)];
    let before = patterns(&set);
    let typed = vec![Answer::Text(DRUM_LINES.to_string())];
    let outcome = apply(&mut set, &ADD_GROUP, Target::Song, typed).expect("the group added");
    assert_eq!(outcome.focus_after, Some(FocusAfter::GroupHeading(DRUM_LINES.to_string())));
    assert_eq!(set.pattern_groups(), [BASS_LINES, DRUM_LINES, BEATS]);
    assert!(set.patterns_in(Some(DRUM_LINES)).is_empty(), "the new group is empty");
    assert_eq!(patterns(&set), before, "every pattern stays where it was");
}

/// Add Group refuses a name another group has, in any capitals, and the reserved name of the patterns in no group,
/// adding nothing.
#[test]
fn add_group_refuses_a_groups_name_and_the_reserved_name() {
    let mut set = two_grouped_patterns().expect("two grouped patterns");
    let groups = set.pattern_groups();
    for name in [BASS_LINES.to_uppercase(), MSG_WINDOW_UNGROUPED.to_uppercase()] {
        let typed = vec![Answer::Text(name.clone())];
        assert!(apply(&mut set, &ADD_GROUP, Target::Song, typed).is_err(), "{name} refused");
        assert_eq!(set.pattern_groups(), groups);
    }
    let reserved = vec![Answer::Text(MSG_WINDOW_UNGROUPED.to_string())];
    let refused = apply(&mut set, &ADD_GROUP, Target::Song, reserved).err();
    let said = named(ERR_NAME_RESERVED, &[(fill::NAME, MSG_WINDOW_UNGROUPED.into())]);
    assert_eq!(refused, Some(Refused::said(said)), "in the user's words (3403 A)");
}

/// Rename group refuses the reserved name of the patterns in no group too.
#[test]
fn rename_group_refuses_the_reserved_name() {
    let mut set = two_grouped_patterns().expect("two grouped patterns");
    let reserved = vec![Answer::Text(MSG_WINDOW_UNGROUPED.to_string())];
    let beats = Target::Group(BEATS.to_string());
    assert!(apply(&mut set, &RENAME_GROUP, beats, reserved).is_err());
    assert_eq!(set.pattern_groups(), [BASS_LINES, BEATS]);
}

/// An empty group renamed keeps no pattern and takes its new name; deleted, it is gone.
#[test]
fn an_empty_group_is_renamed_and_deleted() {
    let mut set = one_song_set().expect("a set");
    apply(&mut set, &ADD_GROUP, Target::Song, vec![Answer::Text(BEATS.to_string())])
        .expect("the group added");
    let renamed = vec![Answer::Text(DRUM_LINES.to_string())];
    apply(&mut set, &RENAME_GROUP, Target::Group(BEATS.to_string()), renamed)
        .expect("the group renamed");
    assert_eq!(set.pattern_groups(), [DRUM_LINES]);
    apply(&mut set, &DELETE_GROUP, Target::Group(DRUM_LINES.to_string()), vec![Answer::Yes])
        .expect("the group deleted");
    assert!(set.pattern_groups().is_empty());
}

#[test]
fn rename_group_renames_it_and_refuses_another_groups_name() {
    let mut set = two_grouped_patterns().expect("two grouped patterns");
    let beats = || Target::Group(BEATS.to_string());
    let taken = vec![Answer::Text(BASS_LINES.to_string())];
    assert!(apply(&mut set, &RENAME_GROUP, beats(), taken).is_err());
    let renamed = vec![Answer::Text(DRUM_LINES.to_string())];
    let outcome = apply(&mut set, &RENAME_GROUP, beats(), renamed).expect("the group renamed");
    let heading = FocusAfter::GroupHeading(DRUM_LINES.to_string());
    assert_eq!(outcome.focus_after, Some(heading));
    assert_eq!(set.pattern_groups(), [BASS_LINES, DRUM_LINES]);
}

/// The set's file as the program holds it with nothing unsaved and no file yet.
fn saved_set() -> Target {
    Target::File(SetFile::default())
}

/// The set's file as the program holds it with unsaved changes and no file yet.
fn unsaved_set() -> Target {
    Target::File(SetFile { is_dirty: true, ..SetFile::default() })
}

#[test]
fn save_of_a_set_with_no_file_asks_the_program_where_it_goes() {
    let mut set = one_song_set().expect("a set of one song");
    assert_eq!(first_prompt(&set, &SAVE, unsaved_set()), Ok(None));
    let outcome = apply(&mut set, &SAVE, unsaved_set(), Vec::new()).expect("a save asked");
    assert_eq!(outcome.request, Some(ProgramRequest::ChooseSavePath));
}

#[test]
fn quit_with_unsaved_changes_asks_first_and_quits_when_answered() {
    let mut set = one_song_set().expect("a set of one song");
    let asked = first_prompt(&set, &QUIT, unsaved_set()).expect("not refused");
    assert!(asked.is_some(), "Quit asks first");
    let outcome = apply(&mut set, &QUIT, unsaved_set(), vec![Answer::Yes]).expect("a quit asked");
    assert_eq!(outcome.request, Some(ProgramRequest::Quit));
}

#[test]
fn quit_and_open_with_nothing_unsaved_ask_nothing() {
    let set = one_song_set().expect("a set of one song");
    for operation in [&QUIT, &OPEN] {
        let asked = first_prompt(&set, operation, saved_set());
        assert_eq!(asked, Ok(None), "{:?} asks nothing", operation.title);
    }
    let asked = first_prompt(&set, &OPEN, unsaved_set()).expect("not refused");
    let is_question = asked.is_some_and(|dialog| dialog.input().is_none());
    assert!(is_question, "Open asks over unsaved changes");
}
