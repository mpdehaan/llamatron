// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The piano roll by keys on a melodic pattern's page, on the wizard's song: what each key does to the note under the
//! cursor, as one undo step, a note made sharp heard once with Audition notes on, and which rows are on screen.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_document::testing::fixtures::wizard_song;
use llamatron_document::Document;
use llamatron_drawing::drawn::Role;
use llamatron_model::commands::command::Command;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::song::clip_patterns::patterns_for_track;
use llamatron_model::objects::track::ACCENT;
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_session::input::key::Key;
use llamatron_strings::labels::{
    PageName, MSG_ACCENT_PATTERN_ROW_LABEL, MSG_GLIDE_PATTERN_ROW_LABEL,
    MSG_RATCHET_PATTERN_ROW_LABEL, MSG_TIMING_SECTION_NAME, MSG_VELOCITY_SECTION_NAME,
};
use llamatron_strings::marks::MSG_TOGGLE_ON;
use llamatron_strings::text::window::ActionTitle;

use super::pattern_edits_tests::melodic_pattern;
use crate::testing::constants::{REDO_KEY, UNDO_KEY};
use crate::testing::roll::glass_of;
use crate::testing::{window_on, UiDescriptionReader};
use crate::window::input::UiClickCount;
use crate::window::tests::roll_and_sound::{drawn, TALL_ROOM};

const LONGER_KEY: Key = Key::Character(']');
const SHORTER_KEY: Key = Key::Character('[');
const SPLIT_KEY: Key = Key::Character('x');
pub(super) const SHARP_KEY: Key = Key::Character('s');
const FLAT_KEY: Key = Key::Character('f');
/// The steps of a roll, counted from 1: the first two, and the new set's second note's, a beat on from its first.
const FIRST: usize = 1;
const SECOND: usize = 2;
const A_BEAT_ON: usize = 5;
/// How many half steps above the note put a note is, the step it starts on, counted from 0, and how many it lasts.
type UiNoteAfter = (i64, usize, usize);

/// Each key of the piano roll in turn on a note just put, and the notes then drawn: made longer, shorter, sharp, flat,
/// longer again, split after its first step, and what is left of it on the second step taken away.
const ROLL_KEYS: [(Key, &[UiNoteAfter]); 6] = [
    (LONGER_KEY, &[(0, 0, 2)]),
    (SHORTER_KEY, &[(0, 0, 1)]),
    (SHARP_KEY, &[(1, 0, 1)]),
    (FLAT_KEY, &[(-1, 0, 1)]),
    (LONGER_KEY, &[(-1, 0, 2)]),
    (SPLIT_KEY, &[(-1, 0, 1), (-1, 1, 1)]),
];
/// Digits on a note, each with the Ratchet it sets.
const RATCHET_KEYS: [(Key, i64); 2] = [(Key::Character('3'), 3), (Key::Character('9'), 9)];
/// Each key that turns a setting of the note on and off, with the button of the setting's box and its label there.
const SWITCH_KEYS: [(Key, &str, &str); 2] = [
    (Key::Character('a'), MSG_VELOCITY_SECTION_NAME, MSG_ACCENT_PATTERN_ROW_LABEL),
    (Key::Character('g'), MSG_TIMING_SECTION_NAME, MSG_GLIDE_PATTERN_ROW_LABEL),
];

/// What a test writes on a step of the Roll's pattern: the step, counted from 0, the row and the value.
pub(super) type UiStepValue = (usize, &'static str, Data);

/// The Roll of a melodic pattern of the wizard's song that contains only values written on its steps in turn, opened from
/// the sidebar, the cursor on its first note. What plays is on a clock that stays where it is, so that a note heard once
/// sounds until Stop.
pub(super) fn roll_of(values: &[UiStepValue]) -> UiDescriptionReader {
    roll_with(values, |_| Ok(()))
}

/// The same Roll, some of the pattern's settings changed.
pub(super) fn roll_with(
    values: &[UiStepValue],
    change: impl FnOnce(&mut Pattern) -> Result<(), Refused>,
) -> UiDescriptionReader {
    roll_on_clock(&TestClock::default(), values, change)
}

/// The same Roll, what plays on a clock that the test moves on by hand.
pub(super) fn roll_on_clock(
    clock: &TestClock,
    values: &[UiStepValue],
    change: impl FnOnce(&mut Pattern) -> Result<(), Refused>,
) -> UiDescriptionReader {
    roll_in_song(wizard_song(), clock, values, change)
}

/// The same Roll, in a song given.
pub(super) fn roll_in_song(
    mut document: Document,
    clock: &TestClock,
    values: &[UiStepValue],
    change: impl FnOnce(&mut Pattern) -> Result<(), Refused>,
) -> UiDescriptionReader {
    let name = melodic_pattern(&document);
    let written = document.change_pattern(&name, |pattern| {
        (0..pattern.step_count() as usize).try_for_each(|step| pattern.clear_sound(step))?;
        change(pattern)?;
        for (step, row, value) in values {
            pattern.set_value(row, *step, Some(value.clone()))?;
        }
        Ok::<_, Refused>(())
    });
    written.expect("the pattern takes the values");
    let saved = Document::new(document.setlist().clone(), None);
    let mut reader = UiDescriptionReader::from_document_on_clock(saved, clock);
    reader.open_pattern(&name);
    reader
}

/// The Roll of a melodic pattern of the wizard's song as it is.
fn wizard_roll() -> UiDescriptionReader {
    let document = wizard_song();
    let name = melodic_pattern(&document);
    let mut reader = UiDescriptionReader::of(window_on(document));
    reader.open_pattern(&name);
    reader
}

/// The row and the step the cursor of a pattern's drawing is on.
pub(super) fn cursor_cell(reader: &UiDescriptionReader) -> (String, usize) {
    reader.pattern_grid().cursor().expect("the cursor is on screen")
}

/// The row of the first note drawn.
fn row_of_note(reader: &UiDescriptionReader) -> String {
    let notes = reader.pattern_grid().notes(Role::Note);
    notes.into_iter().next().expect("a note is on screen").0
}

#[test]
fn a_note_stepped_sharp_or_flat_on_the_roll_is_heard_once_only_with_audition_notes_on() {
    for auditions in [true, false] {
        let mut reader = roll_of(&[]);
        if !auditions {
            reader.click_stacked_button(Command::AuditionNotes);
        }
        reader.press(Key::Space);
        assert_eq!(reader.is_heard(), auditions, "the note put");
        let before = reader.saved_set();
        reader.press(SHARP_KEY);
        assert_ne!(reader.saved_set(), before, "the note is made sharp");
        assert_eq!(reader.is_heard(), auditions, "the note made sharp");
    }
}

#[test]
fn an_accented_note_heard_on_the_roll_is_louder_by_the_accent_of_the_track_that_plays_it() {
    let heard = |accent: i64| {
        let mut document = wizard_song();
        let song = document.current_song_name().to_string();
        document.change_set(|set| {
            let song = set.song_mut(&song).expect("the current song");
            for track in song.track_ids() {
                let track = song.track_mut(track).expect("a track of the song");
                track.set(&ACCENT, Some(accent)).expect("an accent");
            }
        });
        let note = [
            (0, PatternRowWords::DEGREE, Data::whole(1)),
            (0, PatternRowWords::ACCENT, Data::Bool(true)),
        ];
        let mut reader = roll_in_song(document, &TestClock::default(), &note, |_| Ok(()));
        reader.press(SHARP_KEY);
        reader.heard_velocity()
    };
    let (light, strong) = (5, 25);
    assert_eq!(heard(strong) - heard(light), strong - light);
}

#[test]
fn each_key_of_the_piano_roll_changes_the_note_under_the_cursor_as_one_undo_step() {
    let mut reader = roll_of(&[]);
    reader.resize_glass(TALL_ROOM);
    let empty = reader.saved_set();
    reader.press(RATCHET_KEYS[0].0);
    assert_eq!(reader.saved_set(), empty, "a digit on an empty cell does nothing");
    reader.press(Key::Space);
    let put = drawn(&reader)[&(0, 1)].first().copied().expect("Space puts a note");
    let row = cursor_cell(&reader).0;
    for (key, expected) in ROLL_KEYS {
        let step = if key == SPLIT_KEY { SECOND } else { FIRST };
        reader.click_step(&row_of_note(&reader), step, UiClickCount::Single);
        let before = reader.saved_set();
        reader.press(key);
        let after = reader.saved_set();
        let notes: Vec<UiNoteAfter> = drawn(&reader)
            .into_iter()
            .flat_map(|((step, steps), notes)| notes.into_iter().map(move |n| (n, step, steps)))
            .map(|(note, step, steps)| (note - put, step, steps))
            .collect();
        assert_eq!(notes, expected, "{key:?}");
        reader.press(UNDO_KEY);
        assert_eq!(reader.saved_set(), before, "{key:?} is one undo step");
        reader.press(REDO_KEY);
        assert_eq!(reader.saved_set(), after, "{key:?} done again");
    }
    reader.click_step(&row_of_note(&reader), SECOND, UiClickCount::Single);
    reader.press(Key::Backspace);
    let left: Vec<(usize, usize)> = drawn(&reader).into_keys().collect();
    assert_eq!(left, [(0, 1)], "Bksp takes the note under the cursor away");

    let mut reader = roll_of(&[]);
    reader.press(Key::Space);
    reader.click(MSG_TIMING_SECTION_NAME, UiClickCount::Single);
    for (key, ratchet) in RATCHET_KEYS {
        reader.click_step(&row, FIRST, UiClickCount::Single);
        reader.press(key);
        let shown = reader.pattern_grid().cell_text(MSG_RATCHET_PATTERN_ROW_LABEL, FIRST);
        assert_eq!(shown, Some(ratchet.to_string()), "{key:?}");
    }

    assert_switched_by_keys(&mut reader, &row);
}

/// From the second step of a note that starts on the first, each key turns its setting on where the note starts.
fn assert_switched_by_keys(reader: &mut UiDescriptionReader, row: &str) {
    reader.press(LONGER_KEY);
    for (key, section, label) in SWITCH_KEYS {
        reader.click(section, UiClickCount::Single);
        reader.click_step(row, SECOND, UiClickCount::Single);
        let shown = |reader: &UiDescriptionReader| {
            (reader.saved_set(), reader.has_settings_in_box(section))
        };
        let before = shown(reader);
        reader.press(key);
        let cell = reader.pattern_grid().cell_text(label, FIRST);
        assert_eq!(cell.as_deref(), Some(MSG_TOGGLE_ON), "{label} on the step the note starts on");
        assert!(reader.has_settings_in_box(section), "the button {section} says so");
        reader.press(key);
        assert_eq!(shown(reader), before, "{key:?} turns {label} off again");
        reader.press(UNDO_KEY);
        reader.press(UNDO_KEY);
        assert_eq!(shown(reader), before, "each {key:?} is one undo step");
    }
}

/// The roll has a short legend of the pattern page's own keys that act there, such as Split and Chord, and
/// never the window's own keys, which are in the keys list (LOOP-1.2).
#[test]
fn the_roll_shows_a_short_legend_of_its_own_keys_and_none_of_the_windows() {
    let reader = wizard_roll();
    let entries = reader.legend_entries();
    let shown: Vec<&str> = entries.into_iter().map(|(_, title)| title).collect();
    for title in [ActionTitle::SPLIT, PageName::CHORD, ActionTitle::MANIPULATE] {
        assert!(shown.contains(&title), "the Roll's legend shows {title}: {shown:?}");
    }
    assert!(!shown.contains(&ActionTitle::UNDO), "the window's own keys are F1's alone");
}

/// The characters of a line the glass has room for in the roll's tests.
const ROOM_COLUMNS: u16 = 100;
/// The lines of a high glass and of a low one.
const ROOM_LINES: [u16; 2] = [48, 16];

/// The piano roll fills the room the page's glass has, all but at most a line: told a taller glass, it draws more
/// lines, and a shorter, fewer.
#[test]
fn the_roll_fills_the_lines_the_glass_has() {
    let mut reader = wizard_roll();
    for lines in ROOM_LINES {
        reader.resize_glass(glass_of(lines, ROOM_COLUMNS));
        let drawn_lines = reader.drawing().map_or(0, |drawing| drawing.lines.len());
        let lines = usize::from(lines);
        assert!((lines - 1..=lines).contains(&drawn_lines), "{drawn_lines} of {lines} lines");
    }
}

#[test]
fn a_pattern_opens_with_the_cursor_on_its_first_note() {
    let document = Document::new_set().expect("a new set");
    let track = document.song().shown_tracks().first().map(|track| track.id()).unwrap_or_default();
    let names = patterns_for_track(document.scope(), track);
    let name = names.into_iter().next().expect("the first track's pattern");
    let mut reader = UiDescriptionReader::of(window_on(document));
    reader.open_pattern(&name);
    assert!(reader.is_cursor_in_drawing(), "the page's cursor is in the roll");
    let first_note =
        |reader: &UiDescriptionReader| drawn(reader).into_keys().map(|(step, _)| step + 1).next();
    assert_eq!(cursor_cell(&reader).1, FIRST);
    assert_eq!(first_note(&reader), Some(FIRST), "it is on a note");
    reader.press(Key::Space);
    assert_eq!(first_note(&reader), Some(A_BEAT_ON), "Space takes the first note away");
}

/// The names of the rows on screen, top to bottom.
fn rows_shown(reader: &UiDescriptionReader) -> Vec<String> {
    reader.pattern_grid().rows().into_iter().map(|(row, _)| row).collect()
}

/// The cursor's row is in the middle of the rows on screen; which row it is.
fn assert_centered(reader: &UiDescriptionReader) -> String {
    let (rows, (row, _)) = (rows_shown(reader), cursor_cell(reader));
    let at = rows.iter().position(|shown| *shown == row).expect("the cursor's row shown");
    assert!(at.abs_diff(rows.len() / 2) <= 1, "row {at} of {} is the middle", rows.len());
    row
}

#[test]
fn the_roll_opens_centered_on_the_patterns_first_note() {
    assert_centered(&wizard_roll());
}

/// The wizard's song's scale's root in the pattern's default octave.
const DEFAULT_ROOT: &str = "E3";

/// The Roll opens on a pattern with no notes with its cursor on the scale's root in the pattern's default octave, that
/// row in the middle of the rows shown.
#[test]
fn the_roll_opens_centered_on_the_scales_root_at_the_default_octave_when_the_pattern_has_no_notes()
{
    let reader = roll_of(&[]);
    assert!(drawn(&reader).is_empty(), "the pattern has no notes");
    assert_eq!(assert_centered(&reader), DEFAULT_ROOT);
}

/// The Roll's rows scrolled by the wheel or the map leave the cursor on its step and pitch, off screen where its row is,
/// and stop at the last row; the next key that moves the cursor brings its row back.
#[test]
fn the_rolls_rows_scroll_with_the_cursor_staying_until_a_key_moves_it() {
    let mut reader = wizard_roll();
    let (rows, (row, step)) = (rows_shown(&reader), cursor_cell(&reader));
    let set = reader.saved_set();
    reader.scroll_rows(0);
    let top = rows_shown(&reader);
    assert_ne!(top, rows, "the rows scroll to the highest");
    assert_eq!(reader.pattern_grid().cursor(), None, "the cursor's row is off screen");
    reader.scroll_rows(u32::MAX);
    let foot = rows_shown(&reader);
    assert!(foot.len() + 1 >= top.len(), "past the last row the rows still fill the roll");
    reader.arrow_to(Key::Right, (row.as_str(), step + 1));
    assert_eq!(reader.saved_set(), set, "nothing of the set changed");
}

/// The piano roll scrolls only so that its cursor stays in sight: Down inside the view moves the cursor and leaves the
/// roll where it was; Down from the view's last pitch moves the roll by just that one pitch.
#[test]
fn the_roll_scrolls_only_as_its_cursor_leaves_the_view_and_then_by_a_pitch() {
    let mut reader = roll_of(&[]);
    let (before, step) = (rows_shown(&reader), cursor_cell(&reader).1);
    let mut taller = roll_of(&[]);
    taller.resize_glass(TALL_ROOM);
    let rows = rows_shown(&taller);
    let under = rows.iter().skip_while(|row| before.last() != Some(row)).nth(1);
    let under = under.expect("a taller glass shows the row under the view");
    let below = before.iter().skip_while(|row| *row != DEFAULT_ROOT).skip(1);
    let below: Vec<&String> = below.collect();
    assert!(!below.is_empty(), "the cursor starts inside the view, not at its foot");
    for row in below {
        reader.arrow_to(Key::Down, (row.as_str(), step));
        assert_eq!(rows_shown(&reader), before, "Down to {row} leaves the roll where it was");
    }
    reader.arrow_to(Key::Down, (under.as_str(), step));
    let after = rows_shown(&reader);
    assert_eq!(after[..after.len() - 1], before[1..], "Down from the foot moves it by one pitch");
    assert_eq!(after.last(), Some(under), "the cursor is on the last row");
}
