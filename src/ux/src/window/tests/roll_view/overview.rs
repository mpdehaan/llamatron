// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The whole of a pattern drawn small over its piano roll: its bars, its chords' names and the frame around the part on
//! screen, which a click and a drag move, and the thin line that crosses it as the pattern plays.

use core::time::Duration;

use llamatron_model::commands::command::Command;
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_strings::labels::MSG_STEPS_SHORT_LABEL;

use super::constants::OVERVIEW_WORDS;
use super::*;
use crate::window::tests::choose;

/// The pattern of the chorus's tune, and the degree and the name of a chord written in it, not the one under it there.
const CHORUS_TUNE: &str = "chorus tune";
const OWN_DEGREE: i64 = 4;
const OWN_CHORD: &str = "C";
/// The bars and the steps of the chorus's tune.
const CHORUS_BARS: usize = 8;
const TUNE_STEPS: usize = 128;
/// A glass on which some of the tune's steps are on screen, and shares of the way across the overview: past those, and
/// near the overview's end.
const NARROW_ROOM: UiGlassRoom = UiGlassRoom { lines: TALL_ROOM.lines, columns: 160 };
const PAST_THE_FRAME: f64 = 0.5;
const NEAR_THE_END: f64 = 0.95;
/// How many dots the frame's ends may be from the steps they are at, as each end is on a whole dot.
const DOTS_APART: f64 = 2.0;
/// How long a frame lasts, and the frames shown as the pattern plays.
const FRAME: Duration = Duration::from_millis(50);
const FRAMES: usize = 40;
/// The heights of glass the Roll is drawn on in turn, and the rows an octave of a scale of seven notes has.
const HEIGHTS: std::ops::Range<u16> = 10..60;
const OCTAVE_ROWS: usize = 7;
/// The tune's first two steps, over which are the first bar's number and its chord's name.
const FIRST_STEPS: std::ops::Range<usize> = 1..3;

/// The reader on the chorus's tune, some of its steps on screen.
fn on_narrow_tune() -> UiDescriptionReader {
    let mut reader = on_chorus_tune();
    reader.send(UiUserInput::Room(NARROW_ROOM));
    reader
}

/// The step the pattern's cursor is on, and its pitch.
fn cursor(reader: &UiDescriptionReader) -> (usize, Option<i64>) {
    let cursor = reader.window().session.navigation.trail().top().pattern.cursor();
    (cursor.step, cursor.pitch)
}

/// The frame is around the steps on screen: as far along the overview as they are along the pattern.
fn assert_frame_is_around(reader: &UiDescriptionReader, step_count: usize) {
    let shown = roll(reader);
    let overview = shown.overview().expect("the overview");
    let steps = reader.steps_on_screen().expect("the steps on screen");
    let (across, frame) = (overview.across(), overview.frame());
    let dot = |step: usize| {
        let share = step as f64 / step_count as f64;
        f64::from(across.start) + share * f64::from(across.end - across.start)
    };
    for (end, step) in [(frame.start, steps.start), (frame.end, steps.end)] {
        let apart = (f64::from(end) - dot(step)).abs();
        assert!(apart <= DOTS_APART, "the frame {frame:?} is around {steps:?}");
    }
}

/// Over the Roll is the whole pattern small: how many bars it has, its bar lines, its chords' names and a frame around
/// the part on screen (9).
#[test]
fn over_the_roll_is_the_whole_pattern_small_with_its_bars_chords_and_the_part_on_screen() {
    let reader = on_narrow_tune();
    let shown = roll(&reader);
    let overview = shown.overview().expect("the overview");
    assert_eq!(overview.words(), OVERVIEW_WORDS);
    assert_eq!(overview.bar_lines(), CHORUS_BARS);
    let steps = reader.steps_on_screen().expect("the steps on screen");
    assert!(steps.len() < TUNE_STEPS, "some of the steps are off screen: {steps:?}");
    assert_frame_is_around(&reader, TUNE_STEPS);
    assert_own_chords_are_named_first();
}

/// The overview names the chords written in the pattern too, and of two that start together the pattern's own.
fn assert_own_chords_are_named_first() {
    let mut window = test_window();
    let written = window.session.document.change_pattern(CHORUS_TUNE, |tune| {
        tune.set_value(PatternRowWords::DEGREE, FIRST_HALF, Some(Data::whole(OWN_DEGREE)))?;
        tune.set_value(PatternRowWords::CHORD, FIRST_HALF, Some(Data::text(DIATONIC_TRIAD)))?;
        Ok::<_, Refused>(())
    });
    written.expect("the chord is written");
    let mut reader = on_clips_roll(window, TUNES, CHORUS);
    reader.send(UiUserInput::Room(WIDE_ROOM));
    let words = |reader: &UiDescriptionReader| roll(reader).overview().expect("it").words();
    let [bars, label, under @ ..] = OVERVIEW_WORDS;
    assert_eq!(words(&reader), [bars, label, OWN_CHORD], "with no track in Chords from");
    choose_in(&mut reader, MSG_CHORDS_FROM_LABEL, &format!("{TEST_TRACK} ({CHORUS})"));
    // The first bar's chord under the tune is struck again later in the bar, and has its name there.
    let expected = [&[bars, label, OWN_CHORD], &under[..]].concat();
    assert_eq!(words(&reader), expected, "over the chords of another track");
}

/// A click on the overview shows the steps there, and a drag of the frame scrolls with the pointer; the cursor and the
/// notes stay, and the next key that moves the cursor brings the view back to it (10).
#[test]
fn a_click_and_a_drag_on_the_overview_move_the_view_and_a_cursor_key_brings_it_back() {
    let mut reader = on_narrow_tune();
    let (at, set) = (cursor(&reader), reader.window().session.document.setlist().clone());
    let cell = |reader: &UiDescriptionReader, share: f64| {
        roll(reader).overview().expect("the overview").cell_at(share)
    };
    let middle = cell(&reader, PAST_THE_FRAME);
    reader.drag_in_drawing(middle, &[middle]);
    let clicked = reader.steps_on_screen().expect("the steps on screen");
    assert!(clicked.contains(&(TUNE_STEPS / 2)) && clicked.start > 0, "{clicked:?}");
    assert_frame_is_around(&reader, TUNE_STEPS);
    let end = cell(&reader, NEAR_THE_END);
    reader.drag_in_drawing(middle, &[end]);
    let dragged = reader.steps_on_screen().expect("the steps on screen");
    assert_eq!(dragged.end, TUNE_STEPS, "as far as the pattern goes");
    assert!(dragged.start > clicked.start);
    assert_eq!(cursor(&reader), at, "the cursor stays");
    assert_eq!(*reader.window().session.document.setlist(), set, "the notes stay");
    reader.press(Key::Right);
    let steps = reader.steps_on_screen().expect("the steps on screen");
    assert_eq!(cursor(&reader).0, at.0 + 1, "a step on from where it was");
    assert!(steps.contains(&(at.0 + 1)), "the view is back at the cursor: {steps:?}");
}

/// As the pattern plays by Listen, a thin line crosses the overview from its left on (11).
#[test]
fn a_line_crosses_the_overview_as_the_pattern_plays() {
    let reader = on_narrow_tune();
    let across = roll(&reader).overview().expect("the overview").across();
    let mut window = reader.into_window();
    let clock = TestClock::default();
    window.session.playback.use_test_clock(&clock);
    assert_eq!(window.frame().overview_play_head, None, "no line where nothing plays");
    window.perform(choose(Command::Listen));
    let mut dots = Vec::new();
    for _ in 0..FRAMES {
        clock.advance(FRAME);
        window.tick();
        dots.extend(window.frame().overview_play_head);
    }
    window.perform(choose(Command::Stop));
    assert!(dots.len() > FRAMES / 2, "a line while it plays: {dots:?}");
    assert!(dots.windows(PAIR).all(|pair| pair[0] <= pair[1]), "from the left on: {dots:?}");
    assert!(dots.first() < dots.last(), "it moves: {dots:?}");
    let is_inside = |dot: &f64| (f64::from(across.start)..=f64::from(across.end)).contains(dot);
    assert!(dots.iter().all(is_inside), "inside the overview: {dots:?}");
}

/// A pattern whose steps all fit has the frame around all of it (12).
#[test]
fn a_pattern_that_fits_whole_has_the_frame_around_all_of_it() {
    let mut reader = on_clips_roll(window_with_bass_of_a_bar(), BASS, CHORUS);
    reader.send(UiUserInput::Room(NARROW_ROOM));
    let shown = roll(&reader);
    let overview = shown.overview().expect("the overview");
    assert_eq!(overview.frame(), overview.across());
    let count = shown.steps().len().to_string();
    assert_eq!(reader.value(MSG_STEPS_SHORT_LABEL), count, "every step on screen");
}

/// On a low glass the overview is not drawn where the Roll would have fewer rows than an octave; the row of bars and
/// chords is drawn on every glass (14).
#[test]
fn a_low_glass_has_no_overview_where_the_roll_would_have_less_than_an_octave_of_rows() {
    let mut reader = on_narrow_tune();
    let mut heights = [0, 0];
    for lines in HEIGHTS {
        reader.send(UiUserInput::Room(UiGlassRoom { lines, ..NARROW_ROOM }));
        let shown = roll(&reader);
        let words = shown.words_over(FIRST_STEPS);
        assert!(
            words.starts_with(&format!("{} G", 1)),
            "the first bar's number on {lines} lines: {words}"
        );
        let has_overview = shown.overview().is_some();
        heights[usize::from(has_overview)] += 1;
        let rows = shown.rows().len();
        assert!(!has_overview || rows >= OCTAVE_ROWS, "{rows} rows on {lines} lines");
    }
    assert!(heights.iter().all(|count| *count > 0), "with and without it: {heights:?}");
}
