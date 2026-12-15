// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The mouse on Arrange and the sidebar, as a person uses it: pressed, moved and let go. Each drag reads Arrange or the
//! page of what it changed, then Undo puts it back as one step.

use llamatron_model::objects::groove::choice::groove_label;
use llamatron_session::input::key::Key;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::labels::{
    PageName, MSG_GROOVES_ITEM_WORD, MSG_GROOVE_LABEL, MSG_SCALES_ITEM_WORD, MSG_SCALE_LABEL,
};
use llamatron_strings::text::messages::{
    MSG_PASTE_CLIP_AMONG_ITS_KIND, MSG_PASTE_TRACK_AMONG_ITS_KIND,
};
use llamatron_strings::text::window::MSG_WINDOW_TAKES_NO_ITEM;

use crate::actions::UiActionId;
use crate::description::arrange::UiArrangeDescription;
use crate::description::page::UiPageDescription;
use crate::testing::constants::{KIT_TRACK, TEST_SCENE, TEST_TRACK};
use crate::testing::UiDescriptionReader;
use crate::window::cursor_place::UiCursorPlace;
use crate::window::input::{UiChosenAction, UiClickCount, UiUserInput};

/// The scene the tests drag onto, by its place from 0: the third, so that one stands between it and the first.
const DROPPED_ON: usize = 2;
/// The most tabs a page is looked through for a field.
const MOST_TABS: usize = 20;

fn arrange(reader: &UiDescriptionReader) -> UiArrangeDescription {
    match reader.page() {
        Some(UiPageDescription::Arrange(arrange)) => arrange.clone(),
        _ => panic!("Arrange is shown"),
    }
}

fn scenes(reader: &UiDescriptionReader) -> Vec<String> {
    arrange(reader).scenes.iter().map(|row| row.header.name.clone()).collect()
}

fn tracks(reader: &UiDescriptionReader) -> Vec<String> {
    arrange(reader).tracks().map(|track| track.name.clone()).collect()
}

fn act(reader: &mut UiDescriptionReader, action: UiActionId) {
    reader.send(UiUserInput::Action(UiChosenAction { action }));
}

/// The cell in a track's column on a scene's row of Arrange, each by the name Arrange shows it by.
fn cell(reader: &UiDescriptionReader, track: &str, scene: &str) -> UiCursorPlace {
    reader.cell(track, scene).expect("Arrange shows the cell")
}

/// The header of a track of Arrange, by the name Arrange shows it by.
fn track_header(reader: &UiDescriptionReader, name: &str) -> UiCursorPlace {
    reader.track_header(name).expect("Arrange shows the track")
}

/// The header of a scene of Arrange, by the name Arrange shows it by.
fn scene_header(reader: &UiDescriptionReader, name: &str) -> UiCursorPlace {
    reader.scene_header(name).expect("Arrange shows the scene")
}

/// A scene added by a click on the `+` under the scenes, its cells empty, by its name.
fn added_scene(reader: &mut UiDescriptionReader) -> String {
    assert!(reader.click_place(&UiCursorPlace::AddScene, UiClickCount::Single));
    scenes(reader).last().cloned().expect("a scene was added")
}

/// The rows the sidebar's list shows in a mode, by name.
fn sidebar_rows(reader: &mut UiDescriptionReader, mode: &str) -> Vec<String> {
    assert!(reader.click_mode(mode));
    let places = reader.sidebar().map(|sidebar| sidebar.list.places()).unwrap_or_default();
    let names = places.into_iter().filter_map(|(_, place)| match place {
        UiCursorPlace::Row(name) => Some(name),
        _ => None,
    });
    names.collect()
}

/// The value a field shows on the page a place of Arrange opens, looked for tab by tab; Arrange shown again after.
fn value_on_page(reader: &mut UiDescriptionReader, place: &UiCursorPlace, label: &str) -> String {
    assert!(reader.click_place(place, UiClickCount::Double));
    let mut value = None;
    for _ in 0..MOST_TABS {
        value = reader.value(label).map(str::to_string);
        if value.is_some() {
            break;
        }
        reader.press(Key::PageDown);
    }
    reader.press(Key::Escape);
    value.unwrap_or_else(|| panic!("the page of {place:?} shows {label}"))
}

/// A scene's header dragged over another scene's row draws the cursor there as a move, and let go, takes that scene's
/// place; Undo puts the scenes back.
#[test]
fn a_scene_dragged_onto_another_takes_its_place_drawn_as_a_move_one_undo_step() {
    let mut reader = UiDescriptionReader::new();
    let before = scenes(&reader);
    let (first, third) = (before[0].clone(), before[DROPPED_ON].clone());
    let dropped_on = cell(&reader, TEST_TRACK, &third);
    let letting_go = reader.carry(&first, &dropped_on).expect("both are shown");
    assert!(arrange(&reader).is_carrying, "the drop place is drawn as a move");
    assert_eq!(reader.cursor(), Some(scene_header(&reader, &third)));
    reader.send(letting_go);
    let moved = scenes(&reader);
    assert_eq!(moved[DROPPED_ON], first, "the scene takes the place of the one it was dropped on");
    assert_eq!(moved[DROPPED_ON - 1], third, "the scenes between close up behind it");
    assert!(!arrange(&reader).is_carrying);
    act(&mut reader, UiActionId::Undo);
    assert_eq!(scenes(&reader), before);
}

/// A track's header dragged onto another of its kind takes its place; onto one of the other kind it is refused, saying
/// why, nothing moved.
#[test]
fn a_track_dragged_onto_another_of_its_kind_takes_its_place_and_onto_the_other_kind_is_refused() {
    let mut reader = UiDescriptionReader::new();
    let before = tracks(&reader);
    let melodic: Vec<&String> = before.iter().filter(|track| *track != KIT_TRACK).collect();
    let (first, last) = (melodic[0].clone(), melodic[melodic.len() - 1].clone());
    let onto_first = track_header(&reader, &first);
    assert!(reader.drag_onto(&last, &onto_first));
    assert_eq!(tracks(&reader).iter().position(|track| *track == last), Some(0));
    act(&mut reader, UiActionId::Undo);
    assert_eq!(tracks(&reader), before);
    let onto_kit = track_header(&reader, KIT_TRACK);
    assert!(reader.drag_onto(&first, &onto_kit));
    assert_eq!(tracks(&reader), before);
    let status = reader.status().expect("the status says why");
    assert!(status.is_refusal && status.text.contains(MSG_PASTE_TRACK_AMONG_ITS_KIND));
}

/// A pattern dragged from the sidebar onto a clip's cell has the clip play it, onto an empty cell makes a clip of it,
/// and onto a track of the other kind is refused, saying why; each drop one undo step.
#[test]
fn a_pattern_dragged_from_the_sidebar_plays_in_the_cell_it_is_dropped_on() {
    let mut reader = UiDescriptionReader::new();
    let empty = added_scene(&mut reader);
    let held = reader.clip(TEST_TRACK, TEST_SCENE).map(|clip| clip.name.clone());
    let kit_pattern = reader.clip(KIT_TRACK, TEST_SCENE).map(|clip| clip.name.clone());
    let kit_pattern = kit_pattern.expect("the kit track plays on the tests' scene");
    let patterns = sidebar_rows(&mut reader, PageName::PATTERNS);
    let other = patterns.iter().find(|name| Some(*name) != held.as_ref() && **name != kit_pattern);
    let other = other.expect("the set has another pattern").clone();
    let onto = cell(&reader, TEST_TRACK, TEST_SCENE);
    assert!(reader.drag_onto(&other, &onto));
    assert_eq!(
        reader.clip(TEST_TRACK, TEST_SCENE).map(|clip| clip.name.clone()),
        Some(other.clone())
    );
    act(&mut reader, UiActionId::Undo);
    assert_eq!(reader.clip(TEST_TRACK, TEST_SCENE).map(|clip| clip.name.clone()), held);
    let onto = cell(&reader, TEST_TRACK, &empty);
    assert!(reader.drag_onto(&other, &onto));
    assert_eq!(reader.clip(TEST_TRACK, &empty).map(|clip| clip.name.clone()), Some(other));
    act(&mut reader, UiActionId::Undo);
    assert!(reader.clip(TEST_TRACK, &empty).is_none());
    let onto = cell(&reader, TEST_TRACK, &empty);
    assert!(reader.drag_onto(&kit_pattern, &onto));
    assert!(reader.clip(TEST_TRACK, &empty).is_none());
    let status = reader.status().expect("the status says why");
    assert!(status.is_refusal && status.text.contains(MSG_PASTE_CLIP_AMONG_ITS_KIND));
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
    act(&mut reader, UiActionId::Undo);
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
    act(&mut reader, UiActionId::Undo);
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
    act(&mut reader, UiActionId::Copy);
    assert!(reader.click_cell(TEST_TRACK, &empty, UiClickCount::Single));
    act(&mut reader, UiActionId::Paste);
    assert_eq!(reader.clip(TEST_TRACK, &empty).map(|clip| clip.name.clone()), held);
}
