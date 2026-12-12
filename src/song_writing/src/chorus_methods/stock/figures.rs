// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The stock figures: one bar each, on the major pentatonic, each with its place in a line (Titon, *Early Downhome
//! Blues*; van der Merwe, *Origins of the Popular Style*; Gjerdingen, *Music in the Galant Style*, for figures tied
//! to places). Composed in the idiom those describe; no counted vocabulary of chorus figures was found (judgment).
//! A figure's notes are rungs of the pentatonic ladder from the home note (0 the home note, 1 degree 2, 2 degree 3,
//! 3 degree 5, 4 degree 6, 5 the home note an octave up, -1 degree 6 below, -2 degree 5 below), and its rhythm is in
//! eighths.

/// A figure: its rhythm in eighths, its rungs, and the place of its long note, the one heard against the chord.
pub(crate) struct MelodicFigure {
    pub(crate) rhythm: &'static [(usize, usize)],
    pub(crate) rungs: &'static [i64],
    pub(crate) long: usize,
}

const fn figure(
    rhythm: &'static [(usize, usize)],
    rungs: &'static [i64],
    long: usize,
) -> MelodicFigure {
    MelodicFigure { rhythm, rungs, long }
}

/// Openers start a line, rising or holding, and end on a long 3, 5, 6 or upper home note, never the home note.
pub(crate) const OPENERS: [MelodicFigure; 7] = [
    figure(&[(0, 2), (2, 2), (4, 4)], &[3, 4, 3], 2),
    figure(&[(0, 1), (1, 1), (2, 2), (4, 4)], &[0, 1, 2, 3], 3),
    figure(&[(0, 2), (2, 1), (3, 5)], &[2, 2, 3], 2),
    figure(&[(1, 1), (2, 1), (3, 5)], &[3, 4, 5], 2),
    figure(&[(0, 1), (1, 1), (2, 2), (4, 4)], &[2, 2, 2, 3], 3),
    figure(&[(0, 3), (3, 1), (4, 4)], &[5, 4, 3], 2),
    figure(&[(1, 1), (2, 1), (3, 1), (4, 4)], &[0, 4, 0, 1], 3),
];
/// The opener heard in the first trial as a leap up a sixth and back is the odd detail by itself: half the odds.
pub(crate) const OPENER_WEIGHTS: [f64; 7] = [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.5];
/// Middles go on: back and forth, short notes; the departure line states one twice.
pub(crate) const MIDDLES: [MelodicFigure; 6] = [
    figure(&[(0, 2), (2, 2), (4, 2), (6, 2)], &[3, 2, 3, 2], 3),
    figure(&[(0, 2), (2, 2), (4, 1), (5, 1), (6, 2)], &[3, 2, 4, 3, 2], 4),
    figure(&[(1, 1), (2, 1), (3, 1), (4, 4)], &[0, -1, 0, 1], 3),
    figure(&[(0, 3), (3, 3), (6, 2)], &[4, 3, 4], 0),
    figure(&[(1, 1), (2, 2), (4, 2), (6, 2)], &[4, 3, 2, 1], 3),
    figure(&[(0, 1), (1, 1), (2, 2), (4, 2), (6, 2)], &[1, 2, 3, 2, 1], 4),
];
/// Open closers end the second bar of a line that goes on: long on 2 or 5, or on 3 as a softer open.
pub(crate) const OPEN_CLOSERS: [MelodicFigure; 4] = [
    figure(&[(0, 2), (2, 2), (4, 4)], &[3, 2, 1], 2),
    figure(&[(0, 2), (2, 1), (3, 5)], &[4, 4, 3], 2),
    figure(&[(0, 4), (4, 4)], &[2, 1], 1),
    figure(&[(0, 4), (4, 4)], &[3, 2], 1),
];
