// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange used by the pointer and the keys as a person uses it: a scene started, another waiting to start, both
//! stopped; a scene looped, a track muted, a scene renamed, each undone; a press that marks its box before it moves;
//! and, while it is used, only the boxes that must change changed, however long the song plays.

use std::collections::BTreeSet;

use llamatron_model::commands::command::Command;
use llamatron_ux::actions::hint;
use llamatron_ux::description::arrange::UiArrangeDescription;
use llamatron_ux::lights::UiLightState;
use llamatron_ux::window::targets::UiTargetId;
use serde::Deserialize;
use serde_json::Value;

use crate::constants::{DOWN, ENTER, LEFT, LOOP, MUTE, RENAME, RIGHT, SINGLE_CLICK, UNDO, UP};
use crate::tour::UiTour;
use crate::UiDoorStep;

/// The name a scene is given.
const RENAMED: &str = "renamed scene";
/// The frames of a stretch of playing watched, and the stretches watched one after another.
const FRAMES: u32 = 40;
const STRETCHES: usize = 5;
/// The frames waited for the lights to show what a press started.
const FRAMES_TO_LIGHT: u32 = 8;
/// The most boxes a move of the cursor changes: the one it leaves and the one it comes to.
const BOXES_OF_A_MOVE: usize = 2;

/// A box of Arrange as the page shows it.
#[derive(Deserialize, Debug)]
pub(crate) struct UiBoxShown {
    pub(crate) target: UiTargetId,
    state: Option<UiLightState>,
    name: Option<String>,
    sign: Option<UiSignColor>,
    has_cursor: bool,
    is_swept: bool,
    passed: u32,
    pub(crate) has_picture: bool,
    time: Option<String>,
}

/// The color a play button's sign is drawn in, by what it is for: the lights' green or their amber.
#[derive(Deserialize, Debug, PartialEq, Clone, Copy)]
enum UiSignColor {
    Green,
    Amber,
}

/// The boxes the page changed over some keys and frames, and how many elements the grid had before and after.
#[derive(Deserialize, Debug)]
struct UiBoxesChanged {
    changed: BTreeSet<i64>,
    elements_before: usize,
    elements_after: usize,
}

/// Whether a press marked its box before it was let go.
#[derive(Deserialize)]
struct UiHeldPlace {
    is_marked: bool,
}

/// Every box of Arrange's grid as the page shows it.
pub(crate) fn boxes(tour: &mut UiTour) -> Vec<UiBoxShown> {
    tour.ask(&UiDoorStep::BoxesShown)
}

/// The box a target names, as the page shows it.
fn box_at(tour: &mut UiTour, target: UiTargetId) -> UiBoxShown {
    let every = boxes(tour);
    let targets: Vec<UiTargetId> = every.iter().map(|shown| shown.target).collect();
    let found = every.into_iter().find(|shown| shown.target == target);
    found.unwrap_or_else(|| panic!("Arrange shows no box {target:?} among {targets:?}"))
}

/// The boxes that play or wait to, as the page shows them.
fn lit_boxes(tour: &mut UiTour) -> BTreeSet<i64> {
    let is_lit = |shown: &UiBoxShown| shown.state.is_some_and(|it| it != UiLightState::Stopped);
    boxes(tour).into_iter().filter(is_lit).map(|shown| shown.target.0.into()).collect()
}

/// The boxes changed over keys pressed and frames gone by.
fn changed(tour: &mut UiTour, keys: &[&str], frames: u32) -> UiBoxesChanged {
    let keys = keys.iter().map(|key| (*key).to_string()).collect();
    tour.ask(&UiDoorStep::BoxesChanged { keys, frames })
}

fn press_button(tour: &mut UiTour, command: Command) {
    let _: Value = tour.ask(&UiDoorStep::Button { hint: hint(command) });
    changed(tour, &[], FRAMES_TO_LIGHT);
}

/// The color of the sign of a play button in a state: green as it plays and as it waits to, amber as it waits to stop,
/// none of the two while it is stopped.
fn sign_color(state: Option<UiLightState>) -> Option<UiSignColor> {
    match state? {
        UiLightState::Playing | UiLightState::Looping | UiLightState::QueuedToStart => {
            Some(UiSignColor::Green)
        }
        UiLightState::QueuedToStop => Some(UiSignColor::Amber),
        _ => None,
    }
}

/// Whether a light says that its box plays.
fn is_playing(state: Option<UiLightState>) -> bool {
    matches!(state, Some(UiLightState::Playing | UiLightState::Looping))
}

pub(crate) fn arrange_is_used_as_a_person_uses_it(tour: &mut UiTour) {
    let arrange = crate::test_arrange();
    a_press_marks_its_box_before_it_moves(tour, &arrange);
    a_move_of_the_cursor_changes_the_two_boxes_alone(tour);
    a_scene_plays_and_another_waits_to_start(tour, &arrange);
    a_scene_loops_and_a_track_is_muted(tour, &arrange);
    a_scene_is_renamed_and_undo_gives_its_name_back(tour, &arrange);
}

/// A press on a track, a scene and a clip marks each before the pointer moves or lets go.
fn a_press_marks_its_box_before_it_moves(tour: &mut UiTour, arrange: &UiArrangeDescription) {
    let track = arrange.tracks().last().map(|track| track.upper.target);
    let scene = arrange.scenes.last();
    let clip = scene.and_then(|row| row.cells.iter().find(|cell| cell.clip.is_some()));
    let places = [track, scene.map(|row| row.header.target), clip.map(|cell| cell.target)];
    for target in places.into_iter().flatten() {
        let pressed: UiHeldPlace = tour.ask(&UiDoorStep::HoldPlace { target });
        tour.expect(pressed.is_marked, format!("a press on {target:?} does not mark it"));
        let shown = box_at(tour, target);
        tour.expect(shown.has_cursor, format!("a press let go leaves {shown:?} unmarked"));
    }
}

/// Each arrow changes the box the cursor leaves and the box it comes to, and no other.
fn a_move_of_the_cursor_changes_the_two_boxes_alone(tour: &mut UiTour) {
    for arrow in [UP, UP, RIGHT, LEFT, DOWN] {
        let moved = changed(tour, &[arrow], 1);
        let is_two = moved.changed.len() <= BOXES_OF_A_MOVE && !moved.changed.is_empty();
        tour.expect(is_two, format!("{arrow} changes {moved:?}"));
    }
}

/// A click on a scene's play button starts it, its box and its clips' lit and swept; another's then waits to start and
/// the first's clips to stop; each frame changes only boxes that play or wait, and the page has no more elements the
/// longer the song plays; the time in its header counts down from its length, which Stop gives it again, darkening
/// every box.
fn a_scene_plays_and_another_waits_to_start(tour: &mut UiTour, arrange: &UiArrangeDescription) {
    let [first, second] = [&arrange.scenes[0], &arrange.scenes[1]];
    tour.click_place(first.header.play, SINGLE_CLICK);
    changed(tour, &[], FRAMES_TO_LIGHT);
    let header = box_at(tour, first.header.target);
    let is_lit = is_playing(header.state) && header.is_swept;
    tour.expect(is_lit, format!("the scene started shows {header:?}"));
    for cell in first.cells.iter().filter(|cell| cell.clip.is_some()) {
        let shown = box_at(tour, cell.target);
        let is_lit = is_playing(shown.state) && shown.is_swept && shown.has_picture;
        tour.expect(is_lit, format!("a clip of the scene started shows {shown:?}"));
        let has_pass_boxes = cell.clip.as_ref().is_some_and(|clip| clip.has_pass_boxes);
        tour.expect((shown.passed > 0) == has_pass_boxes, format!("boxes of passes: {shown:?}"));
    }
    let length = Some(first.header.length_text.as_str());
    let mut times = BTreeSet::new();
    for _ in 0..STRETCHES {
        times.extend(box_at(tour, first.header.target).time);
        // What is lit as a stretch starts and as it ends, a scene perhaps following another within it, and the tracks'
        // headers, whose lights go on and off with their notes.
        let mut lit = lit_boxes(tour);
        let moved = changed(tour, &[], FRAMES);
        lit.extend(lit_boxes(tour));
        lit.extend(arrange.tracks().map(|track| i64::from(track.upper.target.0)));
        tour.expect(moved.changed.is_subset(&lit), format!("frames change {moved:?} of {lit:?}"));
        let is_level = moved.elements_before == moved.elements_after;
        tour.expect(is_level, format!("the page grows as the song plays: {moved:?}"));
    }
    let has_counted = times.len() > 1 && times.iter().all(|time| Some(time.as_str()) <= length);
    tour.expect(has_counted, format!("the scene of {length:?} shows {times:?} as it plays"));
    tour.click_place(second.header.play, SINGLE_CLICK);
    changed(tour, &[], FRAMES_TO_LIGHT);
    let waiting = box_at(tour, second.header.target);
    let is_waiting = waiting.state == Some(UiLightState::QueuedToStart);
    tour.expect(is_waiting || is_playing(waiting.state), format!("the next scene: {waiting:?}"));
    // A track's header has a light alone, and no button.
    let tracks: Vec<UiTargetId> = arrange.tracks().map(|track| track.upper.target).collect();
    let has_sign = |shown: &UiBoxShown| shown.state.is_some() && !tracks.contains(&shown.target);
    for shown in boxes(tour).into_iter().filter(has_sign) {
        let is_its_color = shown.sign == sign_color(shown.state);
        tour.expect(is_its_color, format!("a sign is in the color of no light: {shown:?}"));
    }
    press_button(tour, Command::Stop);
    let lit = boxes(tour).into_iter().find(|shown| is_playing(shown.state) || shown.is_swept);
    tour.expect(lit.is_none(), format!("Stop leaves {lit:?}"));
    let stopped = box_at(tour, first.header.target).time;
    tour.expect(stopped.as_deref() == length, format!("Stop leaves {stopped:?}, not {length:?}"));
}

/// L on a scene loops it, and Stop ends it; M on a track mutes it, and M again gives it back.
fn a_scene_loops_and_a_track_is_muted(tour: &mut UiTour, arrange: &UiArrangeDescription) {
    let scene = arrange.scenes[0].header.target;
    tour.click_place(scene, SINGLE_CLICK);
    changed(tour, &[LOOP], FRAMES_TO_LIGHT);
    let looping = box_at(tour, scene);
    tour.expect(looping.state == Some(UiLightState::Looping), format!("L shows {looping:?}"));
    press_button(tour, Command::Stop);
    let track = arrange.tracks().next().map(|track| track.upper.target);
    let track = track.expect("the tests' set has a track");
    tour.click_place(track, SINGLE_CLICK);
    for state in [UiLightState::Muted, UiLightState::Stopped] {
        changed(tour, &[MUTE], FRAMES_TO_LIGHT);
        let shown = box_at(tour, track);
        tour.expect(shown.state == Some(state), format!("M shows {shown:?}, not {state:?}"));
    }
}

/// N on a scene asks its name, typed and taken by ENTER; Undo gives the name back.
fn a_scene_is_renamed_and_undo_gives_its_name_back(
    tour: &mut UiTour,
    arrange: &UiArrangeDescription,
) {
    let scene = arrange.scenes[0].header.target;
    let before = box_at(tour, scene).name;
    tour.click_place(scene, SINGLE_CLICK);
    tour.press(&[RENAME]);
    let _: Value = tour.ask(&UiDoorStep::TypeBox { text: RENAMED.to_string() });
    tour.press(&[ENTER]);
    let named = box_at(tour, scene).name;
    tour.expect(named.as_deref() == Some(RENAMED), format!("N leaves the scene {named:?}"));
    tour.press(&[UNDO]);
    let after = box_at(tour, scene).name;
    tour.expect(after == before, format!("Undo names the scene {after:?}, not {before:?}"));
}
