// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A note's name, the same wherever a person reads it, its octave numbered as the set's Octave labels say: on a
//! pattern's Roll, on the line under it, on its Grid, and in the dialog that says why the song cannot play.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::testing::sets::read_set;
use llamatron_document::testing::test_names::TUNE;
use llamatron_document::Document;
use llamatron_drawing::drawn::{Primitive, Role, DOTS_DOWN};
use llamatron_midi::drums::GmDrum;
use llamatron_model::commands::command::Command;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::objects::scale::ROOT;
use llamatron_model::objects::setlist::Setlist;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::set_session::SetSession;
use llamatron_strings::labels::{
    PageName, MSG_DEFAULT_DRUM_OCTAVE_LABEL, MSG_LIVE_OCTAVES, MSG_LLAMATRON_OCTAVES,
    MSG_OCTAVE_LABELS_LABEL, MSG_OCTAVE_PATTERN_ROW_LABEL, MSG_SET_TAB,
};
use llamatron_strings::marks::MSG_DRUM_LETTER_ROW;
use llamatron_strings::text::errors::ERR_CANT_PLAY_TITLE;
use llamatron_strings::text::window::{MSG_WINDOW_GRID_TAB, MSG_WINDOW_ROLL_TAB};

use super::tests::{choose, ARRANGE_KEY};
use super::UiWindow;
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;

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

/// One choice of Octave labels, by its name on the Set tab, and what a person reads under it: the name of the kick's
/// note, how the line under the Roll starts where the first step plays it, and its octave; and the highest octave a
/// step is put in, with what the dialog says of the B there.
struct UiOctaveNames {
    labels: &'static str,
    kick: &'static str,
    kick_described: &'static str,
    kick_octave: &'static str,
    highest_octave: &'static str,
    b_refused: &'static str,
}

const OCTAVE_NAMES: [UiOctaveNames; 2] = [
    UiOctaveNames {
        labels: MSG_LIVE_OCTAVES,
        kick: "C1",
        kick_described: "Step 1: C1,",
        kick_octave: "1",
        highest_octave: "8",
        b_refused: "B8 is outside the MIDI range: its number would be 131",
    },
    UiOctaveNames {
        labels: MSG_LLAMATRON_OCTAVES,
        kick: "C3",
        kick_described: "Step 1: C3,",
        kick_octave: "3",
        highest_octave: "10",
        b_refused: "B10 is outside the MIDI range: its number would be 131",
    },
];

/// The window on a set whose Octave labels are Live's, as by default, those of a name chosen on the Set tab.
fn with_octave_labels(set: Setlist, labels: &str) -> UiDescriptionReader {
    let document = Document::new(set, None);
    let mut reader = UiDescriptionReader::of(UiWindow::new(SetSession::new(document)));
    reader.send(choose(Command::SetSettings));
    assert!(reader.click(MSG_SET_TAB, UiClickCount::Single), "the set's page has its Set tab");
    assert_eq!(reader.value(MSG_OCTAVE_LABELS_LABEL), Some(MSG_LIVE_OCTAVES), "Live's by default");
    assert!(reader.move_to(MSG_OCTAVE_LABELS_LABEL), "the Set tab has Octave labels");
    if labels != MSG_LIVE_OCTAVES {
        reader.press(Key::Character(']'));
    }
    assert_eq!(reader.value(MSG_OCTAVE_LABELS_LABEL), Some(labels));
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
    let cursor = reader.drawn_shapes(Role::Cursor).into_iter().find_map(|shape| match shape {
        Primitive::Box { area, .. } => Some((area.top / DOTS_DOWN) as usize),
        _ => None,
    });
    let grid = reader.details().and_then(|details| details.grid.as_ref());
    let line = grid.zip(cursor).and_then(|(grid, cursor)| grid.drawing.lines.get(cursor));
    line.map(|line| words(line)).unwrap_or_default()
}

/// On the Grid, Down to the Octave row and the highest octave typed there, which the row then shows.
fn type_highest_octave(reader: &mut UiDescriptionReader, octave: &str) {
    press_down_until(reader, |reader| {
        cursor_line(reader).starts_with(&[MSG_OCTAVE_PATTERN_ROW_LABEL])
    });
    for digit in octave.chars() {
        reader.press(Key::Character(digit));
    }
    let shown = cursor_line(reader);
    assert!(shown.starts_with(&[MSG_OCTAVE_PATTERN_ROW_LABEL, octave]), "{octave} in {shown:?}");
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
/// the Roll, and 1 on the Grid's Octave row and as the set's Drum octave, under Live's Octave labels; C3 and 3 under
/// llamatron's.
#[test]
fn midi_note_36_of_a_drum_voice_has_one_name_on_the_roll_under_it_and_on_the_grid() {
    for names in OCTAVE_NAMES {
        let mut reader = with_octave_labels(read_set(DRUM_VOICES), names.labels);
        assert_eq!(reader.value(MSG_DEFAULT_DRUM_OCTAVE_LABEL), Some(names.kick_octave));
        go_to_drawing(&mut reader, HIT_BEAT, MSG_WINDOW_ROLL_TAB);
        let sounded = Roll::of(reader.window().session.document.scope(), HIT_BEAT).pitch_of(0);
        assert_eq!(sounded, Some(GmDrum::KICK), "the first step sounds the kick's note");
        assert!(cursor_line(&reader).starts_with(&[names.kick]), "its row is {}", names.kick);
        let text = reader.details_text();
        let is_described = |line: &str| line.trim().starts_with(names.kick_described);
        assert!(text.lines().any(is_described), "{} in {text}", names.kick_described);
        go_to_drawing(&mut reader, HIT_BEAT, MSG_WINDOW_GRID_TAB);
        let text = reader.details_text();
        let octave = [MSG_OCTAVE_PATTERN_ROW_LABEL, names.kick_octave];
        assert!(text.lines().any(|line| words(line).starts_with(&octave)), "{octave:?} in {text}");
    }
}

/// Where a song cannot play because a note is above the highest MIDI note, the dialog names the note as its pattern's
/// Grid shows it: a B typed on the Grid in the highest octave, 8 under Live's Octave labels, is B8.
#[test]
fn the_dialog_that_a_drums_note_cannot_play_names_it_in_the_octave_the_grid_shows() {
    for names in OCTAVE_NAMES {
        let mut reader = with_octave_labels(read_set(DRUM_VOICES), names.labels);
        go_to_drawing(&mut reader, HIT_BEAT, MSG_WINDOW_GRID_TAB);
        reader.press(B_KEY);
        assert!(cursor_line(&reader).starts_with(&[MSG_DRUM_LETTER_ROW, B_LETTER]), "B is typed");
        type_highest_octave(&mut reader, names.highest_octave);
        assert_play_refused(&mut reader, names.b_refused);
    }
}

/// A melodic pattern's note in the highest octave of a scale whose root is B, above the highest MIDI note, is refused
/// by the root's name in the octave the Grid shows.
#[test]
fn the_dialog_that_a_scales_root_cannot_play_names_it_in_the_octave_the_grid_shows() {
    for names in OCTAVE_NAMES {
        let mut set = read_set(DRUM_VOICES);
        for scale in set.names_of(SetSectionWords::SCALES) {
            let scale = set.named_scale_mut(&scale).expect("a scale of the set");
            scale.set(&ROOT, Some(B_LETTER.to_string())).expect("B is a root");
        }
        let mut reader = with_octave_labels(set, names.labels);
        go_to_drawing(&mut reader, TUNE, MSG_WINDOW_GRID_TAB);
        type_highest_octave(&mut reader, names.highest_octave);
        assert_play_refused(&mut reader, names.b_refused);
    }
}
