// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A kit pattern's grid by keys on its Kit tab, on a new set: a hit put, its velocity stepped and taken away, each one
//! undo step; H plays the drum; and the lanes under the drums, which show the hits of one drum.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::testing::fixtures;
use llamatron_drawing::drawn::Role;
use llamatron_math::Rational;
use llamatron_model::objects::pattern::kit_lanes::{KitLane, LANES};
use llamatron_model::objects::song::DEFAULT_VELOCITY;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_session::input::key::Key;

use super::arrange_edits_tests::BLANK_PATTERN_KEYS;
use super::roll_keys_tests::cursor_cell;
use super::UiWindow;
use crate::testing::constants::{REDO_KEY, UNDO_KEY};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;

const HEAR_DRUM_KEY: Key = Key::Character('h');
const LOUDER_KEY: Key = Key::Character(']');
const QUIETER_KEY: Key = Key::Character('[');
/// The most rows Down passes from the highest drum of a kit to the last of its lanes.
const MOST_ROWS_DOWN: usize = 128;
/// How far below the highest velocity a hit is that one step of `]` takes to it.
const LESS_THAN_A_STEP: i64 = 2;
/// Two velocities a song's Default velocity is set to, each quieter than the one before.
pub(super) const QUIETER: i64 = 64;
const QUIETEST: i64 = 32;

/// The Kit of a blank pattern made by ENTER on the first cell of a new set's kit track, the cursor on the lowest drum.
/// What plays is on a clock that stays where it is.
pub(super) fn kit() -> UiDescriptionReader {
    let document = fixtures::empty_set();
    let song = document.song();
    let tracks = song.shown_tracks();
    let kit = tracks.into_iter().find(|track| song.track_type(track.id()) == TrackType::Kit);
    let track = kit.expect("a new set has a kit track").name();
    let mut reader = UiDescriptionReader::from_document_on_clock(document, &TestClock::default());
    let scene = reader.scene_names()[0].clone();
    reader.click_cell(&track, &scene, UiClickCount::Single);
    for key in BLANK_PATTERN_KEYS {
        reader.press(key);
    }
    assert!(reader.is_cursor_in_drawing(), "the new pattern's Kit opens");
    reader
}

/// Down pressed until the cursor is in a lane under the drums.
pub(super) fn to_lane(reader: &mut UiDescriptionReader, lane: KitLane) {
    for _ in 0..MOST_ROWS_DOWN {
        if cursor_cell(reader).0 == lane.label() {
            return;
        }
        reader.press(Key::Down);
    }
    panic!("Down never reaches {lane:?}");
}

/// What each lane shows on a step.
pub(super) fn lane_values(
    reader: &UiDescriptionReader,
    step: usize,
) -> [Option<String>; LANES.len()] {
    LANES.map(|lane| reader.pattern_grid().cell_text(lane.label(), step))
}

/// The velocity that its lane shows on the cursor's step; none where it has no hit.
fn velocity(reader: &UiDescriptionReader) -> Option<i64> {
    let [velocity, ..] = lane_values(reader, cursor_cell(reader).1);
    Rational::parse_whole(&velocity?).ok()
}

/// The drums and the steps with a hit.
fn hits(reader: &UiDescriptionReader) -> Vec<(String, usize)> {
    let shown = reader.pattern_grid().notes(Role::Note);
    shown.into_iter().map(|(drum, step, _)| (drum, step)).collect()
}

#[test]
fn space_puts_a_hit_and_bksp_takes_it_away_each_as_one_undo_step() {
    let mut reader = kit();
    let cell = cursor_cell(&reader);
    for (key, expected) in [(Key::Space, vec![cell]), (Key::Backspace, Vec::new())] {
        let before = reader.saved_set();
        reader.press(key);
        assert_eq!(hits(&reader), expected, "{key:?}");
        reader.press(UNDO_KEY);
        assert_eq!(reader.saved_set(), before, "{key:?} is one undo step");
        reader.press(REDO_KEY);
    }
}

#[test]
fn h_plays_the_drum() {
    let mut reader = kit();
    reader.press(HEAR_DRUM_KEY);
    let said = reader.status().filter(|status| status.is_refusal);
    assert_eq!(said, None, "H plays the drum");
    assert!(reader.is_heard());
}

/// Set the current song's Default velocity.
pub(super) fn set_default_velocity(window: &mut UiWindow, velocity: i64) {
    let song = window.session.document.current_song_name().to_string();
    window.session.document.change_set(|set| {
        let song = set.song_mut(&song).expect("the current song");
        song.set(&DEFAULT_VELOCITY, Some(velocity)).expect("a velocity MIDI allows");
    });
}

/// The velocity H plays at: a step with no hit at the song's Default velocity, and a hit at its own, which the song's
/// changed leaves as it is.
#[test]
fn h_plays_a_hit_at_its_velocity_and_a_step_with_none_at_the_songs_default_velocity() {
    let mut reader = kit();
    let heard = |reader: &mut UiDescriptionReader| {
        reader.press(HEAR_DRUM_KEY);
        reader.heard_velocity()
    };
    let set_default = |reader: &mut UiDescriptionReader, velocity| {
        reader.change_window(|window| set_default_velocity(window, velocity));
    };
    set_default(&mut reader, QUIETER);
    assert_eq!(heard(&mut reader), QUIETER, "no hit plays at the song's");
    reader.press(Key::Space);
    set_default(&mut reader, QUIETEST);
    assert_eq!(heard(&mut reader), QUIETER, "a hit plays at the velocity it was put at");
    reader.press(Key::Backspace);
    assert_eq!(heard(&mut reader), QUIETEST, "no hit plays at the song's as it is now");
}

/// `]` on the Velocity lane of a step with no hit puts a hit there, a step over the velocity of a new hit.
#[test]
fn a_velocity_stepped_on_a_step_with_no_hit_puts_one() {
    let (mut reader, mut plain) = (kit(), kit());
    let cell = cursor_cell(&reader);
    plain.press(Key::Space);
    to_lane(&mut reader, KitLane::Velocity);
    assert_eq!(hits(&reader), [], "the step has no hit");
    reader.press(LOUDER_KEY);
    assert_eq!(hits(&reader), [cell]);
    assert!(velocity(&reader) > velocity(&plain), "a hit over a new one's velocity");
}

/// `[` after a `]` that stopped at the highest velocity gives the hit the velocity it had, as on a gauge.
#[test]
fn a_velocity_stepped_to_the_highest_and_back_is_the_one_the_hit_had() {
    let mut reader = kit();
    reader.press(Key::Space);
    to_lane(&mut reader, KitLane::Velocity);
    let (_, highest) = KitLane::Velocity.range();
    let first = highest - LESS_THAN_A_STEP;
    answer_velocity(&mut reader, first);
    for (key, expected) in [(LOUDER_KEY, highest), (QUIETER_KEY, first)] {
        reader.press(key);
        assert_eq!(velocity(&reader), Some(expected), "after {key:?}");
    }
}

/// ENTER on the Velocity lane, a velocity typed in the box it opens, and ENTER.
fn answer_velocity(reader: &mut UiDescriptionReader, velocity: i64) {
    reader.press(Key::Enter);
    reader.type_in_box(&velocity.to_string());
    reader.press(Key::Enter);
}

/// The kit's drums and its lanes are one column for the arrows (1492 A): Down from the lowest drum reaches the first
/// lane, where `]` steps the hit's velocity, and Up from it comes back to the lowest drum.
#[test]
fn down_from_the_lowest_drum_reaches_the_lanes_and_up_comes_back() {
    let mut reader = kit();
    reader.press(Key::Space);
    let (lowest, step) = cursor_cell(&reader);
    reader.arrow_to(Key::Down, (KitLane::Velocity.label(), step));
    let before = velocity(&reader);
    reader.press(LOUDER_KEY);
    assert!(velocity(&reader) > before, "] on the lane steps the hit's number");
    reader.arrow_to(Key::Up, (lowest.as_str(), step));
}

/// The lanes show the drum a hit was last put on, not the drum the cursor last passed over (2562): a hit put on the
/// drum above the lowest one, the cursor taken Down past the lowest drum to the lanes, their hit is the one put, its
/// Accent flipped there; the mark beside the drums' names is at that drum.
#[test]
fn the_lanes_show_the_drum_a_hit_was_last_put_on() {
    let mut reader = kit();
    let (lowest, step) = cursor_cell(&reader);
    reader.press(Key::Up);
    let put = cursor_cell(&reader).0;
    assert_ne!(put, lowest, "the drum above the lowest one");
    reader.press(Key::Space);
    to_lane(&mut reader, KitLane::Velocity);
    assert_eq!(reader.pattern_grid().marked_row(), Some(put), "the mark is at the drum");
    let [velocity_before, accent_before, chance_before] = lane_values(&reader, step);
    assert!(velocity(&reader).is_some(), "the lanes reach the hit put");
    reader.arrow_to(Key::Down, (KitLane::Accent.label(), step));
    reader.press(Key::Space);
    let [velocity, accent, chance] = lane_values(&reader, step);
    assert_ne!(accent, accent_before, "Space on Accent flips the accent of the hit put");
    assert_eq!((velocity, chance), (velocity_before, chance_before), "and nothing else of it");
}

/// ENTER on the Velocity lane asks the hit's velocity in a box titled as the lane, showing the velocity it has; a number
/// in the lane's range is written to the hit as one undo step, and one past either end of it takes that end, with no
/// refusal.
#[test]
fn enter_on_the_velocity_lane_asks_the_number_in_a_box_and_writes_it() {
    let mut reader = kit();
    reader.press(Key::Space);
    to_lane(&mut reader, KitLane::Velocity);
    let first = velocity(&reader).expect("a hit");
    reader.press(Key::Enter);
    assert_eq!(reader.subwindow_title(), Some(KitLane::Velocity.title()));
    assert_eq!(reader.box_text(), Some(first.to_string().as_str()), "the hit's velocity");
    reader.press(Key::Escape);
    let (lowest, highest) = KitLane::Velocity.range();
    answer_velocity(&mut reader, lowest);
    assert_eq!(velocity(&reader), Some(lowest));
    reader.press(UNDO_KEY);
    assert_eq!(velocity(&reader), Some(first), "the number is one undo step");
    for (past, limit) in [(highest + 1, highest), (lowest - 1, lowest)] {
        answer_velocity(&mut reader, past);
        assert_eq!(velocity(&reader), Some(limit), "{past} takes the lane's nearer end");
        let is_refused = reader.status().is_some_and(|status| status.is_refusal);
        assert!(!is_refused, "{past} shows no refusal");
    }
}

/// A hit put shows its bar on its drum, under the cursor and off it, and the song's Default velocity in the Velocity
/// lane; Space on the Velocity lane and on the Probability lane of a step with no hit puts one there, as Space on Accent
/// puts an accented one.
#[test]
fn a_hit_shows_its_bar_and_its_velocity_and_space_on_a_lane_puts_one() {
    let quiet_kit = || {
        let mut reader = kit();
        reader.change_window(|window| set_default_velocity(window, QUIETER));
        reader
    };
    let mut reader = quiet_kit();
    let (drum, step) = cursor_cell(&reader);
    reader.press(Key::Space);
    assert_eq!(hits(&reader), [(drum.clone(), step)], "the hit's bar under the cursor");
    assert_eq!(velocity(&reader), Some(QUIETER));
    let plain = lane_values(&reader, step);
    reader.press(Key::Right);
    assert_eq!(hits(&reader), [(drum.clone(), step)], "the hit's bar off the cursor");
    for lane in LANES {
        let mut reader = quiet_kit();
        to_lane(&mut reader, lane);
        reader.press(Key::Space);
        assert_eq!(hits(&reader), [(drum.clone(), step)], "Space on {lane:?} puts a hit");
        for (shown, value) in LANES.into_iter().zip(lane_values(&reader, step)) {
            let is_plain = value == plain[shown.index()];
            let is_accented = lane == KitLane::Accent && shown == KitLane::Accent;
            assert_eq!(is_plain, !is_accented, "{shown:?} after Space on {lane:?}");
        }
    }
}
