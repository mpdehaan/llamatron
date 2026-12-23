// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The mouse on Arrange and the sidebar, as a person uses it: pressed, moved and let go. Each drag reads Arrange or the
//! page of what it changed, then Undo puts it back as one step.

use llamatron_model::commands::command::Command;
use llamatron_model::objects::groove::choice::groove_label;
use llamatron_model::objects::song::clip_patterns::DropTrack;
use llamatron_model::pages::lists::ListRowId;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_session::dragging::LandingKind;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::labels::{
    PageName, MSG_GROOVES_ITEM_WORD, MSG_GROOVE_LABEL, MSG_SCALES_ITEM_WORD, MSG_SCALE_LABEL,
};
use llamatron_strings::text::messages::MSG_PASTE_TRACK_AMONG_ITS_KIND;
use llamatron_strings::text::window::MSG_WINDOW_TAKES_NO_ITEM;

use crate::description::arrange::UiArrangeDescription;
use crate::description::drag::UiDragLook;
use crate::description::page::UiPageDescription;
use crate::testing::constants::{KIT_ON_MELODIC_REFUSED, KIT_TRACK, TEST_SCENE, TEST_TRACK};
use crate::testing::UiDescriptionReader;
use crate::window::input::{UiChosenAction, UiClickCount, UiUserInput};

/// The scene the tests drag onto, by its place from 0: the third, so that one stands between it and the first.
const DROPPED_ON: usize = 2;
/// What the status says of a melodic clip let go on the kit track.
const MELODIC_ON_KIT_REFUSED: &str = "melodic patterns cannot be applied to drum kit tracks";
/// The most tabs a page is looked through for a field.
const MOST_TABS: usize = 20;

fn arrange(reader: &UiDescriptionReader) -> UiArrangeDescription {
    match reader.page() {
        Some(UiPageDescription::Arrange(arrange)) => arrange.as_ref().clone(),
        _ => panic!("Arrange is shown"),
    }
}

fn scenes(reader: &UiDescriptionReader) -> Vec<String> {
    arrange(reader).scenes.iter().map(|row| row.header.name.clone()).collect()
}

fn tracks(reader: &UiDescriptionReader) -> Vec<String> {
    arrange(reader).tracks().map(|track| track.name.clone()).collect()
}

fn act(reader: &mut UiDescriptionReader, action: Command) {
    reader.send(UiUserInput::Action(UiChosenAction { action }));
}

/// The cell in a track's column on a scene's row of Arrange, each by the name Arrange shows it by.
fn cell(reader: &UiDescriptionReader, track: &str, scene: &str) -> Focus {
    reader.cell(track, scene).expect("Arrange shows the cell")
}

/// The header of a track of Arrange, by the name Arrange shows it by.
fn track_header(reader: &UiDescriptionReader, name: &str) -> Focus {
    reader.track_header(name).expect("Arrange shows the track")
}

/// The header of a scene of Arrange, by the name Arrange shows it by.
fn scene_header(reader: &UiDescriptionReader, name: &str) -> Focus {
    reader.scene_header(name).expect("Arrange shows the scene")
}

/// A scene added by a click on the `+` under the scenes, its cells empty, by its name.
fn added_scene(reader: &mut UiDescriptionReader) -> String {
    assert!(reader.click_place(&Focus::AddScene, UiClickCount::Single));
    scenes(reader).last().cloned().expect("a scene was added")
}

/// The rows the sidebar's list shows in a mode, by name.
fn sidebar_rows(reader: &mut UiDescriptionReader, mode: &str) -> Vec<String> {
    assert!(reader.click_mode(mode));
    let places = reader.sidebar().map(|sidebar| sidebar.list.places()).unwrap_or_default();
    let names = places.into_iter().filter_map(|(_, place)| match place {
        Focus::Row(row) => Some(row.name().to_string()),
        _ => None,
    });
    names.collect()
}

/// The value a field shows on the page a place of Arrange opens, looked for tab by tab; Arrange shown again after.
fn value_on_page(reader: &mut UiDescriptionReader, place: &Focus, label: &str) -> String {
    assert!(reader.click_place(place, UiClickCount::Double));
    let mut value = None;
    for _ in 0..MOST_TABS {
        value = reader.value(label).map(str::to_string);
        if value.is_some() {
            break;
        }
        reader.press(Key::Tab);
    }
    reader.press(Key::Escape);
    value.unwrap_or_else(|| panic!("the page of {place:?} shows {label}"))
}

/// A scene's header dragged over another scene's row shows a label of its name alone on the pointer, its header as
/// where it came from, and a bar after that scene, where it would land, the cursor staying where it was; let go, it
/// takes that scene's place, the drag gone; Undo puts the scenes back.
#[test]
fn a_scene_dragged_down_onto_another_shows_its_bar_after_it_and_takes_its_place_one_undo_step() {
    let mut reader = UiDescriptionReader::new();
    let before = scenes(&reader);
    let (first, third) = (before[0].clone(), before[DROPPED_ON].clone());
    let cursor = reader.cursor();
    let dropped_on = cell(&reader, TEST_TRACK, &third);
    let letting_go = reader.carry(&first, &dropped_on).expect("both are shown");
    let block = reader.dragged().map(|drag| (drag.look.clone(), drag.name.clone()));
    assert_eq!(
        block,
        Some((UiDragLook::AsItsBox, first.clone())),
        "a scene is drawn as its header"
    );
    assert_eq!(reader.drag_from(), Some(scene_header(&reader, &first)));
    let after_third = (scene_header(&reader, &third), LandingKind::After);
    assert_eq!(
        reader.landing(),
        Some(after_third),
        "the bar stands after the scene under the pointer"
    );
    assert_eq!(reader.cursor(), cursor, "the cursor stays where it was while the drag goes on");
    reader.send(letting_go);
    let moved = scenes(&reader);
    assert_eq!(moved[DROPPED_ON], first, "the scene takes the place of the one it was dropped on");
    assert_eq!(moved[DROPPED_ON - 1], third, "the scenes between close up behind it");
    assert!(reader.dragged().is_none(), "the drag is over once let go");
    act(&mut reader, Command::Undo);
    assert_eq!(scenes(&reader), before);
}

/// A scene's header dragged up over an earlier scene shows its bar before that scene, where it would land.
#[test]
fn a_scene_dragged_up_onto_another_shows_its_bar_before_it() {
    let mut reader = UiDescriptionReader::new();
    let before = scenes(&reader);
    let (first, third) = (before[0].clone(), before[DROPPED_ON].clone());
    let onto_first = scene_header(&reader, &first);
    reader.carry(&third, &onto_first).expect("both are shown");
    assert_eq!(reader.landing(), Some((onto_first, LandingKind::Before)));
}

/// ESC while a scene is dragged puts it back: the drag gone, nothing moved, and letting go after changes nothing;
/// Arrange stays shown.
#[test]
fn escape_puts_a_dragged_scene_back_and_letting_go_after_changes_nothing() {
    let mut reader = UiDescriptionReader::new();
    let before = scenes(&reader);
    let (first, third) = (before[0].clone(), before[DROPPED_ON].clone());
    let dropped_on = scene_header(&reader, &third);
    let letting_go = reader.carry(&first, &dropped_on).expect("both are shown");
    assert!(reader.dragged().is_some(), "the drag is under way");
    reader.press(Key::Escape);
    assert!(reader.dragged().is_none(), "ESC puts the drag back");
    reader.send(letting_go);
    assert_eq!(scenes(&reader), before, "letting go after ESC moves nothing");
    assert!(matches!(reader.page(), Some(UiPageDescription::Arrange(_))), "Arrange stays shown");
}

/// The name of the clip a cell shows, by its track's and its scene's; none where it is empty.
fn clip_name(reader: &UiDescriptionReader, track: &str, scene: &str) -> Option<String> {
    reader.clip(track, scene).map(|clip| clip.name.clone())
}

/// A melodic track of Arrange other than the tests', by its name.
fn another_melodic_track(reader: &UiDescriptionReader) -> String {
    let mut names = tracks(reader);
    names.retain(|name| name != TEST_TRACK && name != KIT_TRACK);
    names.first().cloned().expect("two melodic tracks")
}

/// A clip dragged over an empty cell of its own track or of another of its kind, in its own scene or another, is drawn
/// as its cell on the pointer, an outline on the cell it would land on; let go, it is in that cell alone, the cursor on
/// it; one Undo puts it back.
#[test]
fn a_clip_dragged_onto_an_empty_cell_of_a_track_of_its_kind_moves_there_as_one_undo_step() {
    let mut reader = UiDescriptionReader::new();
    let (other_track, other_scene) = (another_melodic_track(&reader), added_scene(&mut reader));
    let name = clip_name(&reader, TEST_TRACK, TEST_SCENE).expect("the tests' clip");
    let from = cell(&reader, TEST_TRACK, TEST_SCENE);
    let places = [
        (other_track.as_str(), TEST_SCENE),
        (TEST_TRACK, other_scene.as_str()),
        (other_track.as_str(), other_scene.as_str()),
    ];
    for (track, scene) in places {
        let onto = cell(&reader, track, scene);
        let letting_go = reader.carry_place(&from, &onto).expect("both cells are shown");
        let block = reader.dragged().map(|drag| (drag.look.clone(), drag.name.clone()));
        assert_eq!(block, Some((UiDragLook::AsItsBox, name.clone())));
        assert_eq!(reader.drag_from(), Some(from.clone()));
        assert_eq!(reader.landing(), Some((onto.clone(), LandingKind::Onto)));
        reader.send(letting_go);
        assert_eq!(clip_name(&reader, track, scene), Some(name.clone()), "in its new cell");
        assert_eq!(clip_name(&reader, TEST_TRACK, TEST_SCENE), None, "its old cell is empty");
        assert_eq!(reader.cursor(), Some(onto));
        act(&mut reader, Command::Undo);
        assert_eq!(clip_name(&reader, track, scene), None, "one step of Undo");
        assert_eq!(clip_name(&reader, TEST_TRACK, TEST_SCENE), Some(name.clone()));
    }
}

/// A clip let go on an empty cell of a track of another kind is refused, saying why, and one let go on a cell that has
/// a clip, on its own or on any other place of Arrange changes nothing; none of them shows where it would land.
#[test]
fn a_clip_dragged_onto_another_kinds_track_is_refused_and_onto_a_clip_changes_nothing() {
    let mut reader = UiDescriptionReader::new();
    let scene = added_scene(&mut reader);
    let from = cell(&reader, TEST_TRACK, TEST_SCENE);
    let other_track = another_melodic_track(&reader);
    let before = arrange(&reader).scenes;
    let next = before[1].header.name.clone();
    assert!(clip_name(&reader, TEST_TRACK, &next).is_some(), "the next scene has a clip there");
    let nowhere = [
        cell(&reader, TEST_TRACK, &next),
        from.clone(),
        scene_header(&reader, &scene),
        track_header(&reader, &other_track),
        melodic_plus(&reader),
        new_scene_cell(&reader, TEST_TRACK),
        cell(&reader, KIT_TRACK, &scene),
    ];
    for onto in &nowhere {
        let letting_go = reader.carry_place(&from, onto).expect("both places are shown");
        assert_eq!(reader.landing(), None, "{onto:?}");
        reader.send(letting_go);
        assert_eq!(arrange(&reader).scenes, before, "{onto:?}");
    }
    let status = reader.status().expect("the status says why the last was refused");
    assert_eq!((status.is_refusal, status.text.as_str()), (true, MELODIC_ON_KIT_REFUSED));
}

/// ESC puts a dragged clip back, letting go after changes nothing; a press moved off an empty cell drags nothing.
#[test]
fn escape_puts_a_dragged_clip_back_and_an_empty_cell_cannot_be_dragged() {
    let mut reader = UiDescriptionReader::new();
    let scene = added_scene(&mut reader);
    let before = arrange(&reader).scenes;
    let [clip, empty] = [TEST_SCENE, &scene].map(|scene| cell(&reader, TEST_TRACK, scene));
    let letting_go = reader.carry_place(&clip, &empty).expect("both cells are shown");
    reader.press(Key::Escape);
    assert!(reader.dragged().is_none(), "ESC puts the drag back");
    reader.send(letting_go);
    assert_eq!(arrange(&reader).scenes, before);
    let letting_go = reader.carry_place(&empty, &clip).expect("both cells are shown");
    assert!(reader.dragged().is_none(), "an empty cell has no clip to drag");
    reader.send(letting_go);
    assert_eq!(arrange(&reader).scenes, before);
}

/// A track's header dragged onto another of its kind shows its kind's icon and its name on the pointer and a bar
/// before that track, and let go takes its place; over one of the other kind nothing shows where it would land, and
/// let go there it is refused, saying why, nothing moved.
#[test]
fn a_track_dragged_onto_another_of_its_kind_takes_its_place_and_onto_the_other_kind_is_refused() {
    let mut reader = UiDescriptionReader::new();
    let before = tracks(&reader);
    let melodic: Vec<&String> = before.iter().filter(|track| *track != KIT_TRACK).collect();
    let (first, last) = (melodic[0].clone(), melodic[melodic.len() - 1].clone());
    let onto_first = track_header(&reader, &first);
    let letting_go = reader.carry(&last, &onto_first).expect("both are shown");
    let header = arrange(&reader).tracks().find(|track| track.name == last).cloned();
    let icon = header.map(|header| header.kind_icon());
    let block = reader.dragged().map(|drag| (drag.look.clone(), drag.icon, drag.name.clone()));
    assert_eq!(
        block,
        Some((UiDragLook::AsItsBox, icon, last.clone())),
        "a track is drawn as its header, by its kind's icon and its name"
    );
    assert_eq!(reader.landing(), Some((onto_first, LandingKind::Before)));
    reader.send(letting_go);
    assert_eq!(tracks(&reader).iter().position(|track| *track == last), Some(0));
    act(&mut reader, Command::Undo);
    assert_eq!(tracks(&reader), before);
    let onto_kit = track_header(&reader, KIT_TRACK);
    let letting_go = reader.carry(&first, &onto_kit).expect("both are shown");
    assert!(
        reader.dragged().is_some_and(|drag| drag.landing.is_none()),
        "nothing shows where it cannot land"
    );
    reader.send(letting_go);
    assert_eq!(tracks(&reader), before);
    let status = reader.status().expect("the status says why");
    assert!(status.is_refusal && status.text.contains(MSG_PASTE_TRACK_AMONG_ITS_KIND));
}

/// A pattern dragged from the sidebar shows a clip of it on the pointer, its row's icon and name and its picture, its
/// row as where it came from, and an outline on the cell it would land on, the keys still the sidebar's; over a cell of
/// the other kind's track nothing shows where it would land.
#[test]
fn a_pattern_dragged_from_the_sidebar_shows_its_row_and_the_cell_it_would_land_on() {
    let mut reader = UiDescriptionReader::new();
    let (melodic, kit) = melodic_and_kit_patterns(&mut reader);
    let onto = cell(&reader, TEST_TRACK, TEST_SCENE);
    reader.carry(&melodic, &onto).expect("the row and the cell are shown");
    let rows = reader.sidebar().map(|sidebar| sidebar.list.rows.clone()).unwrap_or_default();
    let icon = rows.iter().find(|row| row.name() == melodic).and_then(|row| row.icon);
    let block = reader.dragged().map(|drag| (drag.look.clone(), drag.icon, drag.name.clone()));
    let as_a_clip = UiDragLook::AsAClip { picture: Some(melodic.clone()) };
    assert_eq!(block, Some((as_a_clip, icon, melodic.clone())), "the block is a clip of the row");
    assert_eq!(reader.drag_from(), Some(Focus::Row(ListRowId::new(&melodic))));
    assert_eq!(reader.landing(), Some((onto.clone(), LandingKind::Onto)));
    assert!(reader.sidebar_cursor().is_some(), "the sidebar keeps the keys while the drag goes on");
    reader.press(Key::Escape);
    reader.carry(&kit, &onto).expect("the row and the cell are shown");
    assert!(
        reader.dragged().is_some_and(|drag| drag.landing.is_none()),
        "nothing shows where it cannot land"
    );
}

/// A clip's play button is part of the clip to a drag: a pattern over it would land on the clip, and let go there the
/// clip plays it.
#[test]
fn a_pattern_dropped_on_a_clips_play_button_lands_on_the_clip() {
    let mut reader = UiDescriptionReader::new();
    let (other, _) = melodic_and_kit_patterns(&mut reader);
    let onto = cell(&reader, TEST_TRACK, TEST_SCENE);
    let letting_go = reader.carry_onto_play_button(&other, TEST_TRACK, TEST_SCENE);
    assert_eq!(reader.landing(), Some((onto, LandingKind::Onto)));
    reader.send(letting_go.expect("the row and the clip are shown"));
    assert_eq!(reader.clip(TEST_TRACK, TEST_SCENE).map(|clip| clip.name.clone()), Some(other));
}

/// A pattern dragged from the sidebar onto a clip's cell has the clip play it, onto an empty cell makes a clip of it,
/// and onto a track of the other kind is refused, saying why; each drop one undo step.
#[test]
fn a_pattern_dragged_from_the_sidebar_plays_in_the_cell_it_is_dropped_on() {
    let mut reader = UiDescriptionReader::new();
    let empty = added_scene(&mut reader);
    let held = reader.clip(TEST_TRACK, TEST_SCENE).map(|clip| clip.name.clone());
    let (other, kit_pattern) = melodic_and_kit_patterns(&mut reader);
    let onto = cell(&reader, TEST_TRACK, TEST_SCENE);
    assert!(reader.drag_onto(&other, &onto));
    assert_eq!(
        reader.clip(TEST_TRACK, TEST_SCENE).map(|clip| clip.name.clone()),
        Some(other.clone())
    );
    act(&mut reader, Command::Undo);
    assert_eq!(reader.clip(TEST_TRACK, TEST_SCENE).map(|clip| clip.name.clone()), held);
    let onto = cell(&reader, TEST_TRACK, &empty);
    assert!(reader.drag_onto(&other, &onto));
    assert_eq!(reader.clip(TEST_TRACK, &empty).map(|clip| clip.name.clone()), Some(other));
    act(&mut reader, Command::Undo);
    assert!(reader.clip(TEST_TRACK, &empty).is_none());
    let onto = cell(&reader, TEST_TRACK, &empty);
    assert!(reader.drag_onto(&kit_pattern, &onto));
    assert!(reader.clip(TEST_TRACK, &empty).is_none());
    let status = reader.status().expect("the status says why");
    assert_eq!((status.is_refusal, status.text.as_str()), (true, KIT_ON_MELODIC_REFUSED));
}

/// A melodic pattern the tests' track does not play and the kit track's pattern, by name, with the sidebar's Patterns
/// shown.
fn melodic_and_kit_patterns(reader: &mut UiDescriptionReader) -> (String, String) {
    let held = reader.clip(TEST_TRACK, TEST_SCENE).map(|clip| clip.name.clone());
    let kit = reader.clip(KIT_TRACK, TEST_SCENE).map(|clip| clip.name.clone());
    let kit = kit.expect("the kit track plays on the tests' scene");
    let patterns = sidebar_rows(reader, PageName::PATTERNS);
    let melodic = patterns.into_iter().find(|name| Some(name) != held.as_ref() && *name != kit);
    (melodic.expect("the set has another pattern"), kit)
}

/// The one name of a list after a change that the list before it did not hold.
fn added_name(before: &[String], after: &[String]) -> String {
    after.iter().find(|name| !before.contains(name)).expect("one name added").clone()
}

/// The `+` cell that adds a melodic track on the tests' scene's row.
fn melodic_plus(reader: &UiDescriptionReader) -> Focus {
    let Focus::SceneHeader(scene) = scene_header(reader, TEST_SCENE) else { unreachable!() };
    Focus::AddTrack { is_drums: false, scene: Some(scene) }
}

/// The cell of the row that adds a scene under a track's column, by the track's name.
fn new_scene_cell(reader: &UiDescriptionReader, track: &str) -> Focus {
    let Focus::TrackHeader { track: id, half: TrackHalf::Track } = track_header(reader, track)
    else {
        unreachable!()
    };
    Focus::NewSceneCell(DropTrack::Existing(id))
}

/// A pattern dropped on a `+` column's cell of a scene's row adds a track of the pattern's kind whose clip in that
/// scene plays it, the cursor on that clip; Undo takes the track away.
#[test]
fn a_pattern_dropped_on_a_plus_cell_adds_a_track_of_its_kind_playing_it() {
    let mut reader = UiDescriptionReader::new();
    let (melodic, _) = melodic_and_kit_patterns(&mut reader);
    let before = tracks(&reader);
    let onto = melodic_plus(&reader);
    assert!(reader.drag_onto(&melodic, &onto));
    let after = tracks(&reader);
    assert_eq!(after.len(), before.len() + 1, "one track added");
    let added = added_name(&before, &after);
    let clip = reader.clip(&added, TEST_SCENE).map(|clip| clip.name.clone());
    assert_eq!(clip, Some(melodic), "its clip plays the pattern dropped");
    assert_eq!(reader.cursor(), Some(cell(&reader, &added, TEST_SCENE)));
    act(&mut reader, Command::Undo);
    assert_eq!(tracks(&reader), before, "one undo step");
}

/// A pattern dropped on the `+` cell of the other kind's tracks is refused, saying why, nothing added.
#[test]
fn a_pattern_dropped_on_the_other_kinds_plus_cell_is_refused() {
    let mut reader = UiDescriptionReader::new();
    let (_, kit) = melodic_and_kit_patterns(&mut reader);
    let before = tracks(&reader);
    let onto = melodic_plus(&reader);
    assert!(reader.drag_onto(&kit, &onto));
    assert_eq!(tracks(&reader), before, "no track added");
    let status = reader.status().expect("the status says why");
    assert_eq!((status.is_refusal, status.text.as_str()), (true, KIT_ON_MELODIC_REFUSED));
}

/// A pattern dropped under a track on the row that adds a scene, its cell outlined while carried there, adds a scene
/// whose clip on that track plays it; Undo takes the scene away.
#[test]
fn a_pattern_dropped_under_a_track_on_the_row_that_adds_a_scene_plays_in_a_new_scene() {
    let mut reader = UiDescriptionReader::new();
    let (melodic, _) = melodic_and_kit_patterns(&mut reader);
    let before = scenes(&reader);
    let onto = new_scene_cell(&reader, TEST_TRACK);
    let letting_go = reader.carry(&melodic, &onto).expect("the row's cell is shown while carrying");
    assert_eq!(
        reader.landing(),
        Some((onto, LandingKind::Onto)),
        "the cell is outlined while carried there"
    );
    reader.send(letting_go);
    let after = scenes(&reader);
    assert_eq!(after.len(), before.len() + 1, "one scene added");
    let added = after.last().expect("the new scene is last").clone();
    let clip = reader.clip(TEST_TRACK, &added).map(|clip| clip.name.clone());
    assert_eq!(clip, Some(melodic), "its clip plays the pattern dropped");
    act(&mut reader, Command::Undo);
    assert_eq!(scenes(&reader), before, "one undo step");
}

/// A pattern dropped where the row that adds a scene crosses a `+` column adds both a scene and a track of its kind,
/// the new clip playing it; one Undo takes both away.
#[test]
fn a_pattern_dropped_where_the_new_scene_row_crosses_a_plus_column_adds_a_scene_and_a_track() {
    let mut reader = UiDescriptionReader::new();
    let (melodic, _) = melodic_and_kit_patterns(&mut reader);
    let (scenes_before, tracks_before) = (scenes(&reader), tracks(&reader));
    let onto = Focus::NewSceneCell(DropTrack::New { is_drums: false });
    assert!(reader.drag_onto(&melodic, &onto));
    let (scenes_after, tracks_after) = (scenes(&reader), tracks(&reader));
    let scene = scenes_after.last().expect("the new scene is last").clone();
    let track = added_name(&tracks_before, &tracks_after);
    assert_eq!(scenes_after.len(), scenes_before.len() + 1, "one scene added");
    assert_eq!(reader.clip(&track, &scene).map(|clip| clip.name.clone()), Some(melodic));
    act(&mut reader, Command::Undo);
    assert_eq!((scenes(&reader), tracks(&reader)), (scenes_before, tracks_before), "one undo step");
}

/// The cells of the row that adds a scene take no click, being only for a drag; a pattern of the other kind dropped
/// there is refused, no scene added, the cursor then on the row's `+`.
#[test]
fn the_new_scene_rows_cells_take_only_a_drop_and_a_refused_one_leaves_the_cursor_on_its_plus() {
    let mut reader = UiDescriptionReader::new();
    let (_, kit) = melodic_and_kit_patterns(&mut reader);
    let onto = new_scene_cell(&reader, TEST_TRACK);
    assert!(reader.click_place(&onto, UiClickCount::Single));
    assert_ne!(reader.cursor(), Some(onto.clone()), "a click puts no cursor there");
    let before = scenes(&reader);
    assert!(reader.drag_onto(&kit, &onto));
    assert_eq!(scenes(&reader), before, "no scene added");
    let status = reader.status().expect("the status says why");
    assert_eq!((status.is_refusal, status.text.as_str()), (true, KIT_ON_MELODIC_REFUSED));
    assert_eq!(reader.cursor(), Some(Focus::AddScene));
}

/// A groove dragged from the sidebar onto a scene's header sets the scene's Groove, which its page then shows; onto a
/// clip, which takes no groove, it is refused, saying why.
#[test]
fn a_groove_dragged_onto_a_scene_sets_its_groove_and_onto_a_clip_is_refused() {
    let mut reader = UiDescriptionReader::new();
    let scene = scene_header(&reader, TEST_SCENE);
    let before = value_on_page(&mut reader, &scene, MSG_GROOVE_LABEL);
    let grooves = sidebar_rows(&mut reader, PageName::GROOVES);
    let other = grooves.iter().find(|groove| groove_label(groove) != before);
    let last = other.expect("the set has a groove the scene does not play").clone();
    assert!(reader.drag_onto(&last, &scene));
    let set = value_on_page(&mut reader, &scene, MSG_GROOVE_LABEL);
    assert_ne!(set, before, "the scene plays the groove dropped on it");
    act(&mut reader, Command::Undo);
    assert_eq!(value_on_page(&mut reader, &scene, MSG_GROOVE_LABEL), before);
    let onto = cell(&reader, TEST_TRACK, TEST_SCENE);
    assert!(reader.drag_onto(&last, &onto));
    let refusal = named(MSG_WINDOW_TAKES_NO_ITEM, &[(fill::WHAT, MSG_GROOVES_ITEM_WORD.into())]);
    assert_eq!(reader.status().map(|status| status.text.clone()), Some(refusal));
}

/// A scale dragged from the sidebar onto a clip sets the clip's Scale, its page then showing it, one undo step; onto a
/// track's header, where no scale is set, it is refused.
#[test]
fn a_scale_dragged_onto_a_clip_sets_its_scale_and_onto_a_track_is_refused() {
    let mut reader = UiDescriptionReader::new();
    let clip = cell(&reader, TEST_TRACK, TEST_SCENE);
    let before = value_on_page(&mut reader, &clip, MSG_SCALE_LABEL);
    let scales = sidebar_rows(&mut reader, PageName::SCALES);
    let scale = scales.first().expect("the set has a scale").clone();
    assert!(reader.drag_onto(&scale, &clip));
    assert!(value_on_page(&mut reader, &clip, MSG_SCALE_LABEL).contains(&scale));
    act(&mut reader, Command::Undo);
    assert_eq!(value_on_page(&mut reader, &clip, MSG_SCALE_LABEL), before);
    let onto_track = track_header(&reader, TEST_TRACK);
    assert!(reader.drag_onto(&scale, &onto_track));
    let refusal = named(MSG_WINDOW_TAKES_NO_ITEM, &[(fill::WHAT, MSG_SCALES_ITEM_WORD.into())]);
    assert_eq!(reader.status().map(|status| status.text.clone()), Some(refusal));
}

/// The Edit menu's Copy and Paste act on what a click put the cursor on: a clip copied from its cell pastes into an
/// empty one clicked after.
#[test]
fn copy_and_paste_act_on_the_clip_a_click_chose() {
    let mut reader = UiDescriptionReader::new();
    let empty = added_scene(&mut reader);
    let held = reader.clip(TEST_TRACK, TEST_SCENE).map(|clip| clip.name.clone());
    assert!(reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Single));
    act(&mut reader, Command::Copy);
    assert!(reader.click_cell(TEST_TRACK, &empty, UiClickCount::Single));
    act(&mut reader, Command::Paste);
    assert_eq!(reader.clip(TEST_TRACK, &empty).map(|clip| clip.name.clone()), held);
}
