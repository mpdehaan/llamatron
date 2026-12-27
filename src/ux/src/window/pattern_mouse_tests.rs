// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The piano roll and a kit's grid by the mouse, as the page sends a person's clicks and drags on their characters: a
//! click on an empty cell of the roll puts a note there as Space does and plays it, a click on a note only moves the
//! cursor, a note dragged by its body moves and by its right edge stretches, as one undo step, leaving a note it passes
//! over as it was; a press on an empty cell and a drag draws a note as long as the drag; two clicks on a note open its
//! Chord dialog; a click on a kit's voice puts a hit there as Space does.
//! On the steps one click, wherever the cursor stood, flips a toggle and opens a row of choices' picker under its cell.

use std::collections::BTreeMap;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_drawing::drawn::{DotArea, Role};
use llamatron_math::Rational;
use llamatron_model::commands::dialog::DialogInput;
use llamatron_model::file::constants::file_format::{
    Accidental, ChordSymbol, GateModifier, PatternRowWords,
};
use llamatron_model::objects::pattern::kit_hits::{HitVelocity, KitHit, NEW_HIT};
use llamatron_model::objects::pattern::kit_lanes::KitLane;
use llamatron_model::objects::pattern::notes::{note_span, value};
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::objects::pattern::rows::{RowKind, MAX_GATE};
use llamatron_model::objects::pattern::{ENTRY_SIZE, STEP_SIZE};
use llamatron_model::pages::pattern_cursor::KitCursorRow;
use llamatron_model::pages::pattern_rows::RowName;
use llamatron_playback::realtime::preview::PreviewSource;
use llamatron_session::history::HistoryDirection;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::open_dialog::OpenDialog;
use llamatron_session::prompts::Reply;
use llamatron_strings::text::errors::ERR_NOTHING_TO_SPLIT;

use super::*;
use crate::description::subwindow::UiSubwindowDescription;
use crate::looks::bespoke::pattern::shown_pattern;
use crate::testing::constants::BORROWED_SCALES;
use crate::testing::{box_areas, cell_dropdown, UiDescriptionReader};
use crate::window::drum_roll_tests;
use crate::window::input::{UiDragPhase, UiGlassRoom, UiModifiers, UiUserInput};
use crate::window::kit_keys_tests::on_kit;
use crate::window::pattern_edits_tests::{press, set};
use crate::window::pattern_keys_tests::{cursor_row, on_grid, open_every_section};
use crate::window::roll_keys_tests::{
    is_heard, listened_notes, on_empty_roll, on_roll_of, roll_name, UiSentNote, UiStepValue,
};
use crate::window::tests::roll_and_sound::{drawn, heard, TALL_ROOM};
use crate::window::tests::type_and_answer;

const SPACE_KEY: Key = Key::Space;
const LISTEN_KEY: Key = Key::Character('l');
/// Opens the Chord dialog on the note under the cursor, whose chords Down goes through and ENTER chooses.
const CHORD_KEY: Key = Key::Character('h');
const SPLIT_KEY: Key = Key::Character('x');
const LONGER_KEY: Key = Key::Character(']');
const SHORTER_KEY: Key = Key::Character('[');
const DOWN_KEY: Key = Key::Down;
const ENTER_KEY: Key = Key::Enter;
/// How many steps the tests drag a note along or stretch it by.
const STEPS_DRAGGED: usize = 2;
/// The steps a note entered on the voiced beat lasts, its Entry size 1/8 over steps of 1/16.
const VOICED_ENTRY: usize = 2;
/// Entry sizes of one step and of four, on a pattern with steps of 1/16.
const SIXTEENTH: &str = "1/16";
const QUARTER: &str = "1/4";
/// A gate of a quarter note.
const QUARTER_GATE: Rational = Rational::from_lowest_terms(1, 4);
/// A step size of a half note.
const HALF: &str = "1/2";
const QUARTER_STEPS: usize = 4;
/// The chord a note that borrows a scale holds, and how many half steps it is dragged down by at most.
const TRIAD: &str = ChordSymbol::SCALE_TRIAD;
const HALF_STEPS_DRAGGED: i64 = 5;

/// The target of the page's drawing.
fn drawing(window: &mut UiWindow) -> UiTargetId {
    let _ = window.description();
    let grid = window.live_page().and_then(|page| page.grid);
    grid.and_then(|grid| grid.target).expect("the page's drawing")
}

/// A press of the main button on a character of a target.
fn pressed(target: UiTargetId, cell: UiGridCell, clicks: UiClickCount) -> UiUserInput {
    let button = UiPointerButton::Main;
    UiUserInput::Pointer(UiPointerPress { target, button, clicks, cell: Some(cell) })
}

/// A step of a drag begun on a target, the pointer over a character of it.
fn dragged(target: UiTargetId, phase: UiDragPhase, cell: UiGridCell) -> UiUserInput {
    let modifiers = UiModifiers::default();
    let (fraction, over, cell) = (0.0, Some(target), Some(cell));
    UiUserInput::Drag(UiDragStep { target, phase, fraction, over, modifiers, cell })
}

/// A click on a character of the page's drawing, let go where it was pressed.
fn click(window: &mut UiWindow, cell: UiGridCell) {
    let target = drawing(window);
    window.perform(pressed(target, cell, UiClickCount::Single));
    window.perform(dragged(target, UiDragPhase::End, cell));
}

/// A press on a character of the page's drawing, moved over others in turn and let go on the last, the page described
/// after each, as the window draws it.
fn drag(window: &mut UiWindow, from: UiGridCell, through: &[UiGridCell]) {
    let target = drawing(window);
    window.perform(pressed(target, from, UiClickCount::Single));
    let _ = window.description();
    for (place, cell) in through.iter().enumerate() {
        let phase = if place == 0 { UiDragPhase::Start } else { UiDragPhase::Move };
        window.perform(dragged(target, phase, *cell));
        let _ = window.description();
    }
    let last = through.last().copied().unwrap_or(from);
    window.perform(dragged(target, UiDragPhase::End, last));
}

/// The first character of the roll's drawing whose cell is wanted.
fn cell_where(window: &mut UiWindow, wanted: impl Fn(RollSpot) -> bool) -> UiGridCell {
    let _ = drawing(window);
    let shown = shown_pattern(&window.session.document, window.session.navigation.trail().top())
        .expect("a pattern");
    let found = drawn_cells(window)
        .into_iter()
        .find(|cell| window.roll_spot(&shown, *cell).is_some_and(&wanted));
    found.expect("a cell drawn")
}

/// Every character of the page's drawing, line by line.
fn drawn_cells(window: &UiWindow) -> Vec<UiGridCell> {
    let grid = window.live_page().and_then(|page| page.grid).expect("the page's drawing");
    (0..)
        .zip(&grid.drawing.lines)
        .flat_map(|(line, text)| {
            (0..text.chars().count() as u32).map(move |column| UiGridCell::new(line, column))
        })
        .collect()
}

/// The cell of a step at a pitch, on its body or its right edge.
fn spot_cell(window: &mut UiWindow, pitch: i64, step: usize, grip: RollGrip) -> UiGridCell {
    cell_where(window, |spot| spot == RollSpot { pitch, step, grip })
}

/// The first character of the body of each cell the roll draws, by its step and its pitch.
fn body_cells(window: &mut UiWindow) -> BTreeMap<(usize, i64), UiGridCell> {
    let _ = drawing(window);
    let shown = window.shown_pattern().expect("a pattern");
    let mut cells = BTreeMap::new();
    for cell in drawn_cells(window) {
        let spot = window.roll_spot(&shown, cell).filter(|spot| spot.grip == RollGrip::Body);
        if let Some(spot) = spot {
            cells.entry((spot.step, spot.pitch)).or_insert(cell);
        }
    }
    cells
}

/// The first empty step drawn with a step free after it for the tests' drags, and the pitch of the roll's cursor row.
fn empty_spot(window: &mut UiWindow) -> RollSpot {
    let name = roll_name(window);
    let roll = Roll::of(window.session.document.scope(), &name);
    let is_free = |step: usize| {
        (step..=step + 2 * STEPS_DRAGGED).all(|each| !roll.covering.contains_key(&each))
    };
    let steps = roll.pattern.step_count() as usize;
    let step = (0..steps.saturating_sub(2 * STEPS_DRAGGED)).find(|step| is_free(*step));
    let step = step.unwrap_or_else(|| panic!("no room in {:?} of {steps}", roll.covering));
    drop(roll);
    let cell = cell_where(window, |spot| spot.step == step && spot.grip == RollGrip::Body);
    let shown = shown_pattern(&window.session.document, window.session.navigation.trail().top())
        .expect("a pattern");
    window.roll_spot(&shown, cell).expect("the empty cell")
}

/// The pitch the note starting on a step sounds, where one starts there.
fn pitch_at(window: &UiWindow, step: usize) -> Option<i64> {
    let name = roll_name(window);
    let roll = Roll::of(window.session.document.scope(), &name);
    roll.pattern.has_sound(step).then(|| roll.pitch_of(step)).flatten()
}

#[test]
fn a_click_on_an_empty_cell_puts_a_note_as_space_does_and_plays_it() {
    let mut window = on_empty_roll();
    let spot = empty_spot(&mut window);
    let mut by_key = on_empty_roll();
    by_key.session.navigation.trail_mut().top_mut().pattern.go_to_step(spot.step);
    by_key.session.navigation.trail_mut().top_mut().pattern.go_to_pitch(Some(spot.pitch));
    press(&mut by_key, &[SPACE_KEY]);
    let steps = window.session.document.undo_step_count();
    let cell = spot_cell(&mut window, spot.pitch, spot.step, RollGrip::Body);
    click(&mut window, cell);
    assert_eq!(set(&window), set(&by_key), "the click puts the note Space puts");
    assert_eq!(window.session.document.undo_step_count(), steps + 1, "one undo step");
    assert_eq!(window.session.navigation.trail().top().cursor, Some(Focus::GridCell));
    assert_eq!(
        window.session.navigation.trail().top().pattern.step(),
        spot.step,
        "the cursor on the cell clicked"
    );
    let heard = window.session.playback.preview().playing();
    assert_eq!(heard, Some(&PreviewSource::Note(roll_name(&window))), "the note is heard");
    let before = set(&window);
    click(&mut window, cell);
    assert_eq!(set(&window), before, "a click on a note leaves it");
    assert_eq!(pitch_at(&window, spot.step), Some(spot.pitch));
}

/// While the pattern is listened to, a note put by a click or by Space leaves the listening playing, which plays the
/// note from its next time round, in place of hearing the note once (2937).
#[test]
fn a_note_put_while_listening_leaves_the_listening_playing() {
    let mut window = on_empty_roll();
    let name = roll_name(&window);
    let spot = empty_spot(&mut window);
    press(&mut window, &[LISTEN_KEY]);
    let listening = |window: &UiWindow| {
        matches!(
            window.session.playback.preview().playing(),
            Some(PreviewSource::Pattern(heard)) if heard.pattern == name
        )
    };
    assert!(listening(&window), "L listens to the pattern");
    let cell = spot_cell(&mut window, spot.pitch, spot.step, RollGrip::Body);
    let before = set(&window);
    click(&mut window, cell);
    assert_ne!(set(&window), before, "the click puts a note");
    assert!(listening(&window), "the note put by a click leaves the listening playing");
    press(&mut window, &[SPACE_KEY]);
    assert!(listening(&window), "Space leaves the listening playing");
    press(&mut window, &[LISTEN_KEY]);
}

#[test]
fn a_note_dragged_by_its_body_moves_and_one_undo_takes_it_back() {
    let mut window = on_empty_roll();
    let spot = empty_spot(&mut window);
    let cell = spot_cell(&mut window, spot.pitch, spot.step, RollGrip::Body);
    click(&mut window, cell);
    let before = set(&window);
    let other = cell_where(&mut window, |each| {
        each.step == spot.step + STEPS_DRAGGED
            && each.pitch != spot.pitch
            && each.grip == RollGrip::Body
    });
    let to = window.roll_spot(
        &shown_pattern(&window.session.document, window.session.navigation.trail().top())
            .expect("a pattern"),
        other,
    );
    let to = to.expect("a cell to drag to");
    drag(&mut window, cell, &[other]);
    assert_eq!(pitch_at(&window, spot.step), None, "the step left is empty");
    assert_eq!(pitch_at(&window, to.step), Some(to.pitch), "the note starts where it was dropped");
    window.session.step_history(HistoryDirection::Undo);
    assert_eq!(set(&window), before, "one undo step takes the whole drag back");
}

/// A note that borrows a scale goes to each row it is dragged to, and a chord that does to each row clicked on its
/// step, and it goes on borrowing the scale.
#[test]
fn a_note_that_borrows_a_scale_goes_to_the_row_it_is_dragged_to() {
    let chords = [None, Some(TRIAD)];
    let steps = BORROWED_SCALES.into_iter().flat_map(|kind| chords.map(|chord| (kind, chord)));
    for (kind, chord) in steps {
        let mut window = on_empty_roll();
        let name = roll_name(&window);
        let spot = empty_spot(&mut window);
        let cell = spot_cell(&mut window, spot.pitch, spot.step, RollGrip::Body);
        click(&mut window, cell);
        let borrowed = window.session.document.change_pattern(&name, |pattern| {
            pattern.set_value(PatternRowWords::CHORD, spot.step, chord.map(Data::text))?;
            let scale = Some(Data::text(kind));
            pattern.set_value(PatternRowWords::CHORD_SCALE, spot.step, scale).map_err(Refused::from)
        });
        assert!(borrowed.is_ok(), "the step takes its values");
        // The scale's own rows, which are drawn whatever the pattern plays, under the row the note was put on.
        let roll = Roll::of(window.session.document.scope(), &name);
        let below = spot.pitch - HALF_STEPS_DRAGGED..spot.pitch;
        let rows: Vec<i64> = below.rev().filter(|row| roll.is_degree(*row)).collect();
        for pitch in rows {
            let from = pitch_at(&window, spot.step).expect("the note");
            let start = spot_cell(&mut window, from, spot.step, RollGrip::Body);
            let end = spot_cell(&mut window, pitch, spot.step, RollGrip::Body);
            match chord {
                None => drag(&mut window, start, &[end]),
                Some(_) => click(&mut window, end),
            }
            assert_eq!(pitch_at(&window, spot.step), Some(pitch), "{kind}, its chord {chord:?}");
        }
        let roll = Roll::of(window.session.document.scope(), &name);
        let scale = value(roll.pattern, PatternRowWords::CHORD_SCALE, spot.step);
        assert_eq!(scale, Some(&Data::text(kind)), "the scale goes with the note");
    }
}

/// A note's degree and its sharp or flat.
type UiDegree = (i64, Option<&'static str>);
const FIRST_SHARP: UiDegree = (1, Some(Accidental::SHARP));
/// A glass of the rows and the steps the drags go over, and few more.
const NARROW_ROOM: UiGlassRoom = UiGlassRoom { lines: 14, columns: 56 };

/// A note of the first step dragged over rows: its degree, that of the note on `FIRST_LAST`, where there is one, the
/// cells the pointer goes over, each by its step and how many half steps its row is above the note's own, and the
/// degree the note then has.
#[derive(Debug)]
struct UiRowDragCase {
    from: UiDegree,
    beside: Option<UiDegree>,
    through: &'static [(usize, i64)],
    ends: UiDegree,
}

static ROW_DRAG_CASES: [UiRowDragCase; 9] = [
    // Off the row outside the scale that only the note itself uses, off it and back on, and across it.
    UiRowDragCase { from: FIRST_SHARP, beside: None, through: &[(0, -1)], ends: (1, None) },
    UiRowDragCase { from: FIRST_SHARP, beside: None, through: &[(0, 1)], ends: (2, None) },
    UiRowDragCase {
        from: FIRST_SHARP,
        beside: None,
        through: &[(0, -1), (0, 0)],
        ends: FIRST_SHARP,
    },
    UiRowDragCase {
        from: FIRST_SHARP,
        beside: None,
        through: &[(0, 1), (0, 0), (0, -1)],
        ends: (1, None),
    },
    // Onto a row outside the scale that another note uses, and across it.
    UiRowDragCase {
        from: (2, None),
        beside: Some(FIRST_SHARP),
        through: &[(0, -1)],
        ends: FIRST_SHARP,
    },
    UiRowDragCase {
        from: (2, None),
        beside: Some(FIRST_SHARP),
        through: &[(0, -1), (0, -2)],
        ends: (1, None),
    },
    // Over that other note, whose place it takes on the way, onto its row and across it.
    UiRowDragCase {
        from: (2, None),
        beside: Some(FIRST_SHARP),
        through: &[(FIRST_LAST, 0), (FIRST_LAST, -1)],
        ends: FIRST_SHARP,
    },
    UiRowDragCase {
        from: (2, None),
        beside: Some(FIRST_SHARP),
        through: &[(FIRST_LAST, 0), (FIRST_LAST, -2)],
        ends: (1, None),
    },
    // From a row of the scale to another, the other notes of a chord leaving rows outside it.
    UiRowDragCase { from: (1, None), beside: None, through: &[(0, 2)], ends: (2, None) },
];

/// What a step holds to play a note of a degree.
fn degree_values(step: usize, (degree, accidental): UiDegree) -> Vec<UiStepValue> {
    let mut values = vec![(step, PatternRowWords::DEGREE, Data::whole(degree))];
    values.extend(accidental.map(|sign| (step, PatternRowWords::ACCIDENTAL, Data::text(sign))));
    values
}

/// A note, or a chord that holds a note outside the scale, dragged onto a row outside the scale, off it or across it
/// ends on the row the pointer is let go on, with the degree and the sharp or flat of that row: the rows stand where
/// they were when the button went down until it is let go, whichever of them the notes still use. Let go, the Roll
/// shows a row for each note it plays.
#[test]
fn a_note_dragged_over_rows_outside_the_scale_ends_on_the_pointers_row() {
    // The last one's fifth is outside the scale on its first degree, whichever scale the pattern plays in.
    for chord in [None, Some(TRIAD), Some(ChordSymbol::DIMINISHED)] {
        for case in &ROW_DRAG_CASES {
            let mut values = degree_values(0, case.from);
            values.extend(chord.map(|chord| (0, PatternRowWords::CHORD, Data::text(chord))));
            values.extend(case.beside.into_iter().flat_map(|note| degree_values(FIRST_LAST, note)));
            let mut window = on_roll_of(&values);
            window.perform(UiUserInput::Room(NARROW_ROOM));
            let own = pitch_at(&window, 0).expect("the note to drag");
            let cells = body_cells(&mut window);
            let mut through = Vec::new();
            for (step, above) in case.through {
                let cell = cells[&(*step, own + above)];
                // The pointer moves on along each row it comes to.
                through.extend([cell, UiGridCell::new(cell.line, cell.column + 1)]);
            }
            drag(&mut window, cells[&(0, own)], &through);
            let (step, above) = case.through.last().copied().expect("a cell to let go on");
            let what = (case, chord);
            assert_eq!(pitch_at(&window, step), Some(own + above), "{what:?}: the pointer's row");
            let name = roll_name(&window);
            let (degree, accidental) = case.ends;
            let held = |row: &str| held(&window, &name, row, step);
            assert_eq!(held(PatternRowWords::DEGREE), Some(Data::whole(degree)), "{what:?}");
            assert_eq!(held(PatternRowWords::ACCIDENTAL), accidental.map(Data::text), "{what:?}");
            assert_eq!(held(PatternRowWords::CHORD), chord.map(Data::text), "{what:?}");
            window.perform(UiUserInput::Room(TALL_ROOM));
            let _ = window.description();
            let heard = heard(&mut window);
            assert_eq!(drawn(&window), heard, "{what:?}: every note on a row of its own");
        }
    }
}

/// A press and a drag that take the last note off a row outside the scale, each cell by its step and how many half steps
/// its row is above that one: the note dragged off it, a note drawn over it, and a note put on its step.
const LAST_NOTE_TAKEN: [[(usize, i64); 2]; 3] =
    [[(FIRST_LAST, 0), (FIRST_LAST, -1)], [(0, -1), (FIRST_LAST, -1)], [(FIRST_LAST, -1); 2]];

/// The Roll's rows stand still from the button going down on it until it is let go, whatever the press and the drag do
/// to the notes; let go, a row outside the scale that no note uses is gone.
#[test]
fn the_rolls_rows_stand_still_until_the_button_is_let_go() {
    for [from, to] in LAST_NOTE_TAKEN {
        let on_sharp_note = || on_roll_of(&degree_values(FIRST_LAST, FIRST_SHARP));
        let mut window = on_sharp_note();
        let own = pitch_at(&window, FIRST_LAST).expect("the note outside the scale");
        let cells = body_cells(&mut window);
        let target = drawing(&mut window);
        let cell = |(step, above): (usize, i64)| cells[&(step, own + above)];
        let mut reader = UiDescriptionReader::of(on_sharp_note());
        let before = drum_roll_tests::rows_shown(&reader);
        let own_line = cell((FIRST_LAST, 0)).line;
        let (_, own_name) = before.iter().find(|(line, _)| *line == own_line).expect("its row");
        reader.send(pressed(target, cell(from), UiClickCount::Single));
        assert_eq!(drum_roll_tests::rows_shown(&reader), before, "pressed on {from:?}");
        reader.send(dragged(target, UiDragPhase::Start, cell(to)));
        assert_eq!(drum_roll_tests::rows_shown(&reader), before, "dragged to {to:?}");
        reader.send(dragged(target, UiDragPhase::End, cell(to)));
        let after = drum_roll_tests::rows_shown(&reader);
        assert!(after.iter().all(|(_, name)| name != own_name), "{own_name} in {after:?}");
    }
}

/// A note dragged up or down is heard at its new pitch, with Audition notes on, and a note dragged sideways along its
/// own pitch is not (3530 A).
#[test]
fn a_note_dragged_to_a_new_pitch_is_heard_and_one_dragged_sideways_is_not() {
    let mut window = on_empty_roll();
    let spot = empty_spot(&mut window);
    let cell = spot_cell(&mut window, spot.pitch, spot.step, RollGrip::Body);
    click(&mut window, cell);
    let _ = is_heard(&mut window);
    let sideways = cell_where(&mut window, |each| {
        each.step == spot.step + STEPS_DRAGGED
            && each.pitch == spot.pitch
            && each.grip == RollGrip::Body
    });
    drag(&mut window, cell, &[sideways]);
    assert!(!is_heard(&mut window), "a drag along its own pitch is silent");
    let other_pitch = cell_where(&mut window, |each| {
        each.step == spot.step + STEPS_DRAGGED
            && each.pitch != spot.pitch
            && each.grip == RollGrip::Body
    });
    drag(&mut window, sideways, &[other_pitch]);
    assert!(is_heard(&mut window), "a drag to a new pitch is heard");
}

#[test]
fn a_note_passed_over_in_a_drag_is_left_as_it_was() {
    let mut window = on_empty_roll();
    let spot = empty_spot(&mut window);
    let first = spot_cell(&mut window, spot.pitch, spot.step, RollGrip::Body);
    click(&mut window, first);
    let passed_step = spot.step + span_at(&window, spot.step);
    let passed = spot_cell(&mut window, spot.pitch, passed_step, RollGrip::Body);
    click(&mut window, passed);
    let beyond_step = passed_step + span_at(&window, passed_step);
    assert_eq!(pitch_at(&window, passed_step), Some(spot.pitch), "the note to pass over");
    let first = spot_cell(&mut window, spot.pitch, spot.step, RollGrip::Body);
    let beyond = spot_cell(&mut window, spot.pitch, beyond_step, RollGrip::Body);
    drag(&mut window, first, &[passed, beyond]);
    assert_eq!(pitch_at(&window, passed_step), Some(spot.pitch), "the note passed over");
    assert_eq!(pitch_at(&window, beyond_step), Some(spot.pitch), "the note dragged");
}

/// A press on an empty cell and a drag along its row draws a note from that cell to the step let go on, on the row
/// pressed though the pointer strays from it, the press and the drag one undo step.
#[test]
fn a_press_on_an_empty_cell_and_a_drag_draws_a_note_as_long_as_the_drag() {
    let mut window = on_empty_roll();
    let spot = empty_spot(&mut window);
    let before = set(&window);
    let steps = window.session.document.undo_step_count();
    let first = spot_cell(&mut window, spot.pitch, spot.step, RollGrip::Body);
    let next = spot_cell(&mut window, spot.pitch, spot.step + 1, RollGrip::Body);
    let last = cell_where(&mut window, |each| {
        each.step == spot.step + STEPS_DRAGGED
            && each.pitch != spot.pitch
            && each.grip == RollGrip::Body
    });
    drag(&mut window, first, &[next, last]);
    assert_eq!(pitch_at(&window, spot.step), Some(spot.pitch), "the note starts where pressed");
    assert_eq!(span_at(&window, spot.step), STEPS_DRAGGED + 1, "as long as the drag");
    assert_eq!(window.session.document.undo_step_count(), steps + 1, "one undo step");
    window.session.step_history(HistoryDirection::Undo);
    assert_eq!(set(&window), before, "which takes the note back");
}

/// Sets the Entry size of the pattern the window shows to a length it offers, as an undo step of its own.
fn set_entry_size(window: &mut UiWindow, length: &str) {
    let size = ENTRY_SIZE.kind().lengths().into_iter().find(|size| size.to_string() == length);
    let size = size.unwrap_or_else(|| panic!("Entry size offers {length}"));
    let name = roll_name(window);
    let sized = window.session.document.change_pattern(&name, |pattern| {
        pattern.set(&ENTRY_SIZE, Some(size)).map_err(Refused::from)
    });
    assert!(sized.is_ok(), "Entry size {length}");
    assert!(window.session.document.record_edit(), "as an undo step of its own");
}

/// With an Entry size that would reach the next note, a note drawn takes away only the notes the drag covers: a shorter
/// drag leaves the next note, a drag over it takes it, and a drag that comes back from it brings it back.
#[test]
fn a_note_drawn_by_a_drag_takes_away_only_the_notes_the_drag_covers() {
    let mut window = on_empty_roll();
    set_entry_size(&mut window, SIXTEENTH);
    let spot = empty_spot(&mut window);
    let next_step = spot.step + QUARTER_STEPS - 1;
    let next = spot_cell(&mut window, spot.pitch, next_step, RollGrip::Body);
    click(&mut window, next);
    set_entry_size(&mut window, QUARTER);
    let before = set(&window);
    let first = spot_cell(&mut window, spot.pitch, spot.step, RollGrip::Body);
    let short = spot_cell(&mut window, spot.pitch, spot.step + STEPS_DRAGGED, RollGrip::Body);
    // Past the line before the next note's step, which is the right edge of a note that ends there.
    let next = UiGridCell::new(next.line, next.column + 1);
    for (through, length, next_note) in [
        (vec![short], STEPS_DRAGGED + 1, Some(spot.pitch)),
        (vec![short, next], QUARTER_STEPS, None),
        (vec![next, short], STEPS_DRAGGED + 1, Some(spot.pitch)),
    ] {
        let steps = window.session.document.undo_step_count();
        drag(&mut window, first, &through);
        assert_eq!(span_at(&window, spot.step), length, "as long as the drag {through:?}");
        assert_eq!(pitch_at(&window, next_step), next_note, "the next note after {through:?}");
        assert_eq!(window.session.document.undo_step_count(), steps + 1, "one undo step");
        window.session.step_history(HistoryDirection::Undo);
        assert_eq!(set(&window), before, "which takes the note back");
    }
}

/// A press on another row of a chord's step and a drag gives the chord that row's pitch, as a click there does, and the
/// drag's length.
#[test]
fn a_drag_from_another_row_of_a_chord_moves_it_there_as_long_as_the_drag() {
    let mut window = on_empty_roll();
    let spot = empty_spot(&mut window);
    let root = spot_cell(&mut window, spot.pitch, spot.step, RollGrip::Body);
    click(&mut window, root);
    press(&mut window, &[CHORD_KEY, DOWN_KEY, ENTER_KEY]);
    let name = roll_name(&window);
    let chord = held(&window, &name, PatternRowWords::CHORD, spot.step);
    assert!(chord.is_some(), "the note plays a chord");
    let other = cell_where(&mut window, |each| each.step == spot.step && each.pitch != spot.pitch);
    let shown = shown_pattern(&window.session.document, window.session.navigation.trail().top());
    let pitch = window.roll_spot(&shown.expect("a pattern"), other).expect("a cell").pitch;
    let far = spot_cell(&mut window, pitch, spot.step + STEPS_DRAGGED, RollGrip::Body);
    drag(&mut window, other, &[far]);
    assert_eq!(pitch_at(&window, spot.step), Some(pitch), "at the pitch of the row pressed");
    assert_eq!(span_at(&window, spot.step), STEPS_DRAGGED + 1, "as long as the drag");
    assert_eq!(held(&window, &name, PatternRowWords::CHORD, spot.step), chord, "still the chord");
}

/// A drag that ends on the cell pressed is a click, wherever it went between: the note stays the Entry size long, of
/// two steps here, with the cursor on that cell.
#[test]
fn a_drag_let_go_on_the_cell_pressed_leaves_the_note_the_entry_size_long() {
    let mut window = drum_roll_tests::on_roll(drum_roll_tests::VOICED_BEAT);
    let spot = empty_spot(&mut window);
    let cell = spot_cell(&mut window, spot.pitch, spot.step, RollGrip::Body);
    let far_step = spot.step + VOICED_ENTRY + 1;
    let far = spot_cell(&mut window, spot.pitch, far_step, RollGrip::Body);
    for between in [cell, far] {
        drag(&mut window, cell, &[between, cell]);
        assert_eq!(span_at(&window, spot.step), VOICED_ENTRY, "the Entry size");
        let step = window.session.navigation.trail().top().pattern.step();
        assert_eq!(step, spot.step, "the cursor on the cell pressed");
        window.session.step_history(HistoryDirection::Undo);
    }
}

/// A drum whose hit rings out on its own has no length to draw: a press on an empty cell and a drag puts its one step
/// long note and moves it.
#[test]
fn a_drag_from_an_empty_cell_of_a_drum_whose_hit_rings_out_moves_the_note_put() {
    let mut window = drum_roll_tests::on_roll(drum_roll_tests::HIT_BEAT);
    let step = drum_roll_tests::EMPTY_STEP - 1;
    let cell = cell_where(&mut window, |spot| spot.step == step && spot.grip == RollGrip::Body);
    let to = step + STEPS_DRAGGED;
    let along = cell_where(&mut window, |spot| spot.step == to && spot.grip == RollGrip::Body);
    drag(&mut window, cell, &[along]);
    assert_eq!(pitch_at(&window, step), None, "the note left the cell pressed");
    assert!(pitch_at(&window, to).is_some(), "for the cell let go on");
}

/// How many steps the note starting on a step lasts.
fn span_at(window: &UiWindow, step: usize) -> usize {
    let name = roll_name(window);
    let roll = Roll::of(window.session.document.scope(), &name);
    note_span(roll.pattern, step, roll.context.step_size)
}

#[test]
fn a_note_dragged_by_its_right_edge_ends_on_the_step_let_go() {
    let mut window = on_empty_roll();
    let spot = empty_spot(&mut window);
    let start = spot_cell(&mut window, spot.pitch, spot.step, RollGrip::Body);
    click(&mut window, start);
    let span = |window: &UiWindow| span_at(window, spot.step);
    let last = spot.step + span(&window) - 1;
    let edge = spot_cell(&mut window, spot.pitch, last, RollGrip::RightEdge);
    let longer = spot_cell(&mut window, spot.pitch, spot.step + STEPS_DRAGGED, RollGrip::Body);
    drag(&mut window, edge, &[longer]);
    assert_eq!(span(&window), STEPS_DRAGGED + 1, "stretched to the step let go on");
    let edge = spot_cell(&mut window, spot.pitch, spot.step + STEPS_DRAGGED, RollGrip::RightEdge);
    let shorter = spot_cell(&mut window, spot.pitch, spot.step, RollGrip::Body);
    drag(&mut window, edge, &[shorter]);
    assert_eq!(span(&window), 1, "shortened to its own step");
}

/// With Entry size 1/16, a note put on the pattern's first step and dragged by its right edge past the last step the
/// roll draws goes on growing as the pointer moves on past it, the roll scrolling along, as far as the pattern's last
/// step.
#[test]
fn a_note_on_the_first_step_dragged_past_the_steps_drawn_stretches_to_the_patterns_end() {
    let mut window = on_empty_roll();
    let name = roll_name(&window);
    set_entry_size(&mut window, SIXTEENTH);
    let pitch = empty_spot(&mut window).pitch;
    let first = spot_cell(&mut window, pitch, 0, RollGrip::Body);
    click(&mut window, first);
    let first_last = span_at(&window, 0) - 1;
    let edge = spot_cell(&mut window, pitch, first_last, RollGrip::RightEdge);
    let steps = window.session.document.setlist().pattern(&name).expect("the pattern").step_count();
    let steps = steps as usize;
    let line_end = drawn_cells(&window)
        .into_iter()
        .filter(|cell| cell.line == edge.line)
        .map(|cell| cell.column)
        .max()
        .expect("the note's row");
    let past: Vec<UiGridCell> =
        (1..=steps as u32).map(|beyond| UiGridCell::new(edge.line, line_end + beyond)).collect();
    drag(&mut window, edge, &past);
    assert_eq!(span_at(&window, 0), steps, "stretched to the pattern's last step");
}

/// The area of the one box the page's drawing draws in a role.
fn one_box(reader: &UiDescriptionReader, role: Role) -> DotArea {
    let drawings = reader.drawings();
    let areas: Vec<DotArea> =
        drawings.into_iter().flat_map(|drawing| box_areas(drawing, role)).collect();
    assert_eq!(areas.len(), 1, "one box of {role:?}: {areas:?}");
    areas[0]
}

/// The roll's cursor is an outline wherever it stands (3280 A): hugging the whole note a click put, a little outside
/// it, and, the note taken away by Bksp, around the same empty cell; no cell of the roll is drawn inverted, and no
/// grip is drawn with the cursor, only the note's drag handle, which the pointer shows (the user, 2026-12-17).
#[test]
fn the_rolls_cursor_is_an_outline_around_a_note_and_around_an_empty_cell() {
    let mut window = on_empty_roll();
    let spot = empty_spot(&mut window);
    let cell = spot_cell(&mut window, spot.pitch, spot.step, RollGrip::Body);
    let target = drawing(&mut window);
    let mut reader = UiDescriptionReader::of(window);
    let handles = |reader: &UiDescriptionReader| reader.drawn_shapes(Role::DragHandle).len();
    reader.send(pressed(target, cell, UiClickCount::Single));
    reader.send(dragged(target, UiDragPhase::End, cell));
    let note = one_box(&reader, Role::Note);
    let cursor = one_box(&reader, Role::Cursor);
    assert!(cursor.left < note.left && cursor.left + cursor.width > note.left + note.width);
    assert!(cursor.top < note.top && cursor.top + cursor.height > note.top + note.height);
    assert_eq!(handles(&reader), 1, "the note's one drag handle");
    assert_eq!(reader.drawn_runs(Role::Cursor), 0, "nothing inverted");
    reader.press(Key::Backspace);
    assert!(reader.drawn_shapes(Role::Note).is_empty(), "Bksp takes the note away");
    let empty = one_box(&reader, Role::Cursor);
    assert_eq!((empty.left, empty.top), (cursor.left, cursor.top), "around the same cell");
    assert_eq!(handles(&reader), 0, "no handle without a note");
    assert_eq!(reader.drawn_runs(Role::Cursor), 0, "nothing inverted");
}

/// A note's length is dragged from a little past its right edge, inside its drag area, a quarter step either side of
/// the edge (3288): pressed on the empty cell just after the note, at the character beside the edge, the drag
/// stretches the note rather than putting the cursor on the empty cell.
#[test]
fn a_note_dragged_from_just_past_its_right_edge_stretches_it() {
    let mut window = on_empty_roll();
    let spot = empty_spot(&mut window);
    let start = spot_cell(&mut window, spot.pitch, spot.step, RollGrip::Body);
    click(&mut window, start);
    assert_eq!(span_at(&window, spot.step), 1, "a note of one step");
    let next = spot_cell(&mut window, spot.pitch, spot.step + 1, RollGrip::Body);
    let shown = shown_pattern(&window.session.document, window.session.navigation.trail().top())
        .expect("a pattern");
    let is_edge = |spot_at: Option<RollSpot>| {
        spot_at.is_some_and(|at| at.step == spot.step && at.grip == RollGrip::RightEdge)
    };
    let on_line = drawn_cells(&window).into_iter().filter(|cell| cell.line == start.line);
    let edge_cells: Vec<UiGridCell> =
        on_line.filter(|cell| is_edge(window.roll_spot(&shown, *cell))).collect();
    let past = *edge_cells.last().expect("the note's drag area");
    assert_eq!(past.column + 1, next.column, "the drag area reaches into the next step's cell");
    let longer = spot_cell(&mut window, spot.pitch, spot.step + STEPS_DRAGGED, RollGrip::Body);
    drag(&mut window, past, &[longer]);
    assert_eq!(span_at(&window, spot.step), 1 + STEPS_DRAGGED, "stretched from past its edge");
}

/// A note's right edge dragged over the next note stops on the step before it, as `]` does, the whole drag one undo
/// step; dragged back before the note's own start, it holds the note at one step.
#[test]
fn a_note_dragged_by_its_right_edge_is_held_to_its_limits_as_one_undo_step() {
    let mut window = on_empty_roll();
    let spot = empty_spot(&mut window);
    let next_step = spot.step + 2 * STEPS_DRAGGED;
    let next = spot_cell(&mut window, spot.pitch, next_step, RollGrip::Body);
    click(&mut window, next);
    let start = spot_cell(&mut window, spot.pitch, spot.step, RollGrip::Body);
    click(&mut window, start);
    let span = |window: &UiWindow| span_at(window, spot.step);
    let before = set(&window);
    let steps = window.session.document.undo_step_count();
    let last = spot.step + span(&window) - 1;
    let edge = spot_cell(&mut window, spot.pitch, last, RollGrip::RightEdge);
    let past = spot_cell(&mut window, spot.pitch, next_step + 1, RollGrip::Body);
    drag(&mut window, edge, &[past]);
    assert_eq!(span(&window), next_step - spot.step, "held on the step before the next note");
    assert_eq!(pitch_at(&window, next_step), Some(spot.pitch), "the next note left as it was");
    assert_eq!(window.session.document.undo_step_count(), steps + 1, "one undo step");
    let edge = spot_cell(&mut window, spot.pitch, next_step - 1, RollGrip::RightEdge);
    let before_start = spot.step.saturating_sub(1);
    let back = spot_cell(&mut window, spot.pitch, before_start, RollGrip::Body);
    drag(&mut window, edge, &[back]);
    assert_eq!(span(&window), 1, "held at one step");
    window.session.step_history(HistoryDirection::Undo);
    window.session.step_history(HistoryDirection::Undo);
    assert_eq!(set(&window), before, "each drag is one undo step");
}

/// The step a note starts on inside the four steps of the first step's note, and the step between the two.
const LATER_STEP: usize = 2;
const STEP_BETWEEN: usize = 1;
/// The last step of the first step's note where nothing ends it sooner, and a step after it.
const FIRST_LAST: usize = QUARTER_STEPS - 1;
const STEP_PAST: usize = QUARTER_STEPS + 1;
/// The later note's degree, on the row of the first or on another.
const SAME_ROW: i64 = 1;
const ANOTHER_ROW: i64 = 2;

/// The window on the Roll of a note of four steps on the first step, or of a chord, with a note of a degree starting
/// inside it, where the first note's is 1, that lasts one step or its Gate.
fn on_overlapping_notes(chord: Option<&str>, later: i64, later_gate: Option<Rational>) -> UiWindow {
    let mut values: Vec<UiStepValue> = vec![
        (0, PatternRowWords::DEGREE, Data::whole(1)),
        (LATER_STEP, PatternRowWords::DEGREE, Data::whole(later)),
        (0, PatternRowWords::GATE, Data::fraction(QUARTER_GATE)),
    ];
    values.extend(chord.map(|chord| (0, PatternRowWords::CHORD, Data::text(chord))));
    values.extend(later_gate.map(|gate| (LATER_STEP, PatternRowWords::GATE, Data::fraction(gate))));
    let mut window = on_roll_of(&values);
    window.perform(UiUserInput::Room(TALL_ROOM));
    window
}

/// The pitches of the notes on the first step, its chord's too.
fn first_pitches(window: &UiWindow) -> Vec<i64> {
    let name = roll_name(window);
    let roll = Roll::of(window.session.document.scope(), &name);
    let mut pitches = roll.ghost_pitches(0);
    pitches.extend(roll.pitch_of(0));
    pitches.into_iter().collect()
}

/// A note's drawn right edge, on a row and its last step drawn there, dragged to another step: the first step's note
/// stays on it, ends on the step let go on, and one undo takes the drag back; a click on the edge changes nothing.
fn assert_stretched(mut window: UiWindow, (pitch, last): (i64, usize), to: usize) {
    let what = (pitch, last, to);
    let (before, first) = (set(&window), pitch_at(&window, 0));
    let edge = spot_cell(&mut window, pitch, last, RollGrip::RightEdge);
    click(&mut window, edge);
    assert_eq!(set(&window), before, "{what:?}: a click on the edge changes nothing");
    let along = cell_where(&mut window, |spot| spot.pitch == pitch && spot.step == to);
    drag(&mut window, edge, &[along]);
    assert_eq!(pitch_at(&window, 0), first, "{what:?}: the note on its step");
    assert_eq!(span_at(&window, 0), to + 1, "{what:?}: ends on the step let go on");
    window.session.step_history(HistoryDirection::Undo);
    assert_eq!(set(&window), before, "{what:?}: one undo step");
}

/// The steps an edge drawn on a step is dragged to: those before it, and one after it where the note can go on.
fn steps_to_drag_to(last: usize, can_go_on: bool) -> Vec<usize> {
    let mut steps = vec![0, STEP_BETWEEN, STEP_PAST];
    steps.retain(|to| *to < last || (*to > last && can_go_on));
    steps
}

/// The right edge of a note that overlaps another is dragged where it is drawn, a chord's from any of its notes; a
/// note that ends where its pitch starts again goes no further.
#[test]
fn a_note_that_overlaps_another_is_stretched_from_its_drawn_right_edge() {
    let cases = [None, Some(TRIAD)].map(|chord| [(chord, SAME_ROW), (chord, ANOTHER_ROW)]);
    for (chord, later) in cases.concat() {
        let window = on_overlapping_notes(chord, later, None);
        let later_pitch = pitch_at(&window, LATER_STEP);
        for pitch in first_pitches(&window) {
            let is_ended = later_pitch == Some(pitch);
            let last = if is_ended { STEP_BETWEEN } else { FIRST_LAST };
            for to in steps_to_drag_to(last, !is_ended || chord.is_some()) {
                assert_stretched(on_overlapping_notes(chord, later, None), (pitch, last), to);
            }
        }
    }
}

/// A note of the first step lengthened to a step, past the notes that start after it: the first step's Chord, the later
/// notes by their step and their degree where the first's is 1, the step its end is dragged to, and how many steps it
/// then lasts.
#[derive(Debug)]
struct UiLengtheningCase {
    chord: Option<&'static str>,
    later: &'static [(usize, i64)],
    to: usize,
    lasts: usize,
}

/// The steps of a pattern a note is lengthened in to its end.
const SHORT_PATTERN: usize = 8;

static LENGTHENING_CASES: [UiLengtheningCase; 6] = [
    // Past two notes of other pitches.
    UiLengtheningCase { chord: None, later: &[(2, 2), (3, 3)], to: 5, lasts: 6 },
    // Past a note of another pitch, to where its own starts again.
    UiLengtheningCase { chord: None, later: &[(2, 2), (4, 1)], to: 6, lasts: 4 },
    // To the pattern's end.
    UiLengtheningCase { chord: None, later: &[(1, 2)], to: 7, lasts: SHORT_PATTERN },
    // A chord past a note of a pitch it has none of.
    UiLengtheningCase { chord: Some(TRIAD), later: &[(2, 2)], to: 5, lasts: 6 },
    // A chord past a note of one of its pitches, which ends that one alone.
    UiLengtheningCase { chord: Some(TRIAD), later: &[(2, 3)], to: 5, lasts: 6 },
    // A chord to where the last of its pitches starts again.
    UiLengtheningCase { chord: Some(TRIAD), later: &[(2, 1), (3, 3), (4, 5)], to: 6, lasts: 4 },
];

/// The window on the Roll of a pattern of so many steps, a note or a chord one step long on its first and a note one step
/// long on each later step given with its degree.
fn on_short_notes(steps: usize, chord: Option<&str>, later: &[(usize, i64)]) -> UiWindow {
    let mut values: Vec<UiStepValue> = std::iter::once(&(0, 1))
        .chain(later)
        .map(|(step, degree)| (*step, PatternRowWords::DEGREE, Data::whole(*degree)))
        .collect();
    values.extend(chord.map(|chord| (0, PatternRowWords::CHORD, Data::text(chord))));
    let mut window = on_roll_of(&values);
    window.perform(UiUserInput::Room(TALL_ROOM));
    change_shown_pattern(&mut window, |pattern| Ok(pattern.set_steps(steps as i128)?));
    window
}

/// The Roll's pattern changed.
fn change_shown_pattern(
    window: &mut UiWindow,
    change: impl FnOnce(&mut Pattern) -> Result<(), Refused>,
) {
    let name = roll_name(window);
    let changed = window.session.document.change_pattern(&name, change);
    changed.expect("the pattern takes the change");
    window.session.document.record_edit();
}

/// The right edge of the first step's note, one step long, dragged along its row to a step, the whole drag one undo step.
fn drag_first_edge(window: &mut UiWindow, to: usize) {
    let pitch = pitch_at(window, 0).expect("the first note");
    let (before, undo_steps) = (set(window), window.session.document.undo_step_count());
    let edge = spot_cell(window, pitch, 0, RollGrip::RightEdge);
    let through: Vec<UiGridCell> =
        (1..=to).map(|step| spot_cell(window, pitch, step, RollGrip::Body)).collect();
    drag(window, edge, &through);
    assert_eq!(window.session.document.undo_step_count(), undo_steps + 1, "one undo step");
    window.session.step_history(HistoryDirection::Undo);
    assert_eq!(set(window), before, "which takes the whole drag back");
    window.session.step_history(HistoryDirection::Redo);
}

/// `]` pressed on the first step's note, one step long, once for each step to the one it is lengthened to.
fn press_to_lengthen(window: &mut UiWindow, to: usize) {
    press(window, &vec![LONGER_KEY; to]);
}

/// The right edge of a note dragged, and `]`, take the note on past later notes of other pitches, which stay as they
/// were, to the step let go on, or to where its own pitch starts again or the pattern ends; a chord goes on whole, each
/// of its notes ending where its pitch starts again. It is drawn as long as it is heard.
#[test]
fn a_note_is_lengthened_past_later_notes_of_other_pitches() {
    for case in &LENGTHENING_CASES {
        for lengthen in [drag_first_edge, press_to_lengthen] {
            let mut window = on_short_notes(SHORT_PATTERN, case.chord, case.later);
            let later = |window: &UiWindow| -> Vec<(Option<i64>, usize)> {
                let starts = case.later.iter().map(|(step, _)| *step);
                starts.map(|step| (pitch_at(window, step), span_at(window, step))).collect()
            };
            let before = later(&window);
            lengthen(&mut window, case.to);
            assert_eq!(span_at(&window, 0), case.lasts, "{case:?}");
            assert_eq!(later(&window), before, "{case:?}: the later notes");
            let heard = heard(&mut window);
            assert!(heard.contains_key(&(0, case.lasts)), "{case:?}: heard {heard:?}");
            assert_eq!(drawn(&window), heard, "{case:?}: drawn as heard");
        }
    }
}

/// A note lengthened past a later one lasts no longer than the longest gate, four whole notes: eight steps of a half.
#[test]
fn a_note_lengthened_past_a_later_one_stops_at_the_longest_gate() {
    let (steps, longest) = (12, 8);
    for lengthen in [drag_first_edge, press_to_lengthen] {
        let mut window = on_short_notes(steps, None, &[(1, ANOTHER_ROW)]);
        let half = STEP_SIZE.kind().lengths().into_iter().find(|size| size.to_string() == HALF);
        change_shown_pattern(&mut window, |pattern| Ok(pattern.set(&STEP_SIZE, half)?));
        lengthen(&mut window, steps - 1);
        let spans: Vec<(usize, usize)> = drawn(&window).into_keys().collect();
        assert_eq!(spans, [(0, longest), (1, 1)], "drawn over four whole notes");
        let gate = held(&window, &roll_name(&window), PatternRowWords::GATE, 0);
        assert_eq!(gate, Some(Data::whole(MAX_GATE)));
    }
}

/// The steps of a half note that the longest gate lasts dotted, six whole notes.
const LONGEST_DOTTED_STEPS: usize = 12;

/// A note of another pitch on the second step, which the longest note goes on over.
const LATER_NOTE: &[(usize, i64)] = &[(1, ANOTHER_ROW)];

/// The window on the Roll of a note on the first step that the longest gate, dotted, holds to the pattern's end, with
/// the notes given after it.
fn on_longest_note(later: &[(usize, i64)]) -> UiWindow {
    let mut window = on_short_notes(LONGEST_DOTTED_STEPS, None, later);
    let half = STEP_SIZE.kind().lengths().into_iter().find(|size| size.to_string() == HALF);
    change_shown_pattern(&mut window, |pattern| {
        pattern.set(&STEP_SIZE, half)?;
        pattern.set_value(PatternRowWords::GATE, 0, Some(Data::whole(MAX_GATE)))?;
        Ok(pattern.set_value(PatternRowWords::DOT, 0, Some(Data::text(GateModifier::DOTTED)))?)
    });
    window
}

/// The first step's note and the notes after it as the Roll draws them, each by its step and how many steps it lasts.
fn drawn_spans(window: &mut UiWindow) -> Vec<(usize, usize)> {
    let _ = window.description();
    drawn(window).into_keys().collect()
}

/// A note that lasts longer than the longest gate, which the longest gate dotted makes it, is shortened a step at a
/// time by `[`, and by its right edge to any step.
#[test]
fn a_note_longer_than_the_longest_gate_is_shortened_to_any_step() {
    let mut by_key = on_longest_note(LATER_NOTE);
    assert_eq!(drawn_spans(&mut by_key), [(0, LONGEST_DOTTED_STEPS), (1, 1)], "six whole notes");
    for lasts in (1..LONGEST_DOTTED_STEPS).rev() {
        press(&mut by_key, &[SHORTER_KEY]);
        assert_eq!(by_key.session.status().text, "", "{lasts} steps are not refused");
        assert_eq!(drawn_spans(&mut by_key), [(0, lasts), (1, 1)], "a step shorter");
        let mut by_edge = on_longest_note(LATER_NOTE);
        let pitch = pitch_at(&by_edge, 0).expect("the first note");
        let last = LONGEST_DOTTED_STEPS - 1;
        let edge = spot_cell(&mut by_edge, pitch, last, RollGrip::RightEdge);
        let to = spot_cell(&mut by_edge, pitch, lasts - 1, RollGrip::Body);
        drag(&mut by_edge, edge, &[to]);
        assert_eq!(drawn_spans(&mut by_edge), [(0, lasts), (1, 1)], "by its right edge");
    }
}

/// A note that lasts longer than the longest gate is split at any step no note starts on, and a click that puts a note
/// inside it ends it there, whatever length is left on either side.
#[test]
fn a_note_longer_than_the_longest_gate_is_split_or_ended_at_any_step() {
    for at in LATER_STEP..LONGEST_DOTTED_STEPS {
        let mut split = on_longest_note(LATER_NOTE);
        let pitch = pitch_at(&split, 0).expect("the first note");
        let cell = spot_cell(&mut split, pitch, at, RollGrip::Body);
        click(&mut split, cell);
        press(&mut split, &[SPLIT_KEY]);
        let left = LONGEST_DOTTED_STEPS - at;
        assert_eq!(drawn_spans(&mut split), [(0, at), (1, 1), (at, left)], "split");
        let mut ended = on_longest_note(&[]);
        let above = cell_where(&mut ended, |spot| spot.pitch > pitch && spot.step == at);
        click(&mut ended, above);
        let first = drawn_spans(&mut ended)[0];
        assert_eq!(first, (0, at), "ended by a note put on step {at}");
    }
}

/// A click that puts a note inside one lengthened past it ends the earlier note where the new one starts.
#[test]
fn a_click_that_puts_a_note_ends_the_one_lengthened_over_its_step() {
    let mut window = on_short_notes(SHORT_PATTERN, None, &[(FIRST_LAST, ANOTHER_ROW)]);
    drag_first_edge(&mut window, STEP_PAST);
    let first = pitch_at(&window, 0).expect("the first note");
    let above = cell_where(&mut window, |spot| spot.pitch > first && spot.step == LATER_STEP);
    click(&mut window, above);
    let spans: Vec<(usize, usize)> = heard(&mut window).into_keys().collect();
    assert_eq!(spans, [(0, LATER_STEP), (LATER_STEP, 1), (FIRST_LAST, 1)], "it ends there");
}

/// What a note of four steps on the first step is made long by.
#[derive(Clone, Copy, Debug)]
enum UiHeldBy {
    Ties,
    Gate,
}

/// A note of one step drawn on the third step over a note of four on the first, with a note of another pitch on the
/// second step or without: every note then drawn, by its step and how many steps it lasts.
type UiDrawnOverCase = (UiHeldBy, bool, &'static [(usize, usize)]);

static DRAWN_OVER_CASES: [UiDrawnOverCase; 3] = [
    // Split, the rest going on after the note drawn.
    (UiHeldBy::Ties, false, &[(0, LATER_STEP), (LATER_STEP, 1), (FIRST_LAST, 1)]),
    // Ended where the note drawn starts.
    (UiHeldBy::Gate, false, &[(0, LATER_STEP), (LATER_STEP, 1)]),
    // Sounding on under both, the note between having started since.
    (UiHeldBy::Gate, true, &[(0, QUARTER_STEPS), (STEP_BETWEEN, 1), (LATER_STEP, 1)]),
];

/// A note drawn inside another splits one held by ties, ends one its Gate makes long, and leaves one sounding on where
/// a note between the two has started; and a note drawn over the start of another, on any row, takes it away.
#[test]
fn a_note_drawn_inside_another_splits_it_ends_it_or_sounds_over_it() {
    for (held_by, has_note_between, expected) in DRAWN_OVER_CASES {
        let mut values = degree_values(0, (1, None));
        values.extend(match held_by {
            UiHeldBy::Ties => (1..QUARTER_STEPS)
                .map(|step| (step, PatternRowWords::TIE, Data::Bool(true)))
                .collect(),
            UiHeldBy::Gate => vec![(0, PatternRowWords::GATE, Data::fraction(QUARTER_GATE))],
        });
        if has_note_between {
            values.extend(degree_values(STEP_BETWEEN, (ANOTHER_ROW, None)));
        }
        let mut window = on_roll_of(&values);
        let first = pitch_at(&window, 0).expect("the first note");
        let above = cell_where(&mut window, |spot| spot.pitch > first && spot.step == LATER_STEP);
        click(&mut window, above);
        assert_eq!(drawn_spans(&mut window), expected, "{held_by:?}, {has_note_between}");
    }
    let mut window = on_roll_of(&degree_values(LATER_STEP, (ANOTHER_ROW, None)));
    let later = pitch_at(&window, LATER_STEP).expect("the later note");
    let cells = body_cells(&mut window);
    let on_row_above = |step: usize| {
        let mut row = cells.iter().filter(|((at, pitch), _)| *at == step && *pitch > later);
        *row.next().expect("a row above the note").1
    };
    drag(&mut window, on_row_above(0), &[on_row_above(FIRST_LAST)]);
    assert_eq!(drawn_spans(&mut window), [(0, QUARTER_STEPS)], "the later note is taken away");
}

/// A click on a note where it sounds on under a later one takes hold of the note and puts none; the Chord dialog and
/// Split are then the note's under the cursor. Where the later note starts, the note is not split.
#[test]
fn a_note_is_taken_hold_of_where_it_sounds_on_under_a_later_one() {
    let mut window = on_overlapping_notes(None, ANOTHER_ROW, Some(QUARTER_GATE));
    let name = roll_name(&window);
    let first = pitch_at(&window, 0).expect("the first note");
    let before = set(&window);
    let cell = spot_cell(&mut window, first, FIRST_LAST, RollGrip::Body);
    click(&mut window, cell);
    assert_eq!(set(&window), before, "a click puts no note");
    let shown = shown_pattern(&window.session.document, window.session.navigation.trail().top());
    let place = shown.expect("a pattern").page(&window.session.document).note_place();
    assert_eq!(place.note_under_cursor, Some(0), "the click takes hold of the first note");
    press(&mut window, &[CHORD_KEY, DOWN_KEY, ENTER_KEY]);
    assert!(held(&window, &name, PatternRowWords::CHORD, 0).is_some(), "its Chord dialog");
    assert_eq!(held(&window, &name, PatternRowWords::CHORD, LATER_STEP), None);
    window.session.step_history(HistoryDirection::Undo);
    let start = spot_cell(&mut window, first, LATER_STEP, RollGrip::Body);
    click(&mut window, start);
    press(&mut window, &[SPLIT_KEY]);
    assert_eq!(set(&window), before, "not split where the later note starts");
    assert_eq!(window.session.status().text, ERR_NOTHING_TO_SPLIT);
    click(&mut window, cell);
    press(&mut window, &[SPLIT_KEY]);
    assert_eq!(pitch_at(&window, FIRST_LAST), Some(first), "split under the cursor");
    assert_eq!(span_at(&window, 0), FIRST_LAST, "the first part ends there");
    assert_eq!(span_at(&window, FIRST_LAST), 1, "the second lasts what is left");
    assert_eq!(span_at(&window, LATER_STEP), QUARTER_STEPS, "the later note is as it was");
}

/// The hollow bar of a chord whose root plays an octave higher ends the bar before it on its row, and a click there
/// takes hold of the chord, though the earlier note sounds on.
#[test]
fn a_chords_hollow_bar_is_taken_hold_of_where_an_earlier_note_sounds_on() {
    let mut window = on_roll_of(&[
        (0, PatternRowWords::DEGREE, Data::whole(1)),
        (LATER_STEP, PatternRowWords::DEGREE, Data::whole(1)),
        (LATER_STEP, PatternRowWords::CHORD, Data::text(TRIAD)),
        (LATER_STEP, PatternRowWords::INVERSION, Data::whole(1)),
        (0, PatternRowWords::GATE, Data::fraction(QUARTER_GATE)),
    ]);
    let root = pitch_at(&window, LATER_STEP).expect("the chord's root");
    let _ = spot_cell(&mut window, root, STEP_BETWEEN, RollGrip::RightEdge);
    let hollow = spot_cell(&mut window, root, LATER_STEP, RollGrip::Body);
    let before = set(&window);
    click(&mut window, hollow);
    assert_eq!(set(&window), before, "a click puts no note");
    press(&mut window, &[Key::Backspace]);
    assert_eq!(pitch_at(&window, LATER_STEP), None, "Bksp takes the chord away");
    assert_eq!(pitch_at(&window, 0), Some(root), "and leaves the earlier note");
}

/// Notes of a line that glide into one another go on doing so, with no gap between them, whatever is dragged or put
/// beside them: a note's right edge dragged over the next note to where its own pitch starts again, a note pressed, one
/// dragged to the step after the line, and one put there.
#[test]
fn a_glided_line_goes_on_gliding_whatever_is_dragged_beside_it() {
    let line = 0..=LATER_STEP;
    let degrees = line.clone().zip([1, ANOTHER_ROW, 1]);
    let mut values: Vec<UiStepValue> = degrees
        .map(|(step, degree)| (step, PatternRowWords::DEGREE, Data::whole(degree)))
        .collect();
    values.extend([0, STEP_BETWEEN].map(|step| (step, PatternRowWords::GLIDE, Data::Bool(true))));
    values.push((STEP_PAST, PatternRowWords::DEGREE, Data::whole(1)));
    let mut window = on_roll_of(&values);
    let sent = |window: &mut UiWindow| listened_notes(window)[line.clone()].to_vec();
    let before = sent(&mut window);
    let runs_on = |(note, next): (&UiSentNote, &UiSentNote)| note.end > next.start;
    assert!(before.iter().zip(&before[1..]).all(runs_on), "each runs on into the next: {before:?}");
    let pitch = pitch_at(&window, 0).expect("the line's first note");
    let other = pitch_at(&window, STEP_BETWEEN).expect("the line's second note");
    let edge = spot_cell(&mut window, pitch, 0, RollGrip::RightEdge);
    let past = spot_cell(&mut window, pitch, STEP_PAST, RollGrip::Body);
    drag(&mut window, edge, &[past]);
    let longer = sent(&mut window);
    assert_eq!(longer[0].end, longer[LATER_STEP].start, "dragged on to where its pitch starts");
    assert_eq!(longer[1..], before[1..], "over the second, which glides on as it did");
    window.session.step_history(HistoryDirection::Undo);
    let second = spot_cell(&mut window, other, STEP_BETWEEN, RollGrip::Body);
    click(&mut window, second);
    assert_eq!(sent(&mut window), before, "the second note pressed");
    let after_line = spot_cell(&mut window, pitch, FIRST_LAST, RollGrip::Body);
    drag(&mut window, past, &[after_line]);
    assert_eq!(pitch_at(&window, FIRST_LAST), Some(pitch), "a note dragged beside the line");
    assert_eq!(sent(&mut window), before, "beside a note dragged there");
    press(&mut window, &[Key::Backspace]);
    let put = spot_cell(&mut window, other, FIRST_LAST, RollGrip::Body);
    click(&mut window, put);
    assert_eq!(pitch_at(&window, FIRST_LAST), Some(other), "a note put beside the line");
    assert_eq!(sent(&mut window), before, "beside a note put there");
}

#[test]
fn a_click_on_a_kits_voice_puts_a_hit_as_space_does() {
    let mut window = on_kit();
    let mut by_key = on_kit();
    let target = drawing(&mut window);
    let before = set(&window);
    let clicked = drawn_cells(&window).into_iter().find(|cell| {
        window.perform(pressed(target, *cell, UiClickCount::Single));
        window.perform(dragged(target, UiDragPhase::End, *cell));
        set(&window) != before
    });
    assert!(clicked.is_some(), "a click on the kit's grid puts a hit");
    by_key.session.navigation.trail_mut().top_mut().pattern =
        window.session.navigation.trail().top().pattern.clone();
    let clicked = set(&window);
    window.session.step_history(HistoryDirection::Undo);
    assert_eq!(set(&window), before, "one undo step");
    press(&mut by_key, &[SPACE_KEY]);
    assert_eq!(set(&by_key), clicked, "the click puts the hit Space puts");
}

#[test]
fn two_clicks_on_a_note_open_its_chord_dialog() {
    let mut window = on_empty_roll();
    let spot = empty_spot(&mut window);
    let cell = spot_cell(&mut window, spot.pitch, spot.step, RollGrip::Body);
    click(&mut window, cell);
    let target = drawing(&mut window);
    window.perform(pressed(target, cell, UiClickCount::Double));
    assert!(
        matches!(window.session.dialog(), Some(OpenDialog::Chord(_))),
        "two clicks on a note open its Chord dialog"
    );
}

/// Two clicks on a note of a drum voice's roll open no dialog, a drum voice playing no chords (3895 A).
#[test]
fn two_clicks_on_a_drum_voices_note_open_no_dialog() {
    let mut window = drum_roll_tests::on_roll(drum_roll_tests::VOICED_BEAT);
    let spot = empty_spot(&mut window);
    let cell = spot_cell(&mut window, spot.pitch, spot.step, RollGrip::Body);
    click(&mut window, cell);
    assert!(window.session.dialog().is_none(), "one click puts the note");
    let target = drawing(&mut window);
    window.perform(pressed(target, cell, UiClickCount::Double));
    assert!(window.session.dialog().is_none(), "two clicks on the note open no dialog");
}

#[test]
fn a_secondary_click_on_a_note_takes_it_away_as_bksp_does() {
    let mut window = on_empty_roll();
    let spot = empty_spot(&mut window);
    let cell = spot_cell(&mut window, spot.pitch, spot.step, RollGrip::Body);
    click(&mut window, cell);
    assert_eq!(pitch_at(&window, spot.step), Some(spot.pitch), "the note put");
    let target = drawing(&mut window);
    window.perform(pressed_by(target, cell, UiPointerButton::Secondary, UiClickCount::Single));
    assert_eq!(pitch_at(&window, spot.step), None, "the secondary click takes the note away");
}

/// A press of a button on a character of a target.
fn pressed_by(
    target: UiTargetId,
    cell: UiGridCell,
    button: UiPointerButton,
    clicks: UiClickCount,
) -> UiUserInput {
    UiUserInput::Pointer(UiPointerPress { target, button, clicks, cell: Some(cell) })
}

/// The target and the character of the drawn cell, of any of the page's drawings, that puts the cursor where wanted,
/// with the level of a gauge drawn there as wanted.
fn cell_under(
    window: &mut UiWindow,
    wanted: impl Fn(&UiWindow, PatternCursor, Option<i64>) -> bool,
) -> (UiTargetId, UiGridCell) {
    let _ = window.description();
    let page = window.live_page().expect("the pattern's page");
    let grids = page.grid.iter().chain(page.sections.iter().map(|section| &section.grid));
    let cells: Vec<(UiTargetId, UiGridCell)> = grids
        .filter_map(|grid| Some((grid.target?, grid)))
        .flat_map(|(target, grid)| {
            (0..).zip(&grid.drawing.lines).flat_map(move |(line, text)| {
                let columns = 0..text.chars().count() as u32;
                columns.map(move |column| (target, UiGridCell::new(line, column)))
            })
        })
        .collect();
    let shown = shown_pattern(&window.session.document, window.session.navigation.trail().top())
        .expect("a pattern");
    let found = cells.into_iter().find(|(target, cell)| {
        let at = window.cursor_under(&shown, *target, *cell);
        at.is_some_and(|(at, level)| wanted(window, at, level))
    });
    found.expect("a cell drawn")
}

/// The target and the character of a row's cell on a step of the steps, off any gauge.
fn step_cell(window: &mut UiWindow, row: &str, step: usize) -> (UiTargetId, UiGridCell) {
    gauge_cell(window, row, step, None)
}

/// The target and the character of a row's cell on a step of the steps where a gauge drawn there stands at a level,
/// or where none is drawn.
fn gauge_cell(
    window: &mut UiWindow,
    row: &str,
    step: usize,
    level: Option<i64>,
) -> (UiTargetId, UiGridCell) {
    cell_under(window, |window, at, found| {
        if found != level {
            return false;
        }
        let document = &window.session.document;
        let shown = shown_pattern(document, window.session.navigation.trail().top());
        let shown = shown.expect("a pattern");
        let rows = shown.page(document).rows();
        let is_row = matches!(rows.reachable_row(at.row).1, RowName::Row(name) if name == row);
        at.step == step && is_row
    })
}

/// A press of the main button on a row's cell on a step of the steps, once or a second time, let go where pressed.
fn click_step(window: &mut UiWindow, row: &str, step: usize, clicks: UiClickCount) {
    let (target, cell) = step_cell(window, row, step);
    window.perform(pressed_by(target, cell, UiPointerButton::Main, clicks));
    window.perform(dragged(target, UiDragPhase::End, cell));
}

/// The window on a melodic pattern's Grid tab, every section open, and the first step that plays a note.
fn on_grid_note() -> (UiWindow, String, usize) {
    let (mut window, name) = on_grid();
    open_every_section(&mut window);
    let document = &window.session.document;
    let shown = shown_pattern(document, window.session.navigation.trail().top()).expect("a page");
    let page = shown.page(document);
    let step = (0..page.step_count()).find(|step| page.rows().is_note(*step));
    (window, name, step.expect("the pattern plays a note"))
}

/// The value a step of a pattern holds on a row.
fn held(window: &UiWindow, name: &str, row: &str, step: usize) -> Option<Data> {
    let pattern = window.session.document.setlist().pattern(name)?;
    value(pattern, row, step).cloned()
}

/// Whether a dialog asking a text in its box is open.
fn is_box_open(window: &UiWindow) -> bool {
    matches!(window.subwindow(), UiSubwindowDescription::Open { text_box: Some(_), .. })
}

/// The window with its cursor put by the keys on a row's cell of a step, as the click put another window's.
fn by_keys_on(window: &UiWindow) -> UiWindow {
    let mut by_keys = on_grid_note().0;
    by_keys.session.navigation.trail_mut().top_mut().pattern =
        window.session.navigation.trail().top().pattern.clone();
    by_keys
}

/// One click on a toggle away from the cursor flips it as Space does there, as one undo step, and moves the cursor
/// onto it (3374 A).
#[test]
fn a_click_on_a_toggle_away_from_the_cursor_flips_it_and_moves_the_cursor_there() {
    let (mut window, name, step) = on_grid_note();
    let accent = PatternRowWords::ACCENT;
    assert!(held(&window, &name, accent, step).is_none_or(|on| !on.is_true()), "off to begin");
    let steps = window.session.document.undo_step_count();
    click_step(&mut window, accent, step, UiClickCount::Single);
    assert_eq!(cursor_row(&window), (RowName::Row(accent), step), "the cursor moves there");
    assert_eq!(window.session.navigation.trail().top().cursor, Some(Focus::GridCell));
    let mut by_keys = by_keys_on(&window);
    press(&mut by_keys, &[SPACE_KEY]);
    assert_eq!(set(&window), set(&by_keys), "the click flips the toggle as Space does");
    assert_eq!(window.session.document.undo_step_count(), steps + 1, "one undo step");
}

/// Two clicks on a toggle flip it once, the second doing nothing more.
#[test]
fn a_double_click_on_a_toggle_flips_it_once() {
    let (mut window, _, step) = on_grid_note();
    let accent = PatternRowWords::ACCENT;
    click_step(&mut window, accent, step, UiClickCount::Single);
    let flipped = set(&window);
    click_step(&mut window, accent, step, UiClickCount::Double);
    assert_eq!(set(&window), flipped, "the second click flips nothing");
}

/// One click on a row of choices away from the cursor opens its choices in the dropdown under the cell, changing
/// nothing, and moves the cursor onto it (3373 B); the choice clicked is written to the step.
#[test]
fn a_click_on_a_row_of_choices_opens_its_picker_under_the_cell() {
    let (mut window, name, step) = on_grid_note();
    let accidental = PatternRowWords::ACCIDENTAL;
    let before = set(&window);
    click_step(&mut window, accidental, step, UiClickCount::Single);
    assert_eq!(set(&window), before, "nothing changes until a choice is made");
    assert_eq!(cursor_row(&window), (RowName::Row(accidental), step), "the cursor moves there");
    let rows = cell_dropdown(&window).expect("the picker stands under the cell");
    let sharp = Accidental::SHARP;
    let place = rows.iter().position(|row| row.first().map(String::as_str) == Some(sharp));
    let place = place.expect("sharp offered");
    let (choices, _) = window.session.picker().expect("the picker is open");
    window.answer_prompt(Reply::Choice(choices.keys[place].clone()));
    assert_eq!(held(&window, &name, accidental, step), Some(Data::text(sharp)));
    assert!(window.session.prompt().is_none(), "the picker closes once chosen");
}

#[test]
fn a_double_click_on_a_velocity_asks_its_number_in_a_box() {
    let (mut window, name, step) = on_grid_note();
    let velocity = PatternRowWords::VELOCITY;
    click_step(&mut window, velocity, step, UiClickCount::Single);
    click_step(&mut window, velocity, step, UiClickCount::Double);
    assert!(is_box_open(&window), "two clicks ask the velocity in a box");
    let answered = 64;
    type_and_answer(&mut window, &answered.to_string());
    assert_eq!(held(&window, &name, velocity, step), Some(Data::whole(answered)));
}

/// Two clicks on a row of choices leave its picker open under the cell, the second click let be.
#[test]
fn a_double_click_on_a_row_of_choices_leaves_its_picker_open_under_the_cell() {
    let (mut window, _, step) = on_grid_note();
    let accidental = PatternRowWords::ACCIDENTAL;
    let before = set(&window);
    click_step(&mut window, accidental, step, UiClickCount::Single);
    click_step(&mut window, accidental, step, UiClickCount::Double);
    assert_eq!(set(&window), before, "nothing changes until a choice is made");
    assert!(cell_dropdown(&window).is_some(), "the picker stands open under the cell");
}

/// A statement's part of choices, such as a Mute When's draw, asked by two clicks, stands in the dropdown under its
/// cell, as every row of choices' picker does.
#[test]
fn a_double_click_on_a_statements_part_opens_its_picker_under_the_cell() {
    let (mut window, _, step) = on_grid_note();
    let rows = shown_pattern(&window.session.document, window.session.navigation.trail().top())
        .expect("a pattern")
        .page(&window.session.document)
        .rows()
        .reachable_rows();
    let part = rows.iter().find_map(|row| match row {
        RowName::Row(name) if RowKind::of(name) == RowKind::Statement => Some(name.to_string()),
        _ => None,
    });
    let part = part.expect("a statement's row");
    click_step(&mut window, &part, step, UiClickCount::Single);
    click_step(&mut window, &part, step, UiClickCount::Double);
    let asked = window.session.prompt().map(|state| state.dialog().clone());
    let Some(dialog) = asked else { panic!("no picker") };
    assert!(matches!(dialog.input(), Some(DialogInput::Choice(_))), "a choice: {dialog:?}");
    assert!(cell_dropdown(&window).is_some(), "the picker stands under the cell");
}

/// One click on a chord's row only moves the cursor, and two open the Chord dialog, as before (3373 B leaves it).
#[test]
fn a_click_on_a_chords_row_moves_the_cursor_and_a_double_click_opens_the_chord_dialog() {
    let (mut window, _, step) = on_grid_note();
    let chord = PatternRowWords::CHORD;
    let before = set(&window);
    click_step(&mut window, chord, step, UiClickCount::Single);
    assert_eq!(cursor_row(&window), (RowName::Row(chord), step), "the cursor moves there");
    assert!(!window.has_subwindow(), "one click opens nothing");
    click_step(&mut window, chord, step, UiClickCount::Double);
    assert!(matches!(window.session.dialog(), Some(OpenDialog::Chord(_))), "the Chord dialog");
    assert_eq!(set(&window), before, "nothing changes");
}

#[test]
fn a_double_click_on_a_gate_asks_its_length_in_a_box() {
    const EIGHTH: Rational = Rational::from_lowest_terms(1, 8);
    let (mut window, name, step) = on_grid_note();
    let gate = PatternRowWords::GATE;
    click_step(&mut window, gate, step, UiClickCount::Single);
    click_step(&mut window, gate, step, UiClickCount::Double);
    assert!(is_box_open(&window), "two clicks ask the gate in a box");
    let (answered, eighth) = ("1/8", EIGHTH);
    type_and_answer(&mut window, answered);
    assert_eq!(
        held(&window, &name, gate, step),
        Some(Data::fraction(eighth)),
        "stored as its number"
    );
}

/// A gate answered in its box longer than the longest gate takes the longest, with no refusal; one of none is refused.
#[test]
fn a_gate_answered_longer_than_the_longest_takes_the_longest() {
    let (mut window, name, step) = on_grid_note();
    let gate = PatternRowWords::GATE;
    let ask = |window: &mut UiWindow, answered: &str| {
        click_step(window, gate, step, UiClickCount::Single);
        click_step(window, gate, step, UiClickCount::Double);
        type_and_answer(window, answered);
    };
    ask(&mut window, &(MAX_GATE + 1).to_string());
    assert!(!window.session.status().is_refusal, "a gate too long shows no refusal");
    let longest = Data::whole(MAX_GATE);
    assert_eq!(held(&window, &name, gate, step), Some(longest.clone()));
    ask(&mut window, &0.to_string());
    assert!(window.session.status().is_refusal, "a gate of none is refused");
    assert_eq!(held(&window, &name, gate, step), Some(longest), "the gate stays");
}

#[test]
fn a_double_click_on_a_degree_asks_its_number_in_a_box() {
    let (mut window, name, step) = on_grid_note();
    let degree = PatternRowWords::DEGREE;
    click_step(&mut window, degree, step, UiClickCount::Single);
    click_step(&mut window, degree, step, UiClickCount::Double);
    assert!(is_box_open(&window), "two clicks ask the degree in a box");
    let answered = 3;
    type_and_answer(&mut window, &answered.to_string());
    assert_eq!(held(&window, &name, degree, step), Some(Data::whole(answered)));
}

#[test]
fn a_double_click_on_an_octave_asks_it_as_the_set_numbers_it() {
    let (mut window, name, step) = on_grid_note();
    let octave = PatternRowWords::OCTAVE;
    click_step(&mut window, octave, step, UiClickCount::Single);
    let mut by_keys = on_grid_note().0;
    by_keys.session.navigation.trail_mut().top_mut().pattern =
        window.session.navigation.trail().top().pattern.clone();
    let digit = '2';
    press(&mut by_keys, &[Key::Character(digit)]);
    click_step(&mut window, octave, step, UiClickCount::Double);
    assert!(is_box_open(&window), "two clicks ask the octave in a box");
    type_and_answer(&mut window, &digit.to_string());
    let answered = held(&window, &name, octave, step);
    assert_eq!(answered, held(&by_keys, &name, octave, step), "the octave its digit types");
}

#[test]
fn a_secondary_click_on_a_cell_clears_it_as_bksp_does() {
    let (mut window, name, step) = on_grid_note();
    let velocity = PatternRowWords::VELOCITY;
    click_step(&mut window, velocity, step, UiClickCount::Single);
    let more = Key::Character(']');
    press(&mut window, &[more]);
    assert!(held(&window, &name, velocity, step).is_some(), "a velocity to clear");
    let mut by_key = on_grid_note().0;
    by_key.session.navigation.trail_mut().top_mut().pattern =
        window.session.navigation.trail().top().pattern.clone();
    press(&mut by_key, &[more, Key::Backspace]);
    let (target, cell) = step_cell(&mut window, velocity, step);
    window.perform(pressed_by(target, cell, UiPointerButton::Secondary, UiClickCount::Single));
    assert_eq!(held(&window, &name, velocity, step), None, "the secondary click clears it");
    assert_eq!(set(&window), set(&by_key), "as Bksp does");
}

/// The count of lines of the Degree gauge the page draws, its top line the highest degree.
fn gauge_lines(window: &UiWindow) -> i64 {
    let document = &window.session.document;
    let shown = shown_pattern(document, window.session.navigation.trail().top()).expect("a page");
    shown.page(document).rows().gauge_rows() as i64
}

/// A click at a height of the Degree gauge puts the step's note at the degree there, on a step with a note or without
/// one, one undo step each (2571 A).
#[test]
fn a_click_on_the_degree_gauge_sets_the_degree_at_its_height() {
    let (mut window, name, step) = on_grid_note();
    let degree = PatternRowWords::DEGREE;
    let clicked = 3;
    assert_ne!(held(&window, &name, degree, step), Some(Data::whole(clicked)));
    let rest = {
        let document = &window.session.document;
        let top = window.session.navigation.trail().top();
        let shown = shown_pattern(document, top).expect("a page");
        let page = shown.page(document);
        (0..page.step_count()).find(|each| !page.rows().is_note(*each)).expect("a step resting")
    };
    for at in [step, rest] {
        let steps = window.session.document.undo_step_count();
        let (target, cell) = gauge_cell(&mut window, degree, at, Some(clicked));
        window.perform(pressed(target, cell, UiClickCount::Single));
        window.perform(dragged(target, UiDragPhase::End, cell));
        assert_eq!(held(&window, &name, degree, at), Some(Data::whole(clicked)));
        assert_eq!(window.session.document.undo_step_count(), steps + 1, "one undo step");
    }
}

/// A drag up and down from a press on the Degree gauge puts the step's note at the degree under the pointer, past the
/// gauge's top holding at its highest degree, the whole drag one undo step (2571 A).
#[test]
fn a_drag_along_the_degree_gauge_sets_the_degree_under_the_pointer() {
    let (mut window, name, step) = on_grid_note();
    let degree = PatternRowWords::DEGREE;
    let (pressed_at, dragged_to) = (2, 5);
    let steps = window.session.document.undo_step_count();
    let (target, cell) = gauge_cell(&mut window, degree, step, Some(pressed_at));
    window.perform(pressed(target, cell, UiClickCount::Single));
    assert_eq!(held(&window, &name, degree, step), Some(Data::whole(pressed_at)));
    let (_, to) = gauge_cell(&mut window, degree, step, Some(dragged_to));
    window.perform(dragged(target, UiDragPhase::Move, to));
    assert_eq!(held(&window, &name, degree, step), Some(Data::whole(dragged_to)));
    let highest = gauge_lines(&window);
    let (_, top) = gauge_cell(&mut window, degree, step, Some(highest));
    let above = UiGridCell { line: top.line - 1, ..top };
    window.perform(dragged(target, UiDragPhase::End, above));
    assert_eq!(held(&window, &name, degree, step), Some(Data::whole(highest)), "held at the top");
    assert_eq!(window.session.document.undo_step_count(), steps + 1, "one undo step");
}

/// A secondary click on the Degree gauge takes the step's note away, as Bksp does.
#[test]
fn a_secondary_click_on_the_degree_gauge_clears_the_note_as_bksp_does() {
    let (mut window, _, step) = on_grid_note();
    let degree = PatternRowWords::DEGREE;
    let level = 1;
    let (target, cell) = gauge_cell(&mut window, degree, step, Some(level));
    window.perform(pressed_by(target, cell, UiPointerButton::Secondary, UiClickCount::Single));
    let document = &window.session.document;
    let shown = shown_pattern(document, window.session.navigation.trail().top()).expect("a page");
    assert!(!shown.page(document).rows().is_note(step), "the note is taken away");
}

/// The target and the character of a kit's cell on a row of its grid, on the step the cursor is on.
fn kit_cell(window: &mut UiWindow, row: KitCursorRow) -> (UiTargetId, UiGridCell) {
    let step = window.session.navigation.trail().top().pattern.step();
    cell_under(window, |_, at, _| at.kit == row && at.step == step)
}

/// The hit under a kit's cursor.
fn cursor_hit(window: &UiWindow) -> Option<KitHit> {
    let document = &window.session.document;
    let shown = shown_pattern(document, window.session.navigation.trail().top())?;
    shown.page(document).hit()
}

#[test]
fn a_double_click_on_a_kits_voice_leaves_the_hit_its_first_click_put() {
    let mut window = on_kit();
    let voice = window.session.navigation.trail().top().pattern.kit();
    let (target, cell) = kit_cell(&mut window, voice);
    for clicks in [UiClickCount::Single, UiClickCount::Double] {
        window.perform(pressed_by(target, cell, UiPointerButton::Main, clicks));
        window.perform(dragged(target, UiDragPhase::End, cell));
    }
    assert!(cursor_hit(&window).is_some(), "the hit put stays");
}

#[test]
fn a_double_click_on_a_kits_velocity_lane_asks_its_number_in_a_box() {
    let mut window = on_kit();
    press(&mut window, &[SPACE_KEY]);
    assert!(cursor_hit(&window).is_some(), "a hit to ask the velocity of");
    let voice = window.session.navigation.trail().top().pattern.kit().voice();
    let lane = KitCursorRow::Lane { voice, lane: KitLane::Velocity };
    let (target, cell) = kit_cell(&mut window, lane);
    for clicks in [UiClickCount::Single, UiClickCount::Double] {
        window.perform(pressed_by(target, cell, UiPointerButton::Main, clicks));
        window.perform(dragged(target, UiDragPhase::End, cell));
    }
    assert!(is_box_open(&window), "two clicks ask the lane's number in a box");
    let answered = 90;
    type_and_answer(&mut window, &answered.to_string());
    assert_eq!(cursor_hit(&window).map(|hit| hit.velocity), Some(HitVelocity::Own(answered)));
}

/// One click on a kit's Accent lane, the cursor on the voice above it, flips the hit's accent and moves the cursor onto
/// the lane (3374 A); a second click of two flips nothing more.
#[test]
fn a_click_on_a_kits_accent_lane_away_from_the_cursor_flips_the_accent() {
    let mut window = on_kit();
    press(&mut window, &[SPACE_KEY]);
    assert_eq!(cursor_hit(&window).map(|hit| hit.accent), Some(false), "an unaccented hit");
    let voice = window.session.navigation.trail().top().pattern.kit().voice();
    let lane = KitCursorRow::Lane { voice, lane: KitLane::Accent };
    let (target, cell) = kit_cell(&mut window, lane);
    for clicks in [UiClickCount::Single, UiClickCount::Double] {
        window.perform(pressed_by(target, cell, UiPointerButton::Main, clicks));
        window.perform(dragged(target, UiDragPhase::End, cell));
    }
    assert_eq!(window.session.navigation.trail().top().pattern.kit(), lane, "the cursor moves");
    assert_eq!(cursor_hit(&window).map(|hit| hit.accent), Some(true), "the accent flips once");
}

/// A click on the Velocity lane of a step with no hit puts a hit at the Default velocity there, as Space does.
#[test]
fn a_click_on_a_kits_empty_velocity_lane_puts_a_hit_at_the_default_velocity() {
    let mut window = on_kit();
    let voice = window.session.navigation.trail().top().pattern.lanes_voice();
    let lane = KitCursorRow::Lane { voice, lane: KitLane::Velocity };
    let (target, cell) = kit_cell(&mut window, lane);
    window.perform(pressed_by(target, cell, UiPointerButton::Main, UiClickCount::Single));
    window.perform(dragged(target, UiDragPhase::End, cell));
    assert_eq!(cursor_hit(&window), Some(NEW_HIT));
}

#[test]
fn a_secondary_click_on_a_kits_hit_erases_it_as_bksp_does() {
    let mut window = on_kit();
    press(&mut window, &[SPACE_KEY]);
    assert!(cursor_hit(&window).is_some(), "a hit to erase");
    let voice = window.session.navigation.trail().top().pattern.kit();
    let (target, cell) = kit_cell(&mut window, voice);
    window.perform(pressed_by(target, cell, UiPointerButton::Secondary, UiClickCount::Single));
    assert!(cursor_hit(&window).is_none(), "the secondary click erases the hit");
}
