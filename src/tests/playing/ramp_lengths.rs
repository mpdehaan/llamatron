// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A ramp's length as a person hears it in the export: a velocity ramp over a part of a bar reaches its end where that
//! part ends, and one over a bar where the bar ends.

use llamatron_exporters::midi::SongFileKind;
use llamatron_importers::reading::read_midi;
use llamatron_model::objects::setlist::Setlist;
use llamatron_tests::set_text;

use super::midi_file;

const RAMP_SET: &str = "playing/ramp_lengths.yml";
/// The velocity every step is written at.
const WRITTEN_VELOCITY: i64 = 100;
/// The scene's ramp as the set writes it, half a bar long, and the same ramp a bar long.
const HALF_BAR_RAMP: &str = "velocity_in_over: 1/2";
const ONE_BAR_RAMP: &str = "velocity_in_over: 1";

/// The velocities of the set's notes in its MIDI export, in time order, the set's ramp written as given.
fn exported_velocities(ramp: &str) -> Vec<i64> {
    let text = set_text(RAMP_SET);
    assert!(text.contains(HALF_BAR_RAMP), "the set writes its ramp");
    let setlist = Setlist::read_text(&text.replace(HALF_BAR_RAMP, ramp)).expect("the set reads");
    let contents =
        read_midi(&midi_file(&setlist, SongFileKind::Plain)).expect("the file reads back");
    contents.parts.iter().flat_map(|part| part.notes.iter().map(|note| note.velocity)).collect()
}

/// Over half a bar of 4/4, the ramp rises across the first two quarter notes and the third plays at full velocity.
#[test]
fn a_velocity_ramp_over_part_of_a_bar_ends_where_that_part_does() {
    let velocities = exported_velocities(HALF_BAR_RAMP);
    let [first, second, third, fourth] = velocities[..] else {
        panic!("four notes: {velocities:?}")
    };
    assert!(first < second && second < WRITTEN_VELOCITY, "{velocities:?}");
    assert_eq!([third, fourth], [WRITTEN_VELOCITY, WRITTEN_VELOCITY], "{velocities:?}");
}

/// Over one bar of 4/4, the ramp rises across all four quarter notes, the last still under full velocity.
#[test]
fn a_velocity_ramp_over_a_bar_rises_across_the_bar() {
    let velocities = exported_velocities(ONE_BAR_RAMP);
    let rising = velocities.iter().zip(velocities.iter().skip(1)).all(|(one, next)| one < next);
    assert!(rising, "{velocities:?}");
    assert!(velocities.last().is_some_and(|last| *last < WRITTEN_VELOCITY), "{velocities:?}");
}
