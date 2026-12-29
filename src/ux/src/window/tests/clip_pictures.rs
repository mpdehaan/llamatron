// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The picture of its pattern each clip shows on Arrange: a melody's notes and a kit's strikes, each at its step; sent
//! once, and again only where the pattern's own notes change; and the boxes of a clip's passes.

use std::collections::BTreeSet;
use std::slice::from_ref;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_drawing::clip_picture::{ClipPicture, PICTURE_ACROSS, PICTURE_DOWN};
use llamatron_math::Rational;
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::constants::tabs;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::objects::pattern::{time_signature_played, Pattern};
use llamatron_model::objects::track_type::{TrackType, TRACK_TYPE};
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_strings::labels::{MSG_ACCENT_LABEL, MSG_LOOP_LABEL, MSG_REPEAT_LABEL};
use llamatron_tests::sets::every_demo;

use crate::testing::constants::{TEST_SCENE, TEST_TRACK};
use crate::testing::{window_of, UiDescriptionReader};
use crate::window::input::UiClickCount;
use crate::window::pattern_edits_tests::{down_into_drawing, press};
use crate::window::roll_keys_tests::{on_roll_of, roll_name};
use crate::window::tests::roll_and_sound::heard;
use crate::window::UiWindow;

const STEP_UP: Key = Key::Character(']');
const SPACE: Key = Key::Character(' ');
/// The repeats a test gives a clip, as typed and as the boxes it then shows.
const REPEATS_TYPED: i64 = 4;
const REPEATS: u32 = 4;
/// A tune's degrees by the steps they start on, up and down and then up again.
const TUNE: [(usize, i64); 4] = [(0, 1), (3, 5), (6, 3), (8, 8)];
/// The step whose note lasts longer than the others, and its Gate, of four of the pattern's steps of 1/16.
const LONG_STEP: usize = 8;
const QUARTER: Rational = Rational::from_lowest_terms(1, 4);

/// The most bytes the window sends the page as a demo opens on Arrange, a third over the largest demo's.
const MOST_BYTES_OPENING: usize = 157_000;
/// A melody of one pitch, by the steps its notes start on, and the most of its picture's height one of them takes.
const ONE_PITCH: [(usize, i64); 2] = [(0, 1), (6, 1)];
const MOST_OF_THE_HEIGHT: u16 = PICTURE_DOWN / 4;

/// Two notes of one pitch, the second starting where the first, of four steps, ends; and the least of the picture's
/// width that parts them, in its parts.
const TOUCHING: [(usize, i64); 2] = [(0, 1), (4, 1)];
const LEAST_PARTING: u16 = PICTURE_ACROSS / 60;

/// The most steps of a bar whose notes are each in a box of its own.
const MOST_STEPS_TOLD_APART: usize = 32;

/// A box as a person sees it: the step it starts on, how many it covers, and how high its foot is.
type UiSeenBox = (usize, usize, u16);

/// The boxes of a picture, from its left and at one step from the lowest.
fn seen_boxes(picture: &ClipPicture) -> Vec<UiSeenBox> {
    let (steps, across) = (usize::from(picture.steps), usize::from(PICTURE_ACROSS));
    let boxes = picture.boxes.iter().map(|shown| {
        let (left, right) = (usize::from(shown.left), usize::from(shown.left + shown.width));
        let first = (left * steps + across / 2) / across;
        let after_last = (right * steps).div_ceil(across);
        (first, after_last - first, u16::MAX - (shown.top + shown.height))
    });
    let mut seen: Vec<UiSeenBox> = boxes.collect();
    seen.sort_unstable();
    seen
}

/// Whether boxes are one above another just as their notes' pitches do.
fn stands_as_pitched(boxes: &[UiSeenBox], pitches: &[i64]) -> bool {
    let seen = || boxes.iter().zip(pitches);
    seen().all(|((_, _, foot), pitch)| {
        seen()
            .all(|((_, _, other_foot), other_pitch)| foot.cmp(other_foot) == pitch.cmp(other_pitch))
    })
}

/// The window on the Roll of a pattern of the test's tune.
fn on_tune() -> UiWindow {
    let mut values: Vec<(usize, &'static str, Data)> =
        TUNE.map(|(step, degree)| (step, PatternRowWords::DEGREE, Data::whole(degree))).to_vec();
    values.push((LONG_STEP, PatternRowWords::GATE, Data::fraction(QUARTER)));
    on_roll_of(&values)
}

/// The reader back on Arrange from the page of a pattern opened over it.
fn back_on_arrange(window: UiWindow) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::of(window);
    reader.press(Key::Escape);
    assert!(!reader.track_names().is_empty(), "ESC shows Arrange again");
    reader
}

#[test]
fn a_clips_picture_shows_each_note_at_its_step_as_long_as_it_is_heard_over_the_lower_ones() {
    let mut window = on_tune();
    let name = roll_name(&window);
    let played = heard(&mut window);
    let reader = back_on_arrange(window);
    let boxes = seen_boxes(reader.clip_picture(&name).expect("a clip shows the pattern's picture"));
    let spans: Vec<(usize, usize)> = boxes.iter().map(|(step, steps, _)| (*step, *steps)).collect();
    assert_eq!(spans, played.keys().copied().collect::<Vec<_>>());
    let pitches: Vec<i64> = played.values().flatten().copied().collect();
    assert!(stands_as_pitched(&boxes, &pitches), "{boxes:?} show {pitches:?}");
}

#[test]
fn a_melody_of_one_pitch_shows_notes_no_taller_than_a_melody_of_several() {
    let values =
        ONE_PITCH.map(|(step, degree)| (step, PatternRowWords::DEGREE, Data::whole(degree)));
    let window = on_roll_of(&values);
    let name = roll_name(&window);
    let reader = back_on_arrange(window);
    let picture = reader.clip_picture(&name).expect("a clip shows the pattern's picture");
    assert_eq!(picture.boxes.len(), ONE_PITCH.len());
    for shown in &picture.boxes {
        assert!(shown.height < MOST_OF_THE_HEIGHT, "{shown:?} is a block");
        assert!(shown.top > 0 && shown.top + shown.height < PICTURE_DOWN, "{shown:?} at an edge");
    }
}

#[test]
fn two_notes_of_one_pitch_that_touch_show_as_two_with_a_gap_between_them() {
    let values: Vec<(usize, &'static str, Data)> = TOUCHING
        .iter()
        .flat_map(|(step, degree)| {
            [
                (*step, PatternRowWords::DEGREE, Data::whole(*degree)),
                (*step, PatternRowWords::GATE, Data::fraction(QUARTER)),
            ]
        })
        .collect();
    let window = on_roll_of(&values);
    let name = roll_name(&window);
    let reader = back_on_arrange(window);
    let picture = reader.clip_picture(&name).expect("a clip shows the pattern's picture");
    let [first, second] = picture.boxes.as_slice() else { panic!("{:?}", picture.boxes) };
    assert_eq!(first.top, second.top, "both are at one height");
    let gap = second.left - (first.left + first.width);
    assert!(gap >= LEAST_PARTING, "{gap} parts between {first:?} and {second:?}");
}

/// The strikes of a kit's pattern on its first steps, each its step and its sound.
fn strikes(pattern: &Pattern, steps: usize) -> BTreeSet<(usize, i64)> {
    let hits = pattern.hits();
    let struck = |sound: i64| {
        let steps = (0..steps).filter(move |step| hits.at(sound, *step).is_some());
        steps.map(move |step| (step, sound))
    };
    hits.sounds().into_iter().flat_map(struck).collect()
}

/// The notes a pattern's own page shows that start on its first steps, each its step and its pitch or its sound.
fn written_notes(
    scope: ReadScope<'_>,
    (name, pattern): (&str, &Pattern),
    steps: usize,
) -> BTreeSet<(usize, i64)> {
    if pattern.get(&TRACK_TYPE) == TrackType::Kit {
        return strikes(pattern, steps);
    }
    let roll = Roll::of(scope, name);
    let notes = roll.notes().map(|note| (note.first_step(), note.pitch()));
    notes.filter(|(step, _)| *step < steps).collect()
}

/// What is wrong with the picture of a pattern beside its notes as written: each note's box starts at its step and
/// is as high as its pitch; or, where the steps are too short to tell apart, each note is in a box.
fn picture_problem(
    scope: ReadScope<'_>,
    pattern: (&str, &Pattern),
    picture: &ClipPicture,
) -> Option<String> {
    let steps = usize::from(picture.steps);
    let notes = written_notes(scope, pattern, steps);
    let boxes = seen_boxes(picture);
    let beats = time_signature_played(pattern.1, scope.song()).beats() as usize;
    let bar = usize::from(picture.beat) * beats;
    if bar * steps > MOST_STEPS_TOLD_APART * usize::from(PICTURE_ACROSS) {
        let stands =
            |step: usize| boxes.iter().any(|(from, wide, _)| (*from..from + wide).contains(&step));
        let lost: Vec<usize> =
            notes.iter().map(|(step, _)| *step).filter(|step| !stands(*step)).collect();
        return (!lost.is_empty()).then(|| format!("no box at {lost:?}"));
    }
    let feet: BTreeSet<(usize, u16, usize)> =
        boxes.into_iter().map(|(step, wide, foot)| (step, foot, wide)).collect();
    let boxes: Vec<UiSeenBox> =
        feet.into_iter().map(|(step, foot, wide)| (step, wide, foot)).collect();
    let starts: Vec<usize> = boxes.iter().map(|(step, ..)| *step).collect();
    let (steps, pitches): (Vec<usize>, Vec<i64>) = notes.into_iter().unzip();
    let is_right = starts == steps && stands_as_pitched(&boxes, &pitches);
    (!is_right).then(|| format!("{boxes:?} show {steps:?} at {pitches:?}"))
}

/// Every demo's clips show the notes of their patterns as written, a melody's, a drum's and a kit's.
#[test]
fn every_demos_clips_show_the_notes_of_their_patterns() {
    let mut kinds = Vec::new();
    let mut problems = Vec::new();
    for demo in every_demo() {
        let reader = UiDescriptionReader::of(window_of(&demo));
        let scope = reader.window().session.document.scope();
        for name in reader.brought_pictures() {
            let pattern = scope.setlist().pattern(name).expect("a picture is of a pattern");
            let picture = reader.clip_picture(name).expect("the picture brought");
            kinds.push(pattern.get(&TRACK_TYPE));
            let problem = picture_problem(scope, (name, pattern), picture);
            problems.extend(problem.map(|text| format!("{} {name}: {text}", demo.display())));
        }
    }
    let has_every_kind = TrackType::ALL.iter().all(|kind| kinds.contains(kind));
    assert!(has_every_kind, "the demos have patterns of each kind of track");
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// Everything the window sends the page as a demo opens on Arrange, its clips' pictures among it, stays small however
/// long the song.
#[test]
fn every_demo_opens_on_arrange_with_few_bytes() {
    for demo in every_demo() {
        let sent = serde_json::to_string(&window_of(&demo).description()).expect("it is written");
        let count = sent.len();
        assert!(count <= MOST_BYTES_OPENING, "{} opens with {count} bytes", demo.display());
    }
}

#[test]
fn a_note_changed_in_a_pattern_changes_its_clips_picture_and_no_other_is_brought_again() {
    let window = on_tune();
    let name = roll_name(&window);
    let reader = back_on_arrange(window);
    let before = reader.clip_picture(&name).cloned();
    assert!(before.is_some() && reader.brought_pictures().len() > 1, "every picture is brought");
    let mut window = reader.into_window();
    assert!(window.open(PageAddress::pattern(&name)));
    down_into_drawing(&mut window, tabs::ROLL);
    press(&mut window, &[SPACE]);
    let reader = back_on_arrange(window);
    assert_eq!(reader.brought_pictures(), from_ref(&name));
    assert_ne!(reader.clip_picture(&name), before.as_ref());
}

#[test]
fn a_move_of_the_cursor_and_a_changed_setting_bring_no_picture() {
    let mut reader = UiDescriptionReader::new();
    assert!(!reader.brought_pictures().is_empty(), "the first description brings the pictures");
    for arrow in [Key::Down, Key::Right, Key::Left, Key::Up] {
        reader.press(arrow);
        assert!(reader.brought_pictures().is_empty(), "{arrow:?} brings none");
    }
    assert!(reader.click(TEST_TRACK, UiClickCount::Double));
    assert!(reader.move_to(MSG_ACCENT_LABEL));
    let steps = reader.window().session.document.undo_step_count();
    reader.press(STEP_UP);
    assert!(reader.window().session.document.undo_step_count() > steps, "the setting changes");
    reader.press(Key::Escape);
    assert!(!reader.track_names().is_empty(), "Arrange shows again");
    assert!(reader.brought_pictures().is_empty(), "a setting changed brings none");
}

#[test]
fn a_clip_that_repeats_a_few_times_shows_a_box_for_each_pass_and_one_that_loops_none() {
    let passes = |reader: &UiDescriptionReader| {
        reader.clip(TEST_TRACK, TEST_SCENE).map(|clip| (clip.passes, clip.has_pass_boxes))
    };
    // The tests' clip loops, and its page shows its Repeat only once its Loop is off.
    let flip_loop = |reader: &mut UiDescriptionReader| {
        assert!(reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double));
        assert!(reader.click(MSG_LOOP_LABEL, UiClickCount::Single));
        reader.press(SPACE);
    };
    let mut reader = UiDescriptionReader::new();
    flip_loop(&mut reader);
    assert!(reader.click(MSG_REPEAT_LABEL, UiClickCount::Single));
    reader.press(Key::Enter);
    assert!(reader.type_in_box(&REPEATS_TYPED.to_string()), "ENTER opens the Repeat's box");
    reader.press(Key::Enter);
    reader.press(Key::Escape);
    assert_eq!(passes(&reader), Some((REPEATS, true)));
    flip_loop(&mut reader);
    reader.press(Key::Escape);
    assert_eq!(passes(&reader), Some((1, false)));
}

/// A press marks what it is on before the pointer moves or lets go, so that a drag shows at once what it moves.
#[test]
fn a_press_on_a_track_a_scene_or_a_clip_marks_it_before_it_is_let_go() {
    let places_of = |reader: &UiDescriptionReader| {
        let (track, scene) = (reader.track_names().pop()?, reader.scene_names().pop()?);
        let header = reader.track_header(&track)?;
        Some(vec![header, reader.scene_header(&scene)?, reader.cell(TEST_TRACK, TEST_SCENE)?])
    };
    let first = UiDescriptionReader::new();
    let places: Vec<Focus> =
        places_of(&first).expect("the tests' set has a track, a scene and a clip");
    for place in places {
        let mut reader = UiDescriptionReader::new();
        assert_ne!(reader.cursor(), Some(place.clone()), "the cursor starts elsewhere");
        assert!(reader.press_place(&place));
        assert_eq!(reader.cursor(), Some(place));
    }
}
