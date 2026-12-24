// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lines between octaves on a piano roll: under each octave's lowest note, from the rows' names to the last step,
//! over every shade.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::{Accidental, SetSectionWords};
use llamatron_model::objects::generators::chords::MSG_CHORDS_FROM_LABEL;
use llamatron_model::objects::scale::KIND;
use llamatron_music_theory::constants::scales::ScaleTypeWords;
use llamatron_strings::marks::MSG_NONE_SHOWN;

use super::*;
use crate::window::drum_roll_tests::{on_roll, VOICED_BEAT};

/// The lowest note of an octave of the tests' set's scale, G Major, the note a half step over it, and the lowest of a
/// drum's octave.
const ROOT: &str = "G";
const SHARP_ROOT: &str = "G#";
const DRUM_ROOT: &str = "C";
/// The notes of an octave of a scale of five notes from its lowest up, its last note first.
const FIVE_NOTES: [&str; 5] = ["E", "D", "B", "A", ROOT];
/// A step of the verse's tune without a note.
const EMPTY_STEP: usize = 4;
/// A glass with room for about an octave and a half of rows, and how many times the rows are then scrolled each way.
const LOW_ROOM: UiGlassRoom = UiGlassRoom { lines: 28, columns: WIDE_ROOM.columns };
const TIMES_SCROLLED: usize = 3;

/// An octave's line is under every row of a note on screen and under no other, and the grid's frame is under the last row
/// on screen, whatever its note; how many octaves' lines there are.
fn assert_octaves_end_under(reader: &UiDescriptionReader, root: &str) -> usize {
    let shown = roll(reader);
    let mut rows: Vec<String> = shown.rows().into_iter().map(|(note, _)| note).collect();
    assert!(shown.is_framed_under_rows(), "the frame is under {:?}", rows.last());
    rows.pop();
    let ends: Vec<&String> = rows.iter().filter(|note| note_name(note) == root).collect();
    let drawn = shown.octave_ends();
    assert_eq!(drawn.iter().collect::<Vec<_>>(), ends, "the octaves' lines among {rows:?}");
    drawn.len()
}

/// In a scale of seven notes the line is under its root in every octave, though a chord's notes outside the scale and a
/// note with a sharp have rows of their own.
#[test]
fn a_line_is_under_the_lowest_note_of_every_octave_of_the_scale() {
    let reader = on_chorus_tune();
    assert!(roll(&reader).is_shaded(), "over the rows of the chords");
    assert!(assert_octaves_end_under(&reader, ROOT) > 1);

    let mut window = test_window();
    let sharp = [
        (PatternRowWords::DEGREE, Data::whole(1)),
        (PatternRowWords::ACCIDENTAL, Data::text(Accidental::SHARP)),
    ];
    let written = window.session.document.change_pattern(VERSE_TUNE, |pattern| {
        sharp
            .into_iter()
            .try_for_each(|(row, value)| pattern.set_value(row, EMPTY_STEP, Some(value)))
            .map_err(Refused::from)
    });
    written.expect("the note is written");
    let mut reader = on_clips_roll(window, TUNES, VERSE);
    reader.send(UiUserInput::Room(WIDE_ROOM));
    let rows = roll(&reader).rows();
    assert!(rows.iter().any(|(note, _)| note_name(note) == SHARP_ROOT), "it has a row: {rows:?}");
    assert!(assert_octaves_end_under(&reader, ROOT) > 1);
}

/// In a scale of five notes too.
#[test]
fn an_octave_of_a_scale_of_five_notes_has_its_line_under_its_lowest_note() {
    let mut window = test_window();
    window.session.document.change_set(|set| {
        for name in set.names_of(SetSectionWords::SCALES) {
            let scale = set.named_scale_mut(&name).expect("a scale of the set");
            let kind = ScaleTypeWords::MAJOR_PENTATONIC.to_string();
            scale.set(&KIND, Some(kind)).expect("a scale of five notes");
        }
    });
    let mut reader = on_clips_roll(window, TUNES, VERSE);
    reader.send(UiUserInput::Room(WIDE_ROOM));
    assert!(assert_octaves_end_under(&reader, ROOT) > 1);
    choose_in(&mut reader, MSG_CHORDS_FROM_LABEL, MSG_NONE_SHOWN);
    assert!(assert_octaves_end_under(&reader, ROOT) > 1, "without the rows of the chords' notes");
    let rows: Vec<String> = roll(&reader).rows().into_iter().map(|(note, _)| note).collect();
    let mut octaves = rows.split_inclusive(|note| note_name(note) == ROOT).skip(1);
    let octave: Vec<&str> =
        octaves.next().unwrap_or_default().iter().map(|n| note_name(n)).collect();
    assert_eq!(octave, FIVE_NOTES, "five rows from line to line");
}

/// A drum's roll, whose rows are every half step, has the line under each C, over the rows shaded outside its octave; the
/// lowest row on screen, a C, has the grid's own frame under it.
#[test]
fn an_octave_of_a_drums_roll_has_its_line_under_its_c() {
    let mut reader = UiDescriptionReader::of(on_roll(VOICED_BEAT));
    let rows = roll(&reader).rows();
    let last = rows.last().map(|(note, _)| note_name(note));
    assert_eq!(last, Some(DRUM_ROOT), "it opens with a C as its lowest row: {rows:?}");
    assert_octaves_end_under(&reader, DRUM_ROOT);
    reader.send(UiUserInput::Room(WIDE_ROOM));
    assert!(assert_octaves_end_under(&reader, DRUM_ROOT) > 1);
}

/// The lines go with their rows as the rows scroll.
#[test]
fn the_lines_between_octaves_scroll_with_their_rows() {
    let mut reader = on_chorus_tune();
    reader.send(UiUserInput::Room(LOW_ROOM));
    for key in [Key::PageDown, Key::PageUp, Key::Up, Key::Down] {
        for _ in 0..TIMES_SCROLLED {
            reader.press(key);
            assert!(assert_octaves_end_under(&reader, ROOT) > 0, "{key:?}");
        }
    }
}
