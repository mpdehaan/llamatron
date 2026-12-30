// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A note's name, the same wherever a person reads it, middle C being C3: on a pattern's Roll, on the line under it, on
//! its Grid, on its scale's page, and in the dialog that says why the song cannot play.

use std::collections::BTreeSet;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::testing::sets::read_set;
use llamatron_document::testing::test_names::TUNE;
use llamatron_document::Document;
use llamatron_drawing::SPACE;
use llamatron_math::Rational;
use llamatron_midi::drums::GmDrum;
use llamatron_model::commands::command::Command;
use llamatron_model::file::constants::file_format::{SetSectionWords, SongWords};
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::objects::scale::{KIND, ROOT};
use llamatron_model::objects::setlist::Setlist;
use llamatron_music_theory::constants::scales::ScaleTypeWords;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::set_session::SetSession;
use llamatron_strings::labels::{
    PageName, MSG_DEFAULT_DRUM_OCTAVE_LABEL, MSG_OCTAVE_PATTERN_ROW_LABEL, MSG_SET_DEFAULTS_TAB,
};
use llamatron_strings::marks::MSG_DRUM_LETTER_ROW;
use llamatron_strings::text::errors::ERR_CANT_PLAY_TITLE;
use llamatron_strings::text::window::{MSG_WINDOW_GRID_TAB, MSG_WINDOW_ROLL_TAB};
use llamatron_strings::{messages, named};

use super::tests::roll_and_sound::TALL_ROOM;
use super::tests::{choose, ARRANGE_KEY};
use super::UiWindow;
use crate::testing::roll::UiRollShown;
use crate::testing::{self, UiDescriptionReader};
use crate::window::input::{UiClickCount, UiUserInput};

/// The set of drum voice tracks and a melodic one, and the pattern of the first, whose first step is the kick's note.
const DRUM_VOICES: &str = "pages/drum_voices.yml";
const HIT_BEAT: &str = "hit beat";
/// The most rows a walk down a pattern's page passes, past its fields and every row of its steps.
const MOST_ROWS_DOWN: usize = 60;
/// The highest letter, whose note in the highest octave is above every MIDI note, and the key that types it.
const B_LETTER: &str = "B";
const B_KEY: Key = Key::Character('b');
/// The key of the pattern's Listen.
const LISTEN_KEY: Key = Key::Character('l');

/// The name of the kick's note, how the line under the Roll starts where the first step plays it, and its octave.
const KICK_NAME: &str = "C1";
const KICK_DESCRIBED: &str = "Step 1: C1";
const KICK_OCTAVE: i64 = 1;
/// Scales by their roots and kinds, each with its notes as its key signature writes them: a major scale of flats, one
/// whose Cb is in the octave over that of the B it sounds as, one of sharps; scales of five and of six notes, which have
/// the names of the scale of seven notes they are part of; the four scales with one note more than a mode of the major
/// scale has, the blues scale in flats and in sharps; and one that no mode is so near.
const SPELLED_SCALES: [(&str, &str, &str); 12] = [
    ("C", ScaleTypeWords::BLUES, "C Eb F Gb G Bb"),
    ("E", ScaleTypeWords::BLUES, "E G A A# B D"),
    ("Eb", ScaleTypeWords::MAJOR_BLUES, "Eb F Gb G Bb C"),
    ("F", ScaleTypeWords::BEBOP_DOMINANT, "F G A Bb C D Eb E"),
    ("F", ScaleTypeWords::BEBOP_MAJOR, "F G A Bb C Db D E"),
    ("C", ScaleTypeWords::HALF_WHOLE_DIMINISHED, "C C# D# E F# G A A#"),
    ("F", ScaleTypeWords::MAJOR, "F G A Bb C D E"),
    ("Gb", ScaleTypeWords::MAJOR, "Gb Ab Bb Cb Db Eb F"),
    ("D", ScaleTypeWords::MAJOR, "D E F# G A B C#"),
    ("C", ScaleTypeWords::MINOR_PENTATONIC, "C Eb F G Bb"),
    ("E", ScaleTypeWords::MAJOR_PENTATONIC, "E F# G# B C#"),
    ("C", ScaleTypeWords::PROMETHEUS, "C D E F# A Bb"),
];
/// Scales with the note a half step over the root, which is in none of them: a flat beside flats, a sharp beside sharps.
const NOTES_OUTSIDE: [(&str, &str, &str); 4] = [
    ("C", ScaleTypeWords::BLUES, "Db"),
    ("F", ScaleTypeWords::MAJOR, "Gb"),
    ("D", ScaleTypeWords::MAJOR, "D#"),
    ("C", ScaleTypeWords::MINOR_PENTATONIC, "Db"),
];
/// The key that sharpens a note of the Roll.
pub(super) const SHARP_KEY: Key = Key::Character('.');
/// The letters in an octave's order.
const LETTERS: &str = "CDEFGAB";
/// The highest octave a step is put in, and what the dialog says of the B there.
const HIGHEST_OCTAVE: i64 = 8;
const B_REFUSED: &str = "B8 is outside the MIDI range: its number would be 131";

/// The window on a set, its Set Defaults tab open.
fn on_set_defaults(set: Setlist) -> UiDescriptionReader {
    let document = Document::new(set, None);
    let mut reader = UiDescriptionReader::of(UiWindow::new(SetSession::new(document)));
    reader.send(choose(Command::SongSettings));
    assert!(reader.click(MSG_SET_DEFAULTS_TAB, UiClickCount::Single), "the set's page has the tab");
    reader
}

/// A pattern's page opened from the sidebar on a tab that draws it, the cursor put in the drawing by Down.
fn go_to_drawing(reader: &mut UiDescriptionReader, pattern: &str, tab: &str) {
    assert!(reader.click_mode(PageName::PATTERNS), "the sidebar has its Patterns");
    assert!(reader.click(pattern, UiClickCount::Double), "the sidebar lists {pattern}");
    assert!(reader.click(tab, UiClickCount::Single), "{pattern} has its {tab}");
    press_down_until(reader, |reader| reader.cursor() == Some(Focus::GridCell));
}

/// Down pressed until the page is as asked.
fn press_down_until(
    reader: &mut UiDescriptionReader,
    is_reached: impl Fn(&UiDescriptionReader) -> bool,
) {
    for _ in 0..MOST_ROWS_DOWN {
        if is_reached(reader) {
            return;
        }
        reader.press(Key::Down);
    }
    panic!("Down never reaches it: {}", reader.details_text());
}

/// The words of a line of a drawing, such as a row's label and the values of its steps.
fn words(line: &str) -> Vec<&str> {
    line.split_whitespace().collect()
}

/// The words of the line of the pattern's drawing that the cursor is on.
fn cursor_line(reader: &UiDescriptionReader) -> Vec<&str> {
    let drawing =
        reader.details().and_then(|details| details.grid.as_ref()).map(|grid| &grid.drawing);
    let line =
        drawing.and_then(|drawing| drawing.lines.get(testing::cursor_line(drawing)? as usize));
    line.map(|line| words(line)).unwrap_or_default()
}

/// On the Grid, Down to the Octave row and the highest octave typed there, which the row then shows.
fn type_highest_octave(reader: &mut UiDescriptionReader, octave: i64) {
    press_down_until(reader, |reader| {
        cursor_line(reader).starts_with(&[MSG_OCTAVE_PATTERN_ROW_LABEL])
    });
    let typed = octave.to_string();
    for digit in typed.chars() {
        reader.press(Key::Character(digit));
    }
    let shown = cursor_line(reader);
    let is_shown = shown.starts_with(&[MSG_OCTAVE_PATTERN_ROW_LABEL, typed.as_str()]);
    assert!(is_shown, "{octave} in {shown:?}");
}

/// Listen on the pattern's page, and Space on Arrange, each open a dialog whose one line ends in why the note cannot
/// be played, and play nothing.
fn assert_play_refused(reader: &mut UiDescriptionReader, refusal: &str) {
    for keys in [&[LISTEN_KEY][..], &[ARRANGE_KEY, Key::Space]] {
        for key in keys {
            reader.press(*key);
        }
        assert_eq!(reader.subwindow_title(), Some(ERR_CANT_PLAY_TITLE), "{keys:?}");
        let said = reader.subwindow_rows();
        assert!(matches!(&said[..], [line] if line.ends_with(refusal)), "{refusal} in {said:?}");
        assert!(!reader.window().is_playing(), "nothing plays");
        reader.press(Key::Escape);
        assert!(!reader.is_subwindow_open(), "ESC closes the dialog");
    }
}

/// The kick's note, MIDI note 36, in a drum voice's pattern has one name: C1 on the Roll's row and on the line under
/// the Roll, and 1 on the Grid's Octave row and as the set's Drum octave.
#[test]
fn midi_note_36_of_a_drum_voice_has_one_name_on_the_roll_under_it_and_on_the_grid() {
    let mut reader = on_set_defaults(read_set(DRUM_VOICES));
    let kick_octave = KICK_OCTAVE.to_string();
    assert_eq!(reader.value(MSG_DEFAULT_DRUM_OCTAVE_LABEL), Some(kick_octave.as_str()));
    go_to_drawing(&mut reader, HIT_BEAT, MSG_WINDOW_ROLL_TAB);
    let sounded = Roll::of(reader.window().session.document.scope(), HIT_BEAT).pitch_of(0);
    assert_eq!(sounded, Some(GmDrum::KICK), "the first step sounds the kick's note");
    assert!(cursor_line(&reader).starts_with(&[KICK_NAME]), "its row is {KICK_NAME}");
    let text = reader.details_text();
    let is_described = |line: &str| line.trim() == KICK_DESCRIBED;
    assert!(text.lines().any(is_described), "{KICK_DESCRIBED} in {text}");
    go_to_drawing(&mut reader, HIT_BEAT, MSG_WINDOW_GRID_TAB);
    let text = reader.details_text();
    let kick_octave = KICK_OCTAVE.to_string();
    let octave = [MSG_OCTAVE_PATTERN_ROW_LABEL, kick_octave.as_str()];
    assert!(text.lines().any(|line| words(line).starts_with(&octave)), "{octave:?} in {text}");
}

/// The Roll's rows by their notes, from the highest.
fn roll_rows(reader: &UiDescriptionReader) -> Vec<String> {
    let drawings = reader.drawings();
    let roll = drawings.iter().find_map(|drawing| UiRollShown::new(drawing)).expect("the Roll");
    roll.rows().into_iter().map(|(note, _)| note).collect()
}

/// A note's letter with its sign, and its octave's number, such as -1.
fn name_and_octave(note: &str) -> (&str, i64) {
    let is_octave = |letter: char| letter == '-' || letter.is_ascii_digit();
    let (name, octave) = note.split_at(note.find(is_octave).expect("an octave"));
    (name, Rational::parse_whole(octave).expect("its number"))
}

/// The place of a shown note's letter in its octave.
fn letter_place(note: &str) -> Option<usize> {
    note.chars().next().and_then(|letter| LETTERS.find(letter))
}

/// Whether the line under the Roll names a note in its scale.
fn is_described(reader: &UiDescriptionReader, note: &str) -> bool {
    let in_scale = named(messages::MSG_IN_SCALE, &[(SongWords::SCALE, String::new().into())]);
    reader.details_text().contains(&[SPACE, note, &in_scale].concat())
}

/// The reader on the tests' tune, the set's scales all of one root and kind.
fn on_tune_in(root: &str, kind: &str) -> UiDescriptionReader {
    let mut set = read_set(DRUM_VOICES);
    for scale in set.names_of(SetSectionWords::SCALES) {
        let scale = set.named_scale_mut(&scale).expect("a scale of the set");
        scale.set(&ROOT, Some(root.to_string())).expect("a root");
        scale.set(&KIND, Some(kind.to_string())).expect("a kind");
    }
    let mut reader = on_set_defaults(set);
    reader.send(UiUserInput::Room(TALL_ROOM));
    go_to_drawing(&mut reader, TUNE, MSG_WINDOW_ROLL_TAB);
    reader
}

/// A scale's notes have the names its key signature gives them, such as Bb in F and Cb in Gb, wherever a person reads
/// them: on the Roll's rows, whose octaves' numbers change at the letter C; on the line under the Roll, for a note
/// drawn on each of its rows; at the Grid's Degree row; and on the scale's page.
#[test]
fn a_scales_notes_are_spelled_as_its_key_on_the_roll_under_it_on_the_grid_and_on_its_page() {
    for (root, kind, notes) in SPELLED_SCALES {
        let mut reader = on_tune_in(root, kind);
        let document = &reader.window().session.document;
        let scales = document.setlist().names_of(SetSectionWords::SCALES);
        let expected: BTreeSet<&str> = words(notes).into_iter().collect();
        let rows = roll_rows(&reader);
        let named: BTreeSet<&str> = rows.iter().map(|note| name_and_octave(note).0).collect();
        assert_eq!(named, expected, "the Roll's rows in {root} {kind}: {rows:?}");
        for (upper, lower) in rows.iter().zip(rows.iter().skip(1)) {
            let (_, above) = name_and_octave(upper);
            let (_, below) = name_and_octave(lower);
            let is_over_a_b = letter_place(upper) < letter_place(lower);
            let octaves = i64::from(is_over_a_b);
            assert_eq!(above - below, octaves, "{upper} over {lower} in {root} {kind}");
        }
        for _ in &expected {
            reader.press(Key::Down);
            let row = cursor_line(&reader).first().expect("the cursor's row").to_string();
            if !is_described(&reader, &row) {
                reader.press(Key::Space);
            }
            assert!(is_described(&reader, &row), "{row} drawn in {root} {kind}");
        }
        go_to_drawing(&mut reader, TUNE, MSG_WINDOW_GRID_TAB);
        let text = reader.details_text();
        for note in &expected {
            let has_note = text.lines().any(|line| words(line).contains(note));
            assert!(has_note, "{note} beside the Degree row in {root} {kind}: {text}");
        }
        assert!(reader.click_mode(PageName::SCALES), "the sidebar has its Scales");
        assert!(reader.click(&scales[0], UiClickCount::Double), "the sidebar lists the scale");
        let text = reader.details_text();
        assert!(text.contains(notes), "{notes} in {text}");
    }
}

/// A note outside its scale, a half step over the root, is named with a flat where the scale's own notes have flats and
/// with a sharp elsewhere, on its row of the Roll and in the line under it.
#[test]
fn a_note_outside_its_scale_is_a_flat_beside_flats_and_a_sharp_beside_sharps() {
    for (root, kind, outside) in NOTES_OUTSIDE {
        let mut reader = on_tune_in(root, kind);
        let is_on_root = |reader: &UiDescriptionReader| {
            let line = cursor_line(reader);
            line.first().is_some_and(|note| name_and_octave(note).0 == root)
        };
        press_down_until(&mut reader, is_on_root);
        let root_row = cursor_line(&reader).first().expect("the cursor's row").to_string();
        if !is_described(&reader, &root_row) {
            reader.press(Key::Space);
        }
        reader.press(SHARP_KEY);
        let row = cursor_line(&reader).first().expect("the cursor's row").to_string();
        assert_eq!(name_and_octave(&row).0, outside, "the row in {root} {kind}");
        assert!(is_described(&reader, &row), "{row} under the Roll in {root} {kind}");
    }
}

/// Where a song cannot play because a note is above the highest MIDI note, the dialog names the note as its pattern's
/// Grid shows it: a B typed on the Grid in the highest octave, 8, is B8.
#[test]
fn the_dialog_that_a_drums_note_cannot_play_names_it_in_the_octave_the_grid_shows() {
    let mut reader = on_set_defaults(read_set(DRUM_VOICES));
    go_to_drawing(&mut reader, HIT_BEAT, MSG_WINDOW_GRID_TAB);
    reader.press(B_KEY);
    assert!(cursor_line(&reader).starts_with(&[MSG_DRUM_LETTER_ROW, B_LETTER]), "B is typed");
    type_highest_octave(&mut reader, HIGHEST_OCTAVE);
    assert_play_refused(&mut reader, B_REFUSED);
}

/// A melodic pattern's note in the highest octave of a scale whose root is B, above the highest MIDI note, is refused
/// by the root's name in the octave the Grid shows.
#[test]
fn the_dialog_that_a_scales_root_cannot_play_names_it_in_the_octave_the_grid_shows() {
    let mut set = read_set(DRUM_VOICES);
    for scale in set.names_of(SetSectionWords::SCALES) {
        let scale = set.named_scale_mut(&scale).expect("a scale of the set");
        scale.set(&ROOT, Some(B_LETTER.to_string())).expect("B is a root");
    }
    let mut reader = on_set_defaults(set);
    go_to_drawing(&mut reader, TUNE, MSG_WINDOW_GRID_TAB);
    type_highest_octave(&mut reader, HIGHEST_OCTAVE);
    assert_play_refused(&mut reader, B_REFUSED);
}
