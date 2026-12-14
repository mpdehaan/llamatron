// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the pattern editor's view of a kit pattern.

use llamatron_math::constants::units::PAIR;
use llamatron_midi::drums::GmDrum;
use llamatron_model::file::constants::file_format::SectionKindWords;
use llamatron_model::objects::kit_hits::KitHit;
use llamatron_screen_reader::reader::{go_down_to, go_to, go_up_to, press, Screen};
use llamatron_strings::legends;
use llamatron_synthesis::constants::spec::DRUMS;
use llamatron_synthesis::synth::oscillators::kit::text::MSG_KIT_VOICE_NAMES;

use super::*;
use crate::keybindings::{KitGrid as Keys, Page as PageKeys};
use crate::keys::constants::keys;
use crate::main::tracker::Tracker;
use crate::testing::scenarios::Scenario;
use crate::testing::test_names::{BEAT, SAMPLED};

const SNARE: &str = "Snare";
const KICK: &str = "Kick";
const RIM: &str = "Rim";
/// How many voices show on the smallest screen.
const SHOWN_VOICES: usize = 8;
/// The velocity of the beat's snare, on its second step.
const SNARE_VELOCITY: i64 = 112;
const SNARE_STEP: usize = 1;

fn beat() -> Tracker {
    Scenario::KITS.on_clip_pattern(SectionKindWords::VERSE, DRUMS)
}

fn hit(tracker: &Tracker, sound: i64, step: usize) -> Option<KitHit> {
    let pattern = tracker.app.session.document.setlist().pattern(BEAT)?;
    pattern.hits().at(sound, step)
}

/// The beat, with the cursor on its snare's hit.
fn on_the_snare() -> Tracker {
    let mut tracker = beat();
    go_to(&mut tracker, &[SNARE]);
    tracker.press(keys::RIGHT);
    tracker
}

fn shows_on_snare_row(tracker: &Tracker, text: &str) -> bool {
    let screen = Screen::of(tracker);
    screen.row_with(SNARE).is_some_and(|row| row.contains(text))
}

#[test]
fn a_kit_pattern_has_a_row_for_each_voice_and_each_other_sound_it_hits() {
    let mut tracker = beat();
    for name in MSG_KIT_VOICE_NAMES {
        go_to(&mut tracker, &[name]);
    }
    let mut tracker = Scenario::KITS.on_clip_pattern(SectionKindWords::VERSE, SAMPLED);
    go_to(&mut tracker, &["Cowbell"]);
}

#[test]
fn a_hit_is_put_in_with_the_velocity_of_the_last_and_taken_out() {
    let mut tracker = on_the_snare();
    press(&mut tracker, &Keys::LESS);
    let softer = hit(&tracker, GmDrum::SNARE, SNARE_STEP).expect("the snare's hit");
    assert_eq!(softer.velocity, SNARE_VELOCITY - KitLane::Velocity.stride());
    go_to(&mut tracker, &[RIM]);
    press(&mut tracker, &Keys::HIT);
    let rim = hit(&tracker, GmDrum::RIM, SNARE_STEP).expect("the rim's hit");
    assert_eq!(rim.velocity, softer.velocity);
    press(&mut tracker, &Keys::HIT);
    assert_eq!(hit(&tracker, GmDrum::RIM, SNARE_STEP), None);
    press(&mut tracker, &PageKeys::UNDO);
    assert_eq!(hit(&tracker, GmDrum::RIM, SNARE_STEP), Some(rim));
}

#[test]
fn the_voices_go_up_from_the_kick_at_the_bottom() {
    let tracker = beat();
    let screen = Screen::of(&tracker);
    assert!(screen.cursor_on(KICK));
    let line = |name: &str| screen.place_of(name).map(|(line, _)| line);
    let shown = &MSG_KIT_VOICE_NAMES[1..SHOWN_VOICES];
    for pair in shown.windows(PAIR) {
        let (lower, upper) = (line(pair[0]), line(pair[1]));
        assert!(upper.is_some() && upper < lower, "{pair:?}");
    }
}

#[test]
fn a_hit_is_a_block_by_its_velocity_and_its_number_under_the_cursor() {
    let mut tracker = on_the_snare();
    assert!(shows_on_snare_row(&tracker, &SNARE_VELOCITY.to_string()));
    tracker.press(keys::LEFT);
    assert!(shows_on_snare_row(&tracker, marks::MSG_HARD_HIT));
    tracker.press(keys::RIGHT);
    press(&mut tracker, &Keys::ERASE);
    assert!(!shows_on_snare_row(&tracker, &SNARE_VELOCITY.to_string()));
    assert!(!Screen::of(&tracker).has_key(&Keys::LESS));
}

#[test]
fn the_lanes_change_the_hits_of_the_voice_under_the_cursor() {
    let mut tracker = on_the_snare();
    press(&mut tracker, &Keys::TO_LANES);
    press(&mut tracker, &Keys::MORE);
    // The lanes stand under the voices in one column (1492 A): the walk goes down from the first lane, staying on the
    // snare.
    go_down_to(&mut tracker, labels::MSG_CHANCE_LANE);
    assert!(!Screen::of(&tracker).has_key(&Keys::CLEAR));
    press(&mut tracker, &Keys::LESS);
    let changed = hit(&tracker, GmDrum::SNARE, SNARE_STEP).expect("the snare's hit");
    assert_eq!(changed.velocity, SNARE_VELOCITY + KitLane::Velocity.stride());
    assert!(changed.chance.is_some());
    press(&mut tracker, &Keys::CLEAR);
    let changed = hit(&tracker, GmDrum::SNARE, SNARE_STEP).expect("the snare's hit");
    assert_eq!(changed.chance, None);
    go_up_to(&mut tracker, &KitLane::Accent.label());
    press(&mut tracker, &Keys::TOGGLE);
    let changed = hit(&tracker, GmDrum::SNARE, SNARE_STEP).expect("the snare's hit");
    assert!(changed.accent);
    tracker.press(keys::LEFT);
    let screen = Screen::of(&tracker);
    assert!(!screen.has_key(&Keys::TOGGLE), "{:#?}", screen.lines());
    press(&mut tracker, &Keys::TO_VOICES);
    assert!(Screen::of(&tracker).cursor_on(SNARE));
}

#[test]
fn eight_voices_show_on_the_smallest_screen() {
    let mut tracker = beat();
    press(&mut tracker, &Keys::HIT);
    // On a hit, on an empty step, and in each lane.
    let moves = [keys::RIGHT, keys::LEFT, keys::TAB, keys::DOWN, keys::DOWN];
    for key in moves {
        let screen = Screen::of(&tracker);
        for name in &MSG_KIT_VOICE_NAMES[..SHOWN_VOICES] {
            assert!(screen.shows(name), "{name}: {:#?}", screen.lines());
        }
        tracker.press(key);
    }
}

#[test]
fn the_status_line_describes_the_hit_under_the_cursor() {
    let tracker = on_the_snare();
    let status = Screen::of(&tracker).status();
    assert!(status.contains(SNARE), "{status}");
    assert!(status.contains(&SNARE_VELOCITY.to_string()), "{status}");
}

#[test]
fn a_kits_instrument_opens_from_its_pattern() {
    let mut tracker = beat();
    let screen = Screen::of(&tracker);
    assert!(screen.has_key_labeled(&Keys::INSTRUMENT, legends::MSG_OPEN_INSTRUMENT_WHAT));
    press(&mut tracker, &Keys::INSTRUMENT);
    let header = Screen::of(&tracker).header();
    assert!(header.contains(DRUMS), "{header}");
}
