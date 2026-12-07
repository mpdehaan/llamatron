// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The main idea's pitches, written over its rhythm in one of six shapes (WIZ-28.6): the shape gives the moves from
//! note to note, starting on a tone of the first chord; the notes on beats 1 and 3, and the long note, are then
//! settled on the nearest tone of the chord under them; and one weak note is moved a step aside, the one note a
//! listener would not expect.

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::Numeral;
use llamatron_music_theory::tune::{degree_of, eighths, step_of, TuneNote};
use llamatron_names::units::PAIR;

use crate::main_idea::rhythm::Row;
use crate::subgenre::TICKS_IN_A_BAR;

/// The octave the main idea starts in: the singer's middle.
const HOOK_OCTAVE: i64 = 4;
/// The ticks of the half bar whose start is a strong beat.
const TICKS_IN_A_STRONG_BEAT: usize = eighths(4);
/// The moves a shape is made of, in scale steps: a third up, a step either way, no move, and a leap of a fifth.
const THIRD_UP: i64 = 2;
const STEP_UP: i64 = 1;
const STEP_DOWN: i64 = -1;
const STAY: i64 = 0;
const FIFTH_UP: i64 = 4;
/// How far either way a note looks for a tone of its chord, in scale steps.
const CHORD_TONE_REACH: i64 = 3;

/// A shape a hook's notes make (MELODY, "Contour").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShapeFamily {
    RisingThroughTheChord,
    TurningAroundANote,
    LeapAndRecovery,
    RepeatedThenFalling,
    FallingThroughTheScale,
    RisingToAPeak,
}

pub const SHAPE_FAMILIES: [ShapeFamily; 6] = [
    ShapeFamily::RisingThroughTheChord,
    ShapeFamily::TurningAroundANote,
    ShapeFamily::LeapAndRecovery,
    ShapeFamily::RepeatedThenFalling,
    ShapeFamily::FallingThroughTheScale,
    ShapeFamily::RisingToAPeak,
];

impl ShapeFamily {
    /// The move into each note after the first, in scale steps, for a figure of a number of notes.
    fn moves(self, count: usize) -> Vec<i64> {
        let moves = count.saturating_sub(1);
        (0..moves).map(|place| self.move_at(place, moves)).collect()
    }

    /// The move into the note after a place, among a number of moves.
    fn move_at(self, place: usize, moves: usize) -> i64 {
        let last = place + 1 == moves;
        match self {
            ShapeFamily::RisingThroughTheChord if last => STEP_DOWN,
            ShapeFamily::RisingThroughTheChord => THIRD_UP,
            ShapeFamily::TurningAroundANote if place.is_multiple_of(PAIR) => STEP_UP,
            ShapeFamily::TurningAroundANote => STEP_DOWN,
            ShapeFamily::LeapAndRecovery if place == 0 => FIFTH_UP,
            ShapeFamily::LeapAndRecovery => STEP_DOWN,
            ShapeFamily::RepeatedThenFalling if place * 2 < moves => STAY,
            ShapeFamily::RepeatedThenFalling | ShapeFamily::FallingThroughTheScale => STEP_DOWN,
            ShapeFamily::RisingToAPeak => STEP_UP,
        }
    }

    /// Whether the shape starts high and comes down, so that it starts an octave's half higher.
    fn falls(self) -> bool {
        matches!(
            self,
            ShapeFamily::RepeatedThenFalling | ShapeFamily::FallingThroughTheScale
        )
    }
}

/// The notes of a row in a shape, over chords a bar each.
pub fn pitches(
    shape: ShapeFamily,
    row: &Row,
    chords: &[Numeral],
    generator: &mut MersenneTwister,
) -> Vec<TuneNote> {
    let mut step = starting_step(shape, chords, generator);
    let moves = shape.moves(row.len());
    let mut notes = Vec::with_capacity(row.len());
    for (place, (start, length)) in row.iter().enumerate() {
        if place > 0 {
            step += moves[place - 1];
        }
        notes.push(TuneNote {
            start: *start,
            length: *length,
            step,
        });
    }
    settle_on_chords(&mut notes, chords);
    move_one_aside(&mut notes, generator);
    notes
}

/// A tone of the first chord to start from, drawn, in the singer's middle, raised for a shape that falls.
fn starting_step(shape: ShapeFamily, chords: &[Numeral], generator: &mut MersenneTwister) -> i64 {
    let tones = chords
        .first()
        .map(|chord| chord.tones_in_key())
        .unwrap_or_default();
    let degree = tones
        .get(generator.choice_place(tones.len().max(1)))
        .copied()
        .unwrap_or(1);
    let step = step_of(degree, HOOK_OCTAVE);
    if shape.falls() {
        return step + CHORD_TONE_REACH;
    }
    step
}

/// The notes on beats 1 and 3, and the long note, moved to the nearest tone of the chord under them.
fn settle_on_chords(notes: &mut [TuneNote], chords: &[Numeral]) {
    let longest = notes.iter().map(|note| note.length).max().unwrap_or(0);
    for note in notes.iter_mut() {
        let strong = note.start.is_multiple_of(TICKS_IN_A_STRONG_BEAT) || note.length == longest;
        let chord = chords.get(note.start / TICKS_IN_A_BAR);
        if let Some(chord) = chord.filter(|_| strong) {
            note.step = nearest_tone(note.step, &chord.tones_in_key());
        }
    }
}

/// The step nearest to another whose degree is one of a chord's tones, the lower of two as near; the step itself where
/// none is in reach.
pub fn nearest_tone(step: i64, tones: &[i64]) -> i64 {
    (step - CHORD_TONE_REACH..=step + CHORD_TONE_REACH)
        .filter(|near| tones.contains(&degree_of(*near)))
        .min_by_key(|near| ((near - step).abs(), *near))
        .unwrap_or(step)
}

/// One note off the strong beats, and not the last, moved a step up or down: the figure's one surprise.
pub(crate) fn move_one_aside(notes: &mut [TuneNote], generator: &mut MersenneTwister) {
    let last = notes.len().saturating_sub(1);
    let weak: Vec<usize> = (0..last)
        .filter(|place| !notes[*place].start.is_multiple_of(TICKS_IN_A_STRONG_BEAT))
        .collect();
    if weak.is_empty() {
        return;
    }
    let place = *generator.choice(&weak);
    let aside = *generator.choice(&[STEP_UP, STEP_DOWN]);
    notes[place].step += aside;
}
