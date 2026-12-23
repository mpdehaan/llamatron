// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The operations on Arrange's scenes, tracks and cells and on the lists' items, applied as a front end runs them: Insert
//! scene, Solo, a pattern dropped on a cell, a scene or a track dragged onto another, Add on the Scales and Grooves
//! lists, Copy, Delete on a pattern, `Bksp` on a clip's Patterns and on More Generators, a pattern dropped on and a row
//! moved along a clip's Patterns, and a kit's voice renamed; each outcome and each
//! refusal.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::addresses::listed_generators::{LIST_GENERATOR, UNLIST_GENERATOR};
use llamatron_model::addresses::listed_item::{ListedItem, COPY, DELETE, MOVE};
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::addresses::sound_addresses::{voice_name, SoundOwner, RENAME_VOICE};
use llamatron_model::addresses::{GeneratorOwner, SceneRef};
use llamatron_model::commands::dialog::Answer;
use llamatron_model::commands::operation::{Operation, Target};
use llamatron_model::commands::outcome::{FocusAfter, Status};
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::clip;
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::new_generator::ADD_GENERATOR;
use llamatron_model::objects::groove::factory::FACTORY_GROOVES;
use llamatron_model::objects::groove::new_groove::ADD_GROOVE;
use llamatron_model::objects::ids::{SceneId, TrackId};
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::naming::new_name;
use llamatron_model::objects::scale::new_scale::ADD_SCALE;
use llamatron_model::objects::scene::new_scene::INSERT_SCENE;
use llamatron_model::objects::setlist::pattern_groups::ADD_PATTERN;
use llamatron_model::objects::setlist::uses::counted;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::clip_patterns::{
    DropPlace, DropTrack, ADD_CLIP, ADD_TO_CLIP, DROP_PATTERN, INSERT_CLIP_PATTERN,
    MOVE_CLIP_PATTERN, REMOVE_CLIP_PATTERN,
};
use llamatron_model::objects::song::clipboard::ArrangePlace;
use llamatron_model::objects::song::ADD_TRACK;
use llamatron_model::objects::track::solo::SOLO_TRACK;
use llamatron_model::objects::track::SOLO;
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::pages::lists::ListRowId;
use llamatron_model::pages::sound_tabs::kit_voice_item;
use llamatron_strings::text::labels::MSG_EXISTING_PATTERN_CHOICE;
use llamatron_strings::text::legends::MSG_PATTERN_WHAT;
use llamatron_strings::text::messages::{
    MSG_CLIPS_COUNTED, MSG_COPIED_TO, MSG_DELETE_QUESTION, MSG_USED_IN,
};
use llamatron_strings::text::names::{MSG_NEW_GROOVE_WORD, MSG_NEW_SCALE_WORD, MSG_NEW_SCENE_WORD};
use llamatron_strings::{fill, named};

use crate::operations::{
    apply, first_prompt, listed_pattern, one_song_set, GLOBAL, RIFF, SECOND_RIFF, SONG,
};

/// A third pattern a clip's Patterns takes.
const THIRD_RIFF: &str = "high riff";
/// The name a kit's first voice is given.
const SNARE_NAME: &str = "snare crack";
/// A voice's name typed as nothing, which gives it back its slot's.
const NOTHING_TYPED: &str = "";
/// The first voice of a kit, counted from 1.
const FIRST_VOICE: usize = 1;
/// The places of a song's first, second and third scenes, and of the first row of a list, counted from 0.
const FIRST_PLACE: usize = 0;
const SECOND_PLACE: usize = 1;
const THIRD_PLACE: usize = 2;
/// How many items each list's Add adds in turn.
const ADDED_EACH: usize = 2;
/// The factory groove a test copies: the first after None.
const COPIED_FACTORY_GROOVE: usize = 1;

/// Where the cursor goes after an operation applied with its answers; none where it is refused or goes nowhere.
pub(crate) fn focus_after(
    set: &mut Setlist,
    operation: &Operation,
    target: Target,
    answers: Vec<Answer>,
) -> Option<FocusAfter> {
    apply(set, operation, target, answers).ok()?.focus_after
}

/// A track of a kind added last, by its id.
pub(crate) fn add_track(set: &mut Setlist, kind: TrackType) -> Option<TrackId> {
    let target = Target::NewTrack { after: None, is_drums: kind.is_drum() };
    let answers = if kind.is_drum() { vec![Answer::Word(kind.label())] } else { Vec::new() };
    match focus_after(set, &ADD_TRACK, target, answers)? {
        FocusAfter::Track(id) => Some(id),
        _ => None,
    }
}

/// A scene added last, by its id.
pub(crate) fn add_scene(set: &mut Setlist) -> Option<SceneId> {
    match focus_after(set, &INSERT_SCENE, Target::NewScene { after: None }, Vec::new())? {
        FocusAfter::Scene(id) => Some(id),
        _ => None,
    }
}

/// A pattern of a name added, in no group.
pub(crate) fn add_pattern(set: &mut Setlist, name: &str) -> Option<()> {
    let typed = vec![Answer::Text(name.to_string())];
    apply(set, &ADD_PATTERN, Target::Song, typed).ok().map(|_| ())
}

/// What Arrange's cursor is on, the song stopped.
fn arranged(place: ArrangePlace) -> Target {
    Target::Arranged { place, is_playing: false }
}

/// The song's first cell: its first scene and its first track.
pub(crate) fn first_cell(set: &Setlist) -> Option<(SceneId, TrackId)> {
    let song = set.song(SONG)?;
    Some((song.scenes().first()?.id(), *song.track_ids().first()?))
}

/// The place of a scene among the song's, counted from 0.
fn scene_place(set: &Setlist, scene: SceneId) -> Option<usize> {
    set.song(SONG)?.scene_index(scene)
}

/// The tracks of the song soloed.
fn soloed(set: &Setlist) -> Vec<TrackId> {
    let Some(song) = set.song(SONG) else { return Vec::new() };
    let is_soloed = |id: &TrackId| song.track(*id).is_some_and(|track| track.get(&SOLO));
    song.track_ids().into_iter().filter(is_soloed).collect()
}

/// The patterns the clip of a cell plays; none where the cell is empty.
fn clip_patterns(set: &Setlist, scene: SceneId, track: TrackId) -> Vec<String> {
    let song = set.song(SONG);
    let found = song.and_then(|song| song.scene(song.scene_index(scene)?));
    let clip = found.and_then(|scene| scene.clip_slot(track));
    clip.map(|clip| clip.get(&clip::PATTERNS)).unwrap_or_default()
}

/// A pattern dragged onto the cell of a scene and a track; whether it was taken.
pub(crate) fn drop_on(set: &mut Setlist, scene: SceneId, track: TrackId, pattern: &str) -> bool {
    let place = DropPlace { scene: Some(scene), track: DropTrack::Existing(track) };
    let answers = vec![Answer::Name(pattern.to_string())];
    apply(set, &DROP_PATTERN, Target::Dropped(place), answers).is_ok()
}

#[test]
fn insert_scene_puts_a_new_scene_after_the_one_named_or_last_under_a_new_name() {
    let mut set = one_song_set().expect("a set of one song");
    let (first, _) = first_cell(&set).expect("the first cell");
    let own_name = |set: &Setlist, at| set.song(SONG).expect("the song").scene_own_name(at);
    let taken = vec![own_name(&set, FIRST_PLACE)];
    let last = add_scene(&mut set).expect("a scene added last");
    assert_eq!(scene_place(&set, last), Some(SECOND_PLACE), "added last");
    assert_eq!(own_name(&set, SECOND_PLACE), new_name(MSG_NEW_SCENE_WORD, &taken));
    let after_first = Target::NewScene { after: Some(first) };
    let between = focus_after(&mut set, &INSERT_SCENE, after_first, Vec::new());
    let Some(FocusAfter::Scene(between)) = between else { panic!("the cursor on the new scene") };
    assert_eq!(scene_place(&set, between), Some(SECOND_PLACE), "after the first");
    assert_eq!(scene_place(&set, last), Some(THIRD_PLACE));
    assert_ne!(own_name(&set, SECOND_PLACE), own_name(&set, THIRD_PLACE), "names unlike");
}

#[test]
fn solo_solos_one_track_at_a_time_and_unsolos_a_soloed_one() {
    let mut set = one_song_set().expect("a set of one song");
    let added = add_track(&mut set, TrackType::Normal).expect("a second track");
    let (_, first) = first_cell(&set).expect("the first cell");
    for track in [first, added] {
        apply(&mut set, &SOLO_TRACK, arranged(ArrangePlace::Track(track)), Vec::new())
            .expect("the track soloed");
        assert_eq!(soloed(&set), [track], "only the track soloed last");
    }
    apply(&mut set, &SOLO_TRACK, arranged(ArrangePlace::Track(added)), Vec::new())
        .expect("the track unsoloed");
    assert!(soloed(&set).is_empty(), "a soloed track unsoloed");
    let track = set.song(SONG).and_then(|song| song.track(added)).expect("the track");
    assert_eq!(track.own(&SOLO), None, "an unsoloed track leaves Solo out of the file");
}

#[test]
fn a_pattern_dropped_on_an_empty_cell_makes_a_clip_of_it_and_on_a_clip_plays_alone() {
    let mut set = one_song_set().expect("a set of one song");
    add_pattern(&mut set, RIFF).expect("a riff");
    add_pattern(&mut set, SECOND_RIFF).expect("a second riff");
    let (scene, track) = first_cell(&set).expect("the first cell");
    assert!(drop_on(&mut set, scene, track, RIFF), "dropped on an empty cell");
    assert_eq!(clip_patterns(&set, scene, track), [RIFF]);
    assert!(drop_on(&mut set, scene, track, SECOND_RIFF), "dropped on a clip");
    assert_eq!(clip_patterns(&set, scene, track), [SECOND_RIFF]);
}

#[test]
fn a_scene_or_a_track_dragged_onto_another_takes_its_place_with_the_cursor_on_it() {
    let mut set = one_song_set().expect("a set of one song");
    let added = add_track(&mut set, TrackType::Normal).expect("a second track");
    let (top, first) = first_cell(&set).expect("the first cell");
    let moving = Target::Moving { item: ListedItem::Track(added), onto: ListedItem::Track(first) };
    assert_eq!(focus_after(&mut set, &MOVE, moving, Vec::new()), Some(FocusAfter::Track(added)));
    assert_eq!(set.song(SONG).map(|song| song.track_ids()), Some(vec![added, first]));
    let second = add_scene(&mut set).expect("a second scene");
    let moving = Target::Moving { item: ListedItem::Scene(second), onto: ListedItem::Scene(top) };
    assert_eq!(focus_after(&mut set, &MOVE, moving, Vec::new()), Some(FocusAfter::Scene(second)));
    assert_eq!(scene_place(&set, second), Some(FIRST_PLACE));
}

#[test]
fn a_track_dragged_onto_itself_or_a_scene_changes_nothing() {
    let mut set = one_song_set().expect("a set of one song");
    let (scene, track) = first_cell(&set).expect("the first cell");
    let before = set.clone();
    for onto in [ListedItem::Track(track), ListedItem::Scene(scene)] {
        let moving = Target::Moving { item: ListedItem::Track(track), onto };
        let outcome = apply(&mut set, &MOVE, moving, Vec::new()).expect("not refused");
        assert_eq!(outcome.focus_after, None);
    }
    assert_eq!(set, before);
}

#[test]
fn a_track_dragged_among_tracks_of_the_other_kind_is_refused() {
    let mut set = one_song_set().expect("a set of one song");
    let drums = add_track(&mut set, TrackType::Drum).expect("a drum track");
    let (_, main) = first_cell(&set).expect("the first cell");
    let moving = Target::Moving { item: ListedItem::Track(main), onto: ListedItem::Track(drums) };
    assert!(apply(&mut set, &MOVE, moving, Vec::new()).is_err());
}

#[test]
fn add_on_the_scales_and_grooves_lists_adds_one_named_as_new_and_opens_its_row() {
    let mut set = one_song_set().expect("a set of one song");
    let lists = [
        (&ADD_SCALE, SetSectionWords::SCALES, MSG_NEW_SCALE_WORD),
        (&ADD_GROOVE, SetSectionWords::GROOVES, MSG_NEW_GROOVE_WORD),
    ];
    for (operation, section, word) in lists {
        for _ in 0..ADDED_EACH {
            let expected = new_name(word, &set.names_taken(section));
            let focus = focus_after(&mut set, operation, Target::Song, Vec::new());
            assert_eq!(focus, Some(FocusAfter::NewRow(expected.clone())));
            assert!(set.item(section, &expected).is_some(), "{expected} added");
        }
    }
}

#[test]
fn copy_copies_an_item_under_a_name_from_its_own_saying_so_with_the_cursor_on_it() {
    let mut set = one_song_set().expect("a set of one song");
    add_pattern(&mut set, RIFF).expect("a riff");
    let outcome =
        apply(&mut set, &COPY, listed_pattern(RIFF), Vec::new()).expect("the riff copied");
    let Some(FocusAfter::SidebarRow(copy)) = outcome.focus_after else {
        panic!("the cursor on the copy");
    };
    assert!(set.pattern(&copy).is_some(), "{copy} added");
    let said = named(MSG_COPIED_TO, &[(fill::NAME, copy.as_str().into())]);
    assert_eq!(outcome.status, Some(Status::Told(said)));
}

#[test]
fn copy_copies_a_factory_groove_into_the_set() {
    let mut set = one_song_set().expect("a set of one song");
    let (factory, ..) = FACTORY_GROOVES[COPIED_FACTORY_GROOVE];
    let item = ListedItem::Named { section: SetSectionWords::GROOVES, name: factory.to_string() };
    let target = Target::Listed { item, is_playing: false };
    let Some(FocusAfter::SidebarRow(copy)) = focus_after(&mut set, &COPY, target, Vec::new())
    else {
        panic!("the cursor on the copy");
    };
    assert!(set.groove(&copy).is_some(), "{copy} is the set's");
}

/// A set of one song whose first cell holds a clip of two patterns, and that cell.
fn clip_of_two_patterns() -> Option<(Setlist, ArrangePlace)> {
    let mut set = one_song_set()?;
    add_pattern(&mut set, RIFF)?;
    add_pattern(&mut set, SECOND_RIFF)?;
    let (scene, track) = first_cell(&set)?;
    let cell = ArrangePlace::Cell { scene, track };
    let chosen = vec![Answer::Name(RIFF.to_string())];
    apply(&mut set, &ADD_CLIP, arranged(cell), chosen).ok()?;
    let existing =
        vec![Answer::Word(MSG_EXISTING_PATTERN_CHOICE), Answer::Name(SECOND_RIFF.to_string())];
    apply(&mut set, &ADD_TO_CLIP, arranged(cell), existing).ok()?;
    Some((set, cell))
}

/// The first row of the list a target shows.
fn first_row(list: Target) -> Target {
    Target::Row { list: Box::new(list), row: FIRST_PLACE }
}

#[test]
fn bksp_on_a_clips_pattern_takes_it_out_and_its_last_pattern_is_refused() {
    let (mut set, cell) = clip_of_two_patterns().expect("a clip of two patterns");
    let (scene, track) = first_cell(&set).expect("the first cell");
    assert_eq!(clip_patterns(&set, scene, track), [RIFF, SECOND_RIFF]);
    let row = || first_row(arranged(cell));
    apply(&mut set, &REMOVE_CLIP_PATTERN, row(), Vec::new()).expect("the riff taken out");
    assert_eq!(clip_patterns(&set, scene, track), [SECOND_RIFF]);
    assert!(apply(&mut set, &REMOVE_CLIP_PATTERN, row(), Vec::new()).is_err());
    assert_eq!(clip_patterns(&set, scene, track), [SECOND_RIFF], "the last stays");
}

/// Delete on a pattern no clip plays asks nothing; on a pattern clips play it asks, naming it and counting the clips,
/// and YES takes it out of each: a clip of two patterns keeps the other, a clip of it alone goes.
#[test]
fn deleting_a_pattern_counts_its_clips_and_takes_it_out_a_clip_of_it_alone_going() {
    let (mut set, _) = clip_of_two_patterns().expect("a clip of two patterns");
    let (scene, track) = first_cell(&set).expect("the first cell");
    add_pattern(&mut set, THIRD_RIFF).expect("a pattern no clip plays");
    let unasked = first_prompt(&set, &DELETE, listed_pattern(THIRD_RIFF)).expect("not refused");
    assert!(unasked.is_none(), "a pattern no clip plays is deleted without a question");
    let second = add_scene(&mut set).expect("a second scene");
    assert!(drop_on(&mut set, second, track, RIFF), "a clip of the riff alone");
    let asked = first_prompt(&set, &DELETE, listed_pattern(RIFF)).expect("not refused");
    let asked = asked.expect("a pattern clips play is asked about");
    let what = named(MSG_PATTERN_WHAT, &[(fill::NAME, RIFF.into())]);
    assert_eq!(asked.title, named(MSG_DELETE_QUESTION, &[(fill::WHAT, what.as_str().into())]));
    let two_clips = 2;
    let uses = counted(two_clips, MSG_CLIPS_COUNTED);
    assert_eq!(asked.message, [named(MSG_USED_IN, &[(fill::USES, uses.as_str().into())])]);
    apply(&mut set, &DELETE, listed_pattern(RIFF), vec![Answer::Yes]).expect("YES deletes it");
    assert!(set.pattern(RIFF).is_none());
    assert_eq!(clip_patterns(&set, scene, track), [SECOND_RIFF], "the other pattern stays");
    assert!(clip_patterns(&set, second, track).is_empty(), "the clip of the riff alone goes");
    assert_eq!(set.check_references(), Ok(()), "nothing names the riff");
}

/// A row of a clip's Patterns, by its place, counted from 0.
fn clip_row(cell: ArrangePlace, row: usize) -> Target {
    Target::Row { list: Box::new(arranged(cell)), row }
}

#[test]
fn a_pattern_dropped_on_a_clips_patterns_goes_in_at_the_rows_place_or_after_the_last() {
    let (mut set, cell) = clip_of_two_patterns().expect("a clip of two patterns");
    let (scene, track) = first_cell(&set).expect("the first cell");
    add_pattern(&mut set, THIRD_RIFF).expect("a third riff");
    let third = || vec![Answer::Name(THIRD_RIFF.to_string())];
    let after = focus_after(&mut set, &INSERT_CLIP_PATTERN, clip_row(cell, SECOND_PLACE), third());
    assert_eq!(
        after,
        Some(FocusAfter::PageRow(ListRowId::new(THIRD_RIFF))),
        "the cursor on its row"
    );
    assert_eq!(clip_patterns(&set, scene, track), [RIFF, THIRD_RIFF, SECOND_RIFF]);
    let past_the_last = clip_patterns(&set, scene, track).len();
    apply(&mut set, &INSERT_CLIP_PATTERN, clip_row(cell, past_the_last), third())
        .expect("put in after the last");
    assert_eq!(clip_patterns(&set, scene, track), [RIFF, THIRD_RIFF, SECOND_RIFF, THIRD_RIFF]);
}

#[test]
fn a_row_of_a_clips_patterns_moved_down_or_up_takes_the_place_answered() {
    let (mut set, cell) = clip_of_two_patterns().expect("a clip of two patterns");
    let (scene, track) = first_cell(&set).expect("the first cell");
    add_pattern(&mut set, THIRD_RIFF).expect("a third riff");
    let third = vec![Answer::Name(THIRD_RIFF.to_string())];
    apply(&mut set, &INSERT_CLIP_PATTERN, clip_row(cell, THIRD_PLACE), third).expect("a third row");
    let to = |place: usize| vec![Answer::Number(i64::try_from(place).expect("a small place"))];
    let down =
        focus_after(&mut set, &MOVE_CLIP_PATTERN, clip_row(cell, FIRST_PLACE), to(THIRD_PLACE));
    assert_eq!(down, Some(FocusAfter::PageRow(ListRowId::new(RIFF))), "the cursor on its row");
    assert_eq!(clip_patterns(&set, scene, track), [SECOND_RIFF, THIRD_RIFF, RIFF]);
    apply(&mut set, &MOVE_CLIP_PATTERN, clip_row(cell, THIRD_PLACE), to(FIRST_PLACE))
        .expect("moved up");
    assert_eq!(clip_patterns(&set, scene, track), [RIFF, SECOND_RIFF, THIRD_RIFF]);
}

#[test]
fn bksp_on_more_generators_takes_the_generator_of_the_row_out_of_the_list() {
    let mut set = one_song_set().expect("a set of one song");
    let arp = vec![Answer::Word(generators::ARP)];
    let Some(FocusAfter::NewRow(name)) = focus_after(&mut set, &ADD_GENERATOR, Target::Song, arp)
    else {
        panic!("the arp's row");
    };
    let holder = GeneratorOwner::Scene(SceneRef { index: FIRST_PLACE });
    let list = Target::Generators(holder.clone());
    let listed = vec![Answer::Name(name.clone())];
    apply(&mut set, &LIST_GENERATOR, list.clone(), listed).expect("the arp listed");
    let scope = ReadScope::new(&set, &GLOBAL, SONG).expect("the song");
    assert_eq!(holder.listed(scope), [name]);
    apply(&mut set, &UNLIST_GENERATOR, first_row(list), Vec::new()).expect("the arp taken out");
    let scope = ReadScope::new(&set, &GLOBAL, SONG).expect("the song");
    assert!(holder.listed(scope).is_empty());
}

#[test]
fn a_kits_voice_renamed_as_typed_and_given_back_its_slots_name_when_nothing_is_typed() {
    let mut set = one_song_set().expect("a set of one song");
    let kit = add_track(&mut set, TrackType::Kit).expect("a kit track");
    let owner = SoundOwner::Instrument(InstrumentOwner { song: SONG, track: kit }.key());
    let name_of = |set: &Setlist| {
        let scope = ReadScope::new(set, &GLOBAL, SONG).expect("the song");
        voice_name(&owner.sound_in(scope).expect("the kit's sound"), FIRST_VOICE)
    };
    let slot_name = name_of(&set);
    let rename = |set: &mut Setlist, typed: &str| {
        let target = Target::Voice { owner: owner.clone(), number: FIRST_VOICE };
        focus_after(set, &RENAME_VOICE, target, vec![Answer::Text(typed.to_string())])
    };
    let on_its_name = Some(FocusAfter::TabItem(kit_voice_item(FIRST_VOICE)));
    assert_eq!(rename(&mut set, SNARE_NAME), on_its_name);
    assert_eq!(name_of(&set).as_deref(), Some(SNARE_NAME));
    assert_eq!(rename(&mut set, NOTHING_TYPED), on_its_name);
    assert_eq!(name_of(&set), slot_name, "its slot's name back");
}

#[test]
fn each_operation_of_a_target_it_does_not_take_changes_nothing() {
    let mut set = one_song_set().expect("a set of one song");
    let before = set.clone();
    let operations = [
        &INSERT_SCENE,
        &SOLO_TRACK,
        &DROP_PATTERN,
        &MOVE,
        &COPY,
        &REMOVE_CLIP_PATTERN,
        &INSERT_CLIP_PATTERN,
        &MOVE_CLIP_PATTERN,
        &UNLIST_GENERATOR,
        &RENAME_VOICE,
    ];
    for operation in operations {
        let outcome = apply(&mut set, operation, Target::Group(String::new()), Vec::new());
        assert_eq!(outcome.map(|outcome| outcome.focus_after), Ok(None));
    }
    assert_eq!(set, before);
}
