// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A chorus from a motif and operations (Schoenberg, *Fundamentals of Musical Composition*; Caplin, *Classical Form*):
//! a cell of two to four notes, said, then said again changed into a long note, is the hook; the lines are the hook,
//! the hook on other degrees, the hook's first cell said twice and rising, ending open, and the hook closing home.

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::Numeral;
use llamatron_music_theory::tune::{eighths, TuneNote};

use crate::chorus_methods::lines::{
    chorus_of, close, home_step, moved, open, settle_strong, LINE_TICKS,
};
use crate::subgenre::TICKS_IN_A_BAR;

/// A cell: each note's start and length in eighths within a bar, and the move in scale steps into each note after
/// the first.
struct Cell {
    rhythm: &'static [(usize, usize)],
    moves: &'static [i64],
}

const CELLS: [Cell; 5] = [
    Cell {
        rhythm: &[(0, 2), (2, 2), (4, 4)],
        moves: &[1, 1],
    },
    Cell {
        rhythm: &[(0, 1), (1, 1), (2, 2), (4, 4)],
        moves: &[0, 1, -1],
    },
    Cell {
        rhythm: &[(0, 3), (3, 3), (6, 2)],
        moves: &[2, -1],
    },
    Cell {
        rhythm: &[(1, 1), (2, 2), (4, 4)],
        moves: &[-1, 2],
    },
    Cell {
        rhythm: &[(0, 2), (2, 1), (3, 5)],
        moves: &[0, 2],
    },
];
/// The degrees a hook may start on, the chord's tones in the singer's middle.
const STARTING_DEGREES: [i64; 3] = [1, 3, 5];
/// How far the second statement of the cell moves, in scale steps, drawn among these.
const SECOND_STATEMENT_MOVES: [i64; 3] = [-1, 1, 2];
/// How far the hook moves for the line on other degrees, in scale steps.
const SEQUENCE_MOVES: [i64; 2] = [-1, 1];
/// How much higher each statement of the cut-short cell climbs, in scale steps.
const FRAGMENT_CLIMB: i64 = 1;
/// The fragment's statements, in its line, and the cell's notes each keeps.
const FRAGMENT_STATEMENTS: usize = 3;
const HEAD_NOTES: usize = 2;

pub fn chorus(chords: &[Numeral], generator: &mut MersenneTwister) -> Vec<TuneNote> {
    let cell = &CELLS[generator.choice_place(CELLS.len())];
    let first = home_step(*generator.choice(&STARTING_DEGREES));
    let hook = hook_of(cell, first, generator);
    let mut sequence = moved(&hook, 0, *generator.choice(&SEQUENCE_MOVES));
    open(&mut sequence);
    let mut fragment = fragment_of(cell, first);
    open(&mut fragment);
    let mut conclusion = hook.clone();
    close(&mut conclusion);
    let mut notes = chorus_of(&[hook, sequence, fragment, conclusion]);
    settle_strong(&mut notes, chords);
    notes
}

/// A cell said from a step, in a bar starting at a tick.
fn said(cell: &Cell, from: i64, bar_start: usize) -> Vec<TuneNote> {
    let mut step = from;
    let mut notes = Vec::new();
    for (place, (start, length)) in cell.rhythm.iter().enumerate() {
        if place > 0 {
            step += cell.moves[place - 1];
        }
        notes.push(TuneNote {
            start: bar_start + eighths(*start),
            length: eighths(*length),
            step,
        });
    }
    notes
}

/// The hook: the cell, then the cell again a little moved, its last note held to the line's end.
fn hook_of(cell: &Cell, first: i64, generator: &mut MersenneTwister) -> Vec<TuneNote> {
    let mut hook = said(cell, first, 0);
    let again = first + *generator.choice(&SECOND_STATEMENT_MOVES);
    hook.extend(said(cell, again, TICKS_IN_A_BAR));
    if let Some(last) = hook.last_mut() {
        last.length = LINE_TICKS - last.start;
    }
    hook
}

/// The cell's first two notes said three times, each a step higher, within the line.
fn fragment_of(cell: &Cell, first: i64) -> Vec<TuneNote> {
    let span = cell
        .rhythm
        .get(1)
        .map_or(TICKS_IN_A_BAR, |(start, length)| eighths(start + length));
    let mut notes = Vec::new();
    for statement in 0..FRAGMENT_STATEMENTS {
        let climb = first + FRAGMENT_CLIMB * statement as i64;
        notes.extend(
            said(cell, climb, statement * span)
                .into_iter()
                .take(HEAD_NOTES),
        );
    }
    notes.retain(|note| note.start < LINE_TICKS);
    notes
}
