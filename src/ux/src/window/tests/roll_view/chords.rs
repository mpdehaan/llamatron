// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The chords under a pattern on its piano roll: the rows of each chord's notes shaded for as long as it sounds, its name
//! and its notes over the steps, and Chords from, the field that says which track they are from.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::testing::sets::read_set;
use llamatron_document::Document;
use llamatron_drawing::drawn::DOTS_ACROSS;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::generators::chords::MSG_CHORDS_FROM_LABEL;
use llamatron_model::objects::scale::ROOT;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::set_session::SetSession;
use llamatron_strings::labels::{MSG_BAR_HEADING, MSG_STEP_HEADING};
use llamatron_strings::marks::MSG_NONE_SHOWN;

use super::constants::{
    CHORDS_EXPORT_FOLDER, FIRST_BAR, HALF_A_BAR, SECOND_BAR, THIRD_BAR, VERSE_OVERVIEW_WORDS,
};
use super::*;
use crate::testing::roll::UiRollNote;
use crate::window::drum_roll_tests::HIT_BEAT;

/// The steps of 1/16 in a bar of four beats, and in half of one.
const BAR: usize = 16;
const HALF_BAR: usize = 8;
/// The verse's place among the scenes of the tests' set.
const VERSE_INDEX: usize = 1;
/// The bars of the chorus's tune.
const CHORUS_BARS: usize = 8;
/// The dots across half a character, by which a number of one digit and one of two in cells of the same width differ.
const HALF_A_CHARACTER: u32 = DOTS_ACROSS / 2;
/// The chords of the tests' chorus, a bar each, by their notes, and the words over each of its bars.
const CHORUS_CHORDS: [&[&str]; 4] =
    [&["G", "B", "D"], &["Eb", "G", "Bb"], &["F", "A", "C"], &["G", "B", "D"]];
const CHORUS_WORDS: [&str; 4] = ["1 G G B D", "2 Eb Eb G Bb", "3 F F A C", "4 G G B D"];
/// The words over the first bars of the verse's tune, whose chords are struck on every second eighth note, the first two
/// steps after each bar's line.
const VERSE_WORDS: [&str; 4] = ["1 G G B D", "2 G G B D", "3 F F A C", "4 C C E G"];
/// A root whose major scale has a flat, and the words over the same bars where the scale is on it.
const ROOT_WITH_A_FLAT: &str = "F";
const VERSE_WORDS_IN_F: [&str; 4] = ["1 F F A C", "2 F F A C", "3 Eb Eb G Bb", "4 Bb Bb D F"];
const STEPS_BEFORE_A_STAB: usize = 2;
/// Triads by their step and their degree, the first a quarter of a bar in, and the words over a bar where the first comes
/// after the second still sounds past the bar's line, and after it does not.
const LATE_AND_TIED: [(usize, i64); 2] = [(2, 1), (SECOND_HALF, 4)];
const HEARD_OVER_THE_LINE: &str = "2 C C E G G G B D C C E G";
const SILENT_AT_THE_LINE: &str = "2 G G B D C C E G";
/// Chords by their degree and their symbol, and the words over the first two steps of the second bar where each sounds
/// there alone.
const NAMES_TWO_STEPS_WIDE: [(i64, &str, &str); 4] = [
    (1, ChordSymbol::MAJOR7, "2 GM7"),
    (1, ChordSymbol::ADD9, "2 Gadd9"),
    (6, ChordSymbol::MINOR_ADD9, "2 E…"),
    (7, ChordSymbol::HALF_DIMINISHED7, "2 F#…"),
];
/// The chord after them, on the chords' pattern's second step, two of the tune's steps in.
const CHORD_TWO_STEPS_IN: UiWrittenChord = (1, 4, DIATONIC_TRIAD);
/// The track and the scene the chords of the chorus are from, and those of its bass, as Chords from shows them.
const CHORDS_OF_CHORUS: &str = "chords (chorus)";
const BASS_OF_CHORUS: &str = "bass (chorus)";
/// A drum voice's set.
const DRUM_VOICES: &str = "pages/drum_voices.yml";

/// The steps of a bar, both counted from 1.
fn steps_of(bar: usize) -> std::ops::Range<usize> {
    (bar - 1) * BAR + 1..bar * BAR + 1
}

/// The rows shaded at a step are every row of a chord's notes, in every octave on screen, and no other.
fn assert_shaded_as(reader: &UiDescriptionReader, step: usize, chord: &[&str]) {
    let shown = roll(reader);
    let rows = shown.rows().into_iter().map(|(note, _)| note);
    let expected: Vec<String> = rows.filter(|note| chord.contains(&note_name(note))).collect();
    let shaded = shown.shaded(step);
    assert!(
        chord.iter().all(|note| expected.iter().filter(|row| note_name(row) == *note).count() > 1),
        "every note of {chord:?} in more than one octave: {expected:?}"
    );
    assert_eq!(shaded, expected.into_iter().collect(), "step {step}");
}

/// Chords from shows none, no row is shaded, and over each bar is its number alone.
fn assert_no_chords(reader: &UiDescriptionReader, what: &str) {
    assert_eq!(reader.value(MSG_CHORDS_FROM_LABEL), Some(MSG_NONE_SHOWN), "{what}");
    let shown = roll(reader);
    assert!(!shown.is_shaded(), "{what}: no row is shaded");
    let words = shown.words_over(steps_of(1));
    assert_eq!(words.split(' ').next(), Some(1.to_string().as_str()), "{what}: the bar's number");
    assert!(
        words.split(' ').all(|word| Rational::parse_whole::<usize>(word).is_ok()),
        "{what}: alone in {words}"
    );
}

/// In each bar of a tune opened from its clip the rows of the chord that sounds there are shaded in every octave, and
/// where the chord changes inside a bar the shading changes at that step (1).
#[test]
fn the_rows_of_the_chord_that_sounds_are_shaded_in_every_octave_and_change_where_it_changes() {
    let reader = on_chorus_tune();
    for (bar, chord) in (1..).zip(CHORUS_CHORDS) {
        assert_shaded_as(&reader, steps_of(bar).start, chord);
        assert_shaded_as(&reader, steps_of(bar).end - 1, chord);
    }
    let mut reader = on_clips_roll(window_of_written_chords(), TUNES, CHORUS);
    reader.send(UiUserInput::Room(WIDE_ROOM));
    assert_shaded_as(&reader, HALF_BAR, &["G", "B", "D"]);
    assert_shaded_as(&reader, HALF_BAR + 1, &["C", "E", "G"]);
}

/// Over the steps are each bar's number, its chord's name and its notes; a chord that changes inside a bar has its name
/// where it starts, and its notes where there is room for them (2).
#[test]
fn over_the_steps_are_each_bars_number_and_its_chords_name_and_notes() {
    let reader = on_chorus_tune();
    for (bar, words) in (1..).zip(CHORUS_WORDS) {
        assert_eq!(roll(&reader).words_over(steps_of(bar)), words);
    }
    let mut reader = on_clips_roll(window_of_written_chords(), TUNES, CHORUS);
    reader.send(UiUserInput::Room(WIDE_ROOM));
    assert_eq!(roll(&reader).words_over(1..HALF_BAR + 1), "1 G G B D");
    assert_eq!(roll(&reader).words_over(HALF_BAR + 1..BAR + 1), "C C E G");
}

/// Where a chord starts with its bar and the next is two steps after it, the bar's number is there and the chord's name
/// after it; a name with no room is its root and the mark of a text cut short, which no other chord is named.
#[test]
fn a_bars_number_is_there_beside_a_chord_two_steps_wide_whose_name_is_cut_after_its_root() {
    for (degree, symbol, words) in NAMES_TWO_STEPS_WIDE {
        let chords = [(FIRST_HALF, degree, symbol), CHORD_TWO_STEPS_IN];
        let mut reader = on_clips_roll(window_with_chords(&chords), TUNES, CHORUS);
        reader.send(UiUserInput::Room(WIDE_ROOM));
        let bar = steps_of(SECOND_BAR).start;
        assert_eq!(roll(&reader).words_over(bar..bar + PAIR), words, "{symbol} on {degree}");
    }
}

/// The line over the steps' numbers is named Bar, as theirs is named Step, and each bar's number is over the middle of
/// its first step's, in a narrow window and in a wide one.
#[test]
fn each_bars_number_is_over_the_number_of_its_first_step() {
    let mut reader = on_clips_roll(test_window(), TUNES, CHORUS);
    let narrow = UiGlassRoom { columns: WIDE_ROOM.columns / PAIR as u16, ..WIDE_ROOM };
    for room in [narrow, WIDE_ROOM] {
        reader.send(UiUserInput::Room(room));
        let shown = roll(&reader);
        let is_on_screen = |bar: &usize| shown.step_middle(steps_of(*bar).start).is_some();
        assert_eq!(shown.headings(), (MSG_BAR_HEADING.trim(), MSG_STEP_HEADING.trim()));
        let bars = shown.bars();
        let numbers: Vec<usize> = bars.iter().map(|(bar, _)| *bar).collect();
        assert_eq!(numbers, (1..=CHORUS_BARS).filter(is_on_screen).collect::<Vec<_>>());
        for (bar, middle) in bars {
            let step = shown.step_middle(steps_of(bar).start).expect("the bar's first step");
            assert!(middle.abs_diff(step) <= HALF_A_CHARACTER, "bar {bar}: {middle} over {step}");
        }
    }
}

/// The chords' names and notes over the steps are spelled as the scale's rows are: in F Major the chord on its fourth
/// degree is Bb, and the row of its root is Bb.
#[test]
fn the_chords_over_the_steps_are_spelled_as_the_rows_are() {
    let mut window = test_window();
    window.session.document.change_set(|set| {
        for name in set.names_of(SetSectionWords::SCALES) {
            let scale = set.named_scale_mut(&name).expect("a scale of the set");
            scale.set(&ROOT, Some(ROOT_WITH_A_FLAT.to_string())).expect("a root");
        }
    });
    let mut reader = on_clips_roll(window, TUNES, VERSE);
    reader.send(UiUserInput::Room(WIDE_ROOM));
    let shown = roll(&reader);
    let rows = shown.rows();
    let named: BTreeSet<&str> = rows.iter().map(|(note, _)| note_name(note)).collect();
    for (bar, words) in (1..).zip(VERSE_WORDS_IN_F) {
        assert_eq!(shown.words_over(steps_of(bar)), words);
        for note in words.split_whitespace().skip(1) {
            assert!(named.contains(note), "{note} of bar {bar} has a row: {named:?}");
        }
    }
}

/// Where nothing sounds at a bar's line and a chord comes in later in the bar, its name is at the bar's start, over the
/// Roll and on the whole pattern small. The rows are those that sound: none before the pattern's first chord, and the
/// chord before until the new one.
#[test]
fn a_chord_that_comes_in_after_a_silent_bar_line_is_named_at_the_bars_start() {
    let mut reader = on_clips_roll(test_window(), TUNES, VERSE);
    reader.send(UiUserInput::Room(WIDE_ROOM));
    for (bar, words) in (1..).zip(VERSE_WORDS) {
        assert_eq!(roll(&reader).words_over(steps_of(bar)), words);
    }
    let words = roll(&reader).overview().expect("the overview").words();
    assert_eq!(words, VERSE_OVERVIEW_WORDS);
    for step in steps_of(FIRST_BAR).take(STEPS_BEFORE_A_STAB) {
        assert!(roll(&reader).shaded(step).is_empty(), "nothing sounds yet at step {step}");
    }
    assert_shaded_as(&reader, STEPS_BEFORE_A_STAB + 1, &["G", "B", "D"]);
    let struck = steps_of(THIRD_BAR).start + STEPS_BEFORE_A_STAB;
    assert_shaded_as(&reader, struck - 1, &["G", "B", "D"]);
    assert_shaded_as(&reader, struck, &["F", "A", "C"]);
}

/// A chord whose own notes sound on past a bar's line is named at the bar's start, and the next one where it is struck.
/// Where those notes end before the line, the next is named at the bar's start; the rows are the same.
#[test]
fn a_chord_that_sounds_past_a_bar_line_is_named_there_and_the_next_where_it_is_struck() {
    for (is_tied, words) in [(true, HEARD_OVER_THE_LINE), (false, SILENT_AT_THE_LINE)] {
        let mut window = window_with_triads(&LATE_AND_TIED);
        let tied = window.session.document.change_pattern(CHORDS_PATTERN, |pattern| {
            let gate = is_tied.then(|| Data::fraction(HALF_A_BAR));
            pattern.set_value(PatternRowWords::GATE, SECOND_HALF, gate)?;
            pattern.set_value(PatternRowWords::TIE, FIRST_HALF, Some(Data::Bool(is_tied)))?;
            Ok::<_, Refused>(())
        });
        tied.expect("the chord is tied over the pattern's start");
        window.session.document.record_edit();
        let mut reader = on_clips_roll(window, TUNES, CHORUS);
        reader.send(UiUserInput::Room(WIDE_ROOM));
        assert_eq!(roll(&reader).words_over(steps_of(SECOND_BAR)), words, "tied: {is_tied}");
        let struck = steps_of(SECOND_BAR).start + HALF_BAR / 2;
        assert_shaded_as(&reader, struck - 1, &["C", "E", "G"]);
        assert_shaded_as(&reader, struck, &["G", "B", "D"]);
    }
}

/// Chords from starts on the first track of the clip's scene that plays chords, shown with the scene; ENTER opens the
/// scene's other tracks, none first and the drums left out (3).
#[test]
fn chords_from_starts_on_the_first_track_that_plays_chords_and_lists_the_scenes_other_tracks() {
    let mut reader = on_chorus_tune();
    assert_eq!(reader.value(MSG_CHORDS_FROM_LABEL), Some(CHORDS_OF_CHORUS));
    go_to_field(&mut reader, MSG_CHORDS_FROM_LABEL);
    reader.press(Key::Enter);
    assert_eq!(reader.subwindow_rows(), [MSG_NONE_SHOWN, CHORDS_OF_CHORUS, BASS_OF_CHORUS]);
    assert!(reader.search_line().is_none(), "three choices are not searched");
    assert_eq!(reader.list_cursor().as_deref(), Some(CHORDS_OF_CHORUS), "on the one chosen");
}

/// Another track chosen changes the shading and the row over the steps alone: the notes stay, an export is the same byte
/// for byte, and the set has no unsaved change (4).
#[test]
fn another_track_chosen_in_chords_from_changes_the_shading_and_nothing_of_the_set() {
    let mut reader = on_chorus_tune();
    let before = exported(&mut reader, CHORDS_EXPORT_FOLDER);
    let notes = roll(&reader).notes(Role::Note);
    let set = reader.window().session.document.setlist().clone();
    assert!(!notes.is_empty() && roll(&reader).is_shaded());
    choose_in(&mut reader, MSG_CHORDS_FROM_LABEL, MSG_NONE_SHOWN);
    assert_no_chords(&reader, "none chosen");
    choose_in(&mut reader, MSG_CHORDS_FROM_LABEL, BASS_OF_CHORUS);
    assert_eq!(reader.value(MSG_CHORDS_FROM_LABEL), Some(BASS_OF_CHORUS));
    assert_ne!(roll(&reader).words_over(steps_of(1)), CHORUS_WORDS[0], "the bass plays no triad");
    let rows: Vec<String> = roll(&reader).rows().into_iter().map(|(note, _)| note).collect();
    let still = roll(&reader).notes(Role::Note);
    let on_both = |(note, _, _): &&UiRollNote| rows.contains(note);
    assert!(notes.iter().filter(on_both).all(|note| still.contains(note)), "the notes stay");
    let document = &reader.window().session.document;
    assert_eq!(*document.setlist(), set, "nothing of the set changed");
    assert!(!document.is_dirty(), "no unsaved change");
    assert_eq!(exported(&mut reader, CHORDS_EXPORT_FOLDER), before, "the export is the same");
}

/// A track whose clip has a Chords generator gives the chords it plays: a pattern of single notes gives none, and the
/// chords on those notes where AutoChord builds them (5).
#[test]
fn a_track_with_a_chords_generator_gives_the_chords_it_plays_not_its_patterns() {
    for is_on in [false, true] {
        let mut window = window_of_written_chords();
        let single = window.session.document.change_pattern(CHORDS_PATTERN, |pattern| {
            for (step, _) in TWO_A_BAR {
                pattern.set_value(PatternRowWords::CHORD, step, None)?;
            }
            Ok::<_, Refused>(())
        });
        single.expect("the pattern has single notes");
        if is_on {
            turn_on_chords(&mut window, TEST_TRACK, CHORUS_INDEX, ChordsMode::AutoChord);
        }
        let mut reader = on_clips_roll(window, TUNES, CHORUS);
        reader.send(UiUserInput::Room(WIDE_ROOM));
        if is_on {
            assert_eq!(roll(&reader).words_over(steps_of(SECOND_BAR)), "2 G G B D C C E G");
        } else {
            assert_no_chords(&reader, "the pattern's own single notes");
        }
    }
}

/// Chords from starts on none on a pattern no clip plays, a drum's pattern, the chords' own pattern and a pattern whose
/// clip moves its notes with the chords; no row is then shaded, and the bars' numbers are alone over the steps (6).
#[test]
fn chords_from_starts_on_none_where_no_other_tracks_chords_sound_under_the_pattern() {
    assert_no_chords(&on_clips_roll(test_window(), TEST_TRACK, VERSE), "the chords' own pattern");
    let mut window = test_window();
    turn_on_chords(&mut window, BASS, VERSE_INDEX, ChordsMode::FollowProgression);
    assert_no_chords(&on_clips_roll(window, BASS, VERSE), "a clip that follows the chords");

    let mut window = test_window();
    let name = "unplayed tune";
    let kind = TrackType::Normal;
    let blank = BlankPattern { name, steps: BAR as i64, group: None, kind };
    window.session.document.change_set(|set| set.add_blank_pattern(&blank).expect("it is added"));
    assert!(window.open(PageAddress::pattern(name)));
    assert_no_chords(&UiDescriptionReader::of(window), "a pattern no clip plays");

    let drums = Document::new(read_set(DRUM_VOICES), None);
    let mut window = UiWindow::new(SetSession::new(drums));
    assert!(window.open(PageAddress::pattern(HIT_BEAT)));
    assert_no_chords(&UiDescriptionReader::of(window), "a drum's pattern");
}

/// A chord's note outside the scale has a row in every octave on screen: Eb and Bb in G Major under the chord Eb (7).
#[test]
fn a_chords_note_outside_the_scale_has_a_row_in_every_octave() {
    let reader = on_chorus_tune();
    let rows: Vec<String> = roll(&reader).rows().into_iter().map(|(note, _)| note).collect();
    for (over, outside) in [("E", "Eb"), ("B", "Bb")] {
        let mut after = rows.windows(PAIR).filter(|pair| note_name(&pair[0]) == over);
        assert!(after.clone().count() > 1, "{over} in more than one octave: {rows:?}");
        assert!(
            after.all(|pair| note_name(&pair[1]) == outside),
            "{outside} under {over}: {rows:?}"
        );
    }
}

/// The line under the Roll names the chord where the step's note is one of its notes, and does not where it is none (8).
#[test]
fn the_line_under_the_roll_names_the_chord_where_the_note_is_one_of_its_notes() {
    let mut reader = on_chorus_tune();
    reader.press(Key::Home);
    let mut said = Vec::new();
    for _ in steps_of(FIRST_BAR).chain(steps_of(SECOND_BAR)) {
        let text = reader.details_text();
        said.extend(
            text.lines()
                .map(str::trim)
                .filter(|line| line.contains(" in G Major"))
                .map(str::to_string),
        );
        reader.press(Key::Right);
    }
    let line = "Step 22: Eb5 in G Major, in the chord Eb, length 1/16";
    assert!(said.iter().any(|shown| shown == line), "{line} in {said:#?}");
    assert!(said.iter().any(|shown| !shown.contains("in the chord")), "a note of no chord");
}
