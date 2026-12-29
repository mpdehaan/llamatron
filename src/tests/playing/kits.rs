// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A kit pattern as a person hears it: the hits of a step sound together, each with its own velocity, accent and chance,
//! and a saved set has every hit of the set it was saved from.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_engine::units::QUARTERS_A_WHOLE_NOTE;
use llamatron_exporters::midi::SongFileKind;
use llamatron_importers::reading::read_midi;
use llamatron_math::rational::Rational;
use llamatron_midi::drums::GmDrum;
use llamatron_model::file::layout::as_file_layout;
use llamatron_model::file::writing::dump_file_layout;
use llamatron_model::objects::pattern::kit_hits::{KitHit, NEW_HIT};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::DEFAULT_VELOCITY;
use llamatron_model::objects::track::ACCENT;
use llamatron_tests::test_names::{GROOVE, KIT, SONG};
use llamatron_tests::{read_set, track_id};

use super::midi_file;

const A_KIT_PATTERN: &str = "playing/a_kit_pattern.yml";
/// The step of the snare's hit, counted from 0, and the velocity its accent makes of it.
const SNARE_STEP: i128 = 2;
const KICK_VELOCITY: i64 = 100;
const HAT_VELOCITY: i64 = 60;
const ACCENTED_SNARE_VELOCITY: i64 = 90;

/// Every note a set's MIDI file holds, by its start, its pitch and its velocity, in that order.
fn exported_notes(setlist: &Setlist) -> Vec<(Rational, i64, i64)> {
    let contents =
        read_midi(&midi_file(setlist, SongFileKind::Plain)).expect("the file reads back");
    let mut notes = Vec::new();
    for note in contents.parts.iter().flat_map(|part| &part.notes) {
        notes.push((note.start, note.pitch, note.velocity));
    }
    notes.sort();
    notes
}

#[test]
fn the_hits_of_a_step_sound_together_and_a_hit_with_no_chance_never_does() {
    let start = Rational::ZERO;
    let snare_start = Rational::new(SNARE_STEP, QUARTERS_A_WHOLE_NOTE);
    assert_eq!(
        exported_notes(&read_set(A_KIT_PATTERN)),
        [
            (start, GmDrum::KICK, KICK_VELOCITY),
            (start, GmDrum::CLOSED_HAT, HAT_VELOCITY),
            (snare_start, GmDrum::SNARE, ACCENTED_SNARE_VELOCITY),
        ]
    );
}

/// A hit with no velocity of its own plays at the song's Default velocity, an accent adding the track's Accent to it; a
/// saved set reads it back the same.
#[test]
fn a_hit_at_the_default_velocity_plays_at_its_songs_and_reads_back_the_same() {
    let (empty_step, accented_step) = (1, 3);
    let mut setlist = read_set(A_KIT_PATTERN);
    let groove = setlist.pattern_mut(GROOVE).expect("the groove");
    let accented = KitHit { accent: true, ..NEW_HIT };
    for (step, hit) in [(empty_step, NEW_HIT), (accented_step, accented)] {
        groove.set_hit(GmDrum::KICK, step, Some(hit)).expect("the hit is put");
    }
    let song = setlist.song(SONG).expect("the song");
    let kit = track_id(song, KIT);
    let default = song.get(&DEFAULT_VELOCITY);
    let accent = song.track(kit).map(|track| track.get(&ACCENT)).expect("the kit track");
    let at = |step: usize| Rational::new(step as i128, QUARTERS_A_WHOLE_NOTE);
    let kicks: Vec<(Rational, i64)> = exported_notes(&setlist)
        .into_iter()
        .filter(|(start, pitch, _)| *pitch == GmDrum::KICK && *start > Rational::ZERO)
        .map(|(start, _, velocity)| (start, velocity))
        .collect();
    assert_eq!(kicks, [(at(empty_step), default), (at(accented_step), default + accent)]);
    let written = dump_file_layout(&as_file_layout(&setlist.to_data()));
    let read = Setlist::read_text(&written).expect("a saved set reads");
    let hits = |set: &Setlist, step: usize| set.pattern(GROOVE)?.hits().at(GmDrum::KICK, step);
    assert_eq!(hits(&read, empty_step), Some(NEW_HIT));
    assert_eq!(hits(&read, accented_step), Some(accented));
}

#[test]
fn a_saved_set_has_every_hit() {
    let setlist = read_set(A_KIT_PATTERN);
    let written = dump_file_layout(&as_file_layout(&setlist.to_data()));
    let read = Setlist::read_text(&written).expect("a saved set reads");
    assert_eq!(read.to_data(), setlist.to_data());
}
