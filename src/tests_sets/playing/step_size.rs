// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's Step size, changed on a pattern the set already holds, is heard in the export: each step lasts the
//! length chosen, so that a step size twice as long plays every note twice as late.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_exporters::midi::SongFileKind;
use llamatron_importers::reading::read_midi;
use llamatron_math::Rational;
use llamatron_model::objects::pattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_tests_sets::{read_set, test_names};

use super::midi_file;

/// The scenario: a pattern of two notes, played by one track.
const SCENARIO: &str = "playing/default_velocity.yml";

/// The starts of the first track's notes in the set's MIDI export, with the pattern's Step size set to a length.
fn note_starts_at(step_size: Rational) -> Vec<Rational> {
    let mut setlist: Setlist = read_set(SCENARIO);
    let pattern = setlist.pattern_mut(test_names::TUNE).expect("the scenario's pattern");
    pattern.set(&pattern::STEP_SIZE, Some(step_size)).expect("a step size the pattern allows");
    let contents =
        read_midi(&midi_file(&setlist, SongFileKind::Plain)).expect("the file reads back");
    contents.parts[0].notes.iter().map(|note| note.start).collect()
}

#[test]
fn a_patterns_step_size_changed_plays_each_note_at_the_new_length() {
    let sixteenths = 16;
    let eighths = 8;
    let short = note_starts_at(Rational::new(1, sixteenths));
    let long = note_starts_at(Rational::new(1, eighths));
    assert!(short.len() > 1, "the pattern plays several notes");
    assert_eq!(long.len(), short.len());
    let doubled: Vec<Rational> = short.iter().map(|start| *start + *start).collect();
    assert_eq!(long, doubled);
}
