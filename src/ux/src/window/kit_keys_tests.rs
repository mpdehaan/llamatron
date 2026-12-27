// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A kit pattern's grid by keys on its Kit tab, on a new set: a hit put, its velocity stepped and taken away,
//! each as the model's own edit and one undo step; H plays the voice; I opens the instrument's page on its Oscillators tab.

use llamatron_document::testing::fixtures;
use llamatron_drawing::drawn::{Primitive, Role};
use llamatron_model::commands::command::Command;
use llamatron_model::commands::operation::{Operation, Target};
use llamatron_model::objects::pattern::hit_edits::{ERASE_HIT, PUT_OR_TAKE_HIT};
use llamatron_model::objects::pattern::kit_hits::{HitVelocity, KitHit, NEW_HIT};
use llamatron_model::objects::pattern::kit_lanes::{KitLane, LANES};
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::pages::pattern_cursor::KitCursorRow;
use llamatron_model::pages::sound_tabs::part_tabs::DRUMS;
use llamatron_session::history::HistoryDirection;
use llamatron_session::input::key::Key;
use llamatron_strings::marks;

use super::arrange_edits_tests::BLANK_PATTERN_KEYS;
use super::pattern_edits_tests::{down_into_drawing, operated, press, set};
use super::tests::choose;
use super::*;
use crate::description::subwindow::UiSubwindowDescription;
use crate::looks::bespoke::pattern::shown_pattern;
use crate::window::tests::type_and_answer;

/// The keys this file presses, each by what it does here.
const HEAR_VOICE_KEY: Key = Key::Character('h');
pub(super) const INSTRUMENT_KEY: Key = Key::Character('i');

/// The web engine's names of the keys the tests press.
const DOWN_KEY: Key = Key::Down;
const UP_KEY: Key = Key::Up;
/// The most voices a kit of the tests holds, past which a walk down its voices gives up.
const MOST_VOICES: usize = 128;
/// How far below the highest velocity a hit is that one step of `]` takes to it.
const LESS_THAN_A_STEP: i64 = 2;
const SPACE_KEY: Key = Key::Space;
const BACKSPACE_KEY: Key = Key::Backspace;

/// Each operation on a kit's voices, by its key, in an order that leaves a hit to act on.
const KIT_KEYS: [(Key, &Operation); 2] =
    [(SPACE_KEY, &PUT_OR_TAKE_HIT), (BACKSPACE_KEY, &ERASE_HIT)];

/// The window on a new set, a blank pattern made by ENTER on its kit track's first cell and opened on its Kit tab, the
/// cursor put in its grid by Down from the tab.
pub(super) fn on_kit() -> UiWindow {
    let mut window = UiWindow::new(SetSession::new(fixtures::empty_set()));
    let song = window.session.document.song();
    let tracks = song.shown_tracks().into_iter().map(|track| track.id());
    let mut kits = tracks.filter(|track| song.track_type(*track) == TrackType::Kit);
    let track = kits.next().expect("a new set has a kit track");
    let scene = song.scenes()[0].id();
    window.session.navigation.trail_mut().top_mut().cursor = Some(Focus::Clip { track, scene });
    press(&mut window, &BLANK_PATTERN_KEYS);
    assert!(window.page_address().is_pattern(), "the new kit pattern's page opens");
    down_into_drawing(&mut window, tabs::KIT);
    window
}

#[test]
fn each_key_of_a_kits_voices_makes_the_models_edit_as_one_undo_step() {
    let mut window = on_kit();
    assert_eq!(window.session.navigation.trail().top().cursor, Some(Focus::GridCell));
    for (key, operation) in KIT_KEYS {
        let before = set(&window);
        let document = &window.session.document;
        let shown = shown_pattern(document, window.session.navigation.trail().top())
            .expect("a pattern's page");
        let target = Target::Hit(shown.page(document).kit_place());
        let expected = operated(&window, operation, target);
        press(&mut window, &[key]);
        assert_eq!(set(&window), expected, "{key:?} makes the model's edit");
        assert_ne!(set(&window), before, "{key:?} changes the hit");
        window.session.step_history(HistoryDirection::Undo);
        assert_eq!(set(&window), before, "{key:?} is one undo step");
        window.session.step_history(HistoryDirection::Redo);
    }
}

#[test]
fn h_plays_the_voice_and_i_opens_the_instrument_on_the_drum() {
    let mut window = on_kit();
    press(&mut window, &[HEAR_VOICE_KEY]);
    assert!(!window.status().is_refusal, "H plays the voice: {}", window.status().text);
    window.perform(choose(Command::Stop));
    press(&mut window, &[INSTRUMENT_KEY]);
    assert!(matches!(window.page_address(), PageAddress::Track { .. }), "I opens a track's page");
    assert_eq!(window.session.navigation.trail().top().tab, Some(DRUMS.at(0)));
}

/// The velocity H plays at (2569 A, 3256): a hit at the Default velocity at the Default velocity of the kit's track,
/// not the velocity last stepped to; a hit of its own velocity at it; no hit at the velocity last stepped to.
#[test]
fn h_plays_a_hit_at_the_default_velocity_at_the_tracks_default_velocity() {
    let mut window = on_kit();
    let heard = |window: &UiWindow| {
        let document = &window.session.document;
        let top = window.session.navigation.trail().top();
        shown_pattern(document, top).expect("a pattern's page").page(document).heard_velocity()
    };
    let track_default = {
        let document = &window.session.document;
        let top = window.session.navigation.trail().top();
        let track =
            shown_pattern(document, top).expect("a pattern's page").page(document).kit_track();
        document.song().default_velocity_of(track)
    };
    let stepped = track_default - KitLane::Velocity.stride();
    window.session.navigation.trail_mut().top_mut().pattern.keep_velocity(stepped);
    assert_eq!(heard(&window), stepped, "no hit plays at the velocity last stepped to");
    press(&mut window, &[SPACE_KEY]);
    assert_eq!(heard(&window), track_default, "a hit at the Default velocity plays at the track's");
    press(&mut window, &[Key::Character(']')]);
    let Some(HitVelocity::Own(own)) = hit(&window).map(|hit| hit.velocity) else {
        panic!("] gives the hit a velocity of its own");
    };
    assert_eq!(heard(&window), own, "a hit of its own velocity plays at it");
}

/// `]` on the Velocity lane of a step with no hit puts a hit with a velocity of its own there (3256).
#[test]
fn a_velocity_stepped_on_a_step_with_no_hit_puts_one() {
    let mut window = on_kit();
    while window.session.navigation.trail().top().pattern.kit().lane() != Some(KitLane::Velocity) {
        press(&mut window, &[DOWN_KEY]);
    }
    assert_eq!(hit(&window), None, "the step has no hit");
    press(&mut window, &[Key::Character(']')]);
    let velocity = hit(&window).map(|hit| hit.velocity);
    assert!(
        matches!(velocity, Some(HitVelocity::Own(_))),
        "a hit of its own velocity: {velocity:?}"
    );
}

/// `[` after a `]` that stopped at the highest velocity gives the hit the velocity it had, as on a gauge.
#[test]
fn a_velocity_stepped_to_the_highest_and_back_is_the_one_the_hit_had() {
    let mut window = on_kit();
    press(&mut window, &[SPACE_KEY]);
    while window.session.navigation.trail().top().pattern.kit().lane().is_none() {
        press(&mut window, &[DOWN_KEY]);
    }
    let (_, highest) = KitLane::Velocity.range();
    let first = highest - LESS_THAN_A_STEP;
    press(&mut window, &[Key::Enter]);
    type_and_answer(&mut window, &first.to_string());
    for (key, velocity) in [(Key::Character(']'), highest), (Key::Character('['), first)] {
        press(&mut window, &[key]);
        let shown = hit(&window).map(|hit| hit.velocity);
        assert_eq!(shown, Some(HitVelocity::Own(velocity)), "after {key:?}");
    }
}

/// The kit's voices and its lanes are one column for the arrows (1492 A): Down from the bottom voice reaches the first
/// lane, where `]` steps the hit's velocity, and Up from it comes back to the bottom voice.
#[test]
fn down_from_the_bottom_voice_reaches_the_lanes_and_up_comes_back() {
    let mut window = on_kit();
    press(&mut window, &[SPACE_KEY]);
    let lane = |window: &UiWindow| window.session.navigation.trail().top().pattern.kit().lane();
    for _ in 0..MOST_VOICES {
        if lane(&window).is_some() {
            break;
        }
        press(&mut window, &[DOWN_KEY]);
    }
    assert_eq!(lane(&window), Some(LANES[0]), "Down reaches the first lane");
    let before = set(&window);
    press(&mut window, &[Key::Character(']')]);
    assert_ne!(set(&window), before, "] on the lane steps the hit's number");
    press(&mut window, &[UP_KEY]);
    assert_eq!(lane(&window), None, "Up from the first lane is back on the voices");
}

/// The lanes show the voice a hit was last put on, not the voice the cursor last passed over (2562): a hit put on the
/// voice above the bottom one, the cursor taken Down past the bottom voice to the lanes, their hit is the one put, its
/// Accent flipped there.
#[test]
fn the_lanes_show_the_voice_a_hit_was_last_put_on() {
    let mut window = on_kit();
    let kit = |window: &UiWindow| window.session.navigation.trail().top().pattern.kit();
    press(&mut window, &[UP_KEY]);
    let put = kit(&window).voice();
    assert_ne!(put, kit_bottom_voice(), "the voice above the bottom one");
    press(&mut window, &[SPACE_KEY]);
    while kit(&window).lane().is_none() {
        press(&mut window, &[DOWN_KEY]);
    }
    assert_eq!(kit(&window).voice(), put, "the lanes show the voice the hit was put on");
    assert!(hit(&window).is_some(), "the lanes reach the hit put");
    press(&mut window, &[DOWN_KEY, SPACE_KEY]);
    assert_eq!(kit(&window).lane(), Some(KitLane::Accent));
    assert!(hit(&window).is_some_and(|hit| hit.accent), "Space on Accent flips the hit put");
}

/// The bottom voice of a kit's grid, where the cursor lands.
fn kit_bottom_voice() -> usize {
    KitCursorRow::Voice(0).voice()
}

/// The lines of the kit's grid as its page draws them.
fn kit_lines(window: &UiWindow) -> Vec<String> {
    let page = window.live_page().expect("the pattern's page");
    page.grid.iter().flat_map(|grid| grid.drawing.lines.clone()).collect()
}

/// The hit under the kit's cursor.
fn hit(window: &UiWindow) -> Option<KitHit> {
    let document = &window.session.document;
    shown_pattern(document, window.session.navigation.trail().top())?.page(document).hit()
}

/// ENTER on the Velocity lane asks the hit's velocity in a box titled as the lane, empty for a hit at the Default
/// velocity; a number in the lane's range is written to the hit as one undo step, and one past either end of it takes
/// that end, with no refusal.
#[test]
fn enter_on_the_velocity_lane_asks_the_number_in_a_box_and_writes_it() {
    let mut window = on_kit();
    press(&mut window, &[SPACE_KEY]);
    while window.session.navigation.trail().top().pattern.kit().lane().is_none() {
        press(&mut window, &[DOWN_KEY]);
    }
    let held = hit(&window).expect("a hit").velocity;
    assert_eq!(held, HitVelocity::Default, "Space puts a hit at the Default velocity");
    press(&mut window, &[Key::Enter]);
    let UiSubwindowDescription::Open { title, text_box: Some(text_box), .. } = &window.subwindow()
    else {
        panic!("ENTER asks in a box");
    };
    assert_eq!(title, KitLane::Velocity.title());
    assert_eq!(text_box.text, String::new(), "the hit has no velocity of its own");
    let (lowest, highest) = KitLane::Velocity.range();
    type_and_answer(&mut window, &lowest.to_string());
    assert_eq!(hit(&window).expect("a hit").velocity, HitVelocity::Own(lowest));
    window.session.step_history(HistoryDirection::Undo);
    assert_eq!(hit(&window).expect("a hit").velocity, held, "the number is one undo step");
    for (past, limit) in [(highest + 1, highest), (lowest - 1, lowest)] {
        press(&mut window, &[Key::Enter]);
        type_and_answer(&mut window, &past.to_string());
        let velocity = hit(&window).expect("a hit").velocity;
        assert_eq!(velocity, HitVelocity::Own(limit), "{past} takes the lane's nearer end");
        assert!(!window.session.status().is_refusal, "{past} shows no refusal");
    }
}

/// A hit put at the Default velocity under the cursor keeps the hard hit's box on its voice, the "?" of an inherited
/// velocity standing only in the Velocity lane.
#[test]
fn a_hit_at_the_default_velocity_under_the_cursor_shows_its_box_and_no_question_mark() {
    let mut window = on_kit();
    press(&mut window, &[SPACE_KEY]);
    assert_eq!(hit(&window).map(|hit| hit.velocity), Some(HitVelocity::Default));
    let page = window.live_page().expect("the pattern's page");
    let mut roles =
        page.grid.iter().flat_map(|grid| grid.drawing.primitives.iter().map(Primitive::role));
    assert!(roles.any(|role| role == Role::HardHit), "the hit's box under the cursor");
    let velocity_lane = KitLane::Velocity.label();
    let marked: Vec<String> = kit_lines(&window)
        .into_iter()
        .filter(|line| line.contains(marks::MSG_INHERITED_CELL))
        .collect();
    assert!(
        marked.iter().all(|line| line.contains(&velocity_lane)),
        "only the Velocity lane shows the mark: {marked:?}"
    );
    assert_eq!(marked.len(), 1, "the Velocity lane shows the mark");
}

/// A hit of a velocity of its own under the cursor shows that velocity on its voice, as in the Velocity lane.
#[test]
fn a_hit_of_its_own_velocity_under_the_cursor_shows_the_number_on_its_voice() {
    let mut window = on_kit();
    press(&mut window, &[SPACE_KEY, Key::Character(']')]);
    let Some(HitVelocity::Own(own)) = hit(&window).map(|hit| hit.velocity) else {
        panic!("] gives the hit a velocity of its own");
    };
    let velocity_lane = KitLane::Velocity.label();
    let number = own.to_string();
    let lines = kit_lines(&window);
    let on_voice = lines
        .iter()
        .filter(|line| !line.contains(&velocity_lane))
        .any(|line| line.contains(&number));
    assert!(on_voice, "the voice shows {number}: {lines:?}");
}

/// A hit at the Default velocity shows "?" in the Velocity lane and the hard hit's box on its voice; Space on the
/// Velocity lane and on the Chance lane of a step with no hit puts one there, as Space on Accent puts an accented one.
#[test]
fn a_hit_at_the_default_velocity_shows_a_question_mark_and_space_on_a_lane_puts_one() {
    let mut window = on_kit();
    press(&mut window, &[SPACE_KEY, Key::Right]);
    let page = window.live_page().expect("the pattern's page");
    let mut roles =
        page.grid.iter().flat_map(|grid| grid.drawing.primitives.iter().map(Primitive::role));
    assert!(roles.any(|role| role == Role::HardHit), "a hard hit's box off the cursor");
    press(&mut window, &[Key::Left]);
    while window.session.navigation.trail().top().pattern.kit().lane().is_none() {
        press(&mut window, &[DOWN_KEY]);
    }
    let velocity_lane = KitLane::Velocity.label();
    let lane_line = kit_lines(&window).into_iter().find(|line| line.contains(&velocity_lane));
    let lane_line = lane_line.expect("the Velocity lane");
    assert!(lane_line.contains(marks::MSG_INHERITED_CELL), "{lane_line}");
    for lane in LANES {
        while window.session.navigation.trail().top().pattern.kit().lane().is_some() {
            press(&mut window, &[UP_KEY]);
        }
        press(&mut window, &[BACKSPACE_KEY]);
        assert_eq!(hit(&window), None, "the hit is taken away");
        while window.session.navigation.trail().top().pattern.kit().lane() != Some(lane) {
            press(&mut window, &[DOWN_KEY]);
        }
        press(&mut window, &[SPACE_KEY]);
        let put = KitHit { accent: lane == KitLane::Accent, ..NEW_HIT };
        assert_eq!(hit(&window), Some(put), "Space on {lane:?} puts a hit");
    }
}
