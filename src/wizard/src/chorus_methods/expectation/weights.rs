// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How strongly a listener expects each next note of a line (Huron, *Sweet Anticipation*; von Hippel 2002; Temperley
//! 2006): the move's own odds, with repeats and back-and-forth common as in chart melodies; a pull toward the tune's
//! middle note, which is what makes a leap usually turn back; the degree; the chord under a long or leading note; and
//! what came just before. The odds are judgment set from those findings; the pull matches the corpus scan, where a
//! leap landing away from the middle turns back about four times in five and one landing nearer about three in five.

use llamatron_music_theory::numeral::{Numeral, DEGREES_IN_A_SCALE};
use llamatron_music_theory::tune::{degree_of, eighths, TICKS_IN_AN_EIGHTH};

use crate::chorus_methods::lines::{tones_at, STRONG_BEAT_TICKS};
use crate::main_idea::rhythm::Row;

/// How far the tune goes either side of its middle note, in scale steps.
pub const RANGE: i64 = 4;
/// Each move in scale steps and its weight: steps 44%, falling more; repeats 22%; wider moves rising more.
const MOVE_WEIGHTS: [(i64, f64); 9] = [
    (0, 0.22),
    (-1, 0.25),
    (1, 0.19),
    (-2, 0.09),
    (2, 0.11),
    (-3, 0.04),
    (3, 0.06),
    (-4, 0.01),
    (4, 0.03),
];
/// The factor for a note's distance from the middle note, in scale steps, 0 to the range's edge.
const MIDDLE_PULL: [f64; 5] = [1.0, 0.9, 0.7, 0.5, 0.3];
/// A factor for each degree of the scale, 1 to 7.
pub type DegreeWeights = [f64; DEGREES_IN_A_SCALE as usize];

/// Each degree's factor, 1 to 7, in major: the pentatonic's degrees favored, 4 and 7 least; and in minor: the minor
/// pentatonic's (1, 3, 4, 5, 7) favored, 2 and 6 least (judgment, after Temperley's folk profiles).
pub const MAJOR_DEGREE_WEIGHTS: DegreeWeights = [0.9, 0.7, 0.9, 0.35, 1.0, 0.6, 0.2];
pub const MINOR_DEGREE_WEIGHTS: DegreeWeights = [0.9, 0.35, 0.9, 0.7, 1.0, 0.35, 0.6];
/// A long note, or a line's first note on a strong beat, leans this much toward the chord's tones.
const CHORD_TONE_WEIGHT: f64 = 3.0;
const SALIENT_TICKS: usize = eighths(3);
/// Each degree a half step above a chord tone, and that tone: a note to avoid on a long note over the chord.
const AVOIDED: [(i64, i64); 2] = [(4, 3), (1, 7)];
/// Going back to the note before last.
const BACK_AND_FORTH: f64 = 1.5;
/// After a move of this many scale steps or more, a move back the other way of up to a third: the direction is what a
/// listener expects, not one note, so the scale's leaning against degrees 4 and 7 cannot cancel it.
const LEAP_STEPS: i64 = 3;
const ANSWER_MOST_STEPS: i64 = 2;
/// Tuned by measurement: at 6, about two leaps in three turn back over 200 choruses (65%), within the corpus scan's
/// 62% to 82%; at 2 the pull to the middle and the degrees' weights kept only about a third turning.
const ANSWERED_LEAP: f64 = 6.0;
/// A leaning degree, the degree it resolves to by step, and the factor.
const RESOLUTIONS: [(i64, i64, f64); 2] = [(7, 1, 3.0), (4, 3, 2.0)];
/// In a line's last third, a falling move.
const LATE_FROM: f64 = 2.0 / 3.0;
const LATE_FALL: f64 = 1.5;

/// What a line's notes are weighed against: the chords under the line, the tune's middle step and the line's rhythm.
pub struct LineContext<'a> {
    pub chords: &'a [Numeral],
    pub middle: i64,
    pub row: &'a Row,
    pub degree_weights: &'static DegreeWeights,
}

impl LineContext<'_> {
    /// Each step within the range, and its weight as the next note after the steps drawn.
    pub fn weighted_steps(&self, drawn: &[i64]) -> Vec<(i64, f64)> {
        (self.middle - RANGE..=self.middle + RANGE)
            .map(|step| (step, self.weight(drawn, step)))
            .collect()
    }

    /// The tones of the chord under a place of the row: a note pushed an eighth ahead of a strong beat hears that
    /// beat's chord.
    pub fn tones_under(&self, place: usize) -> Vec<i64> {
        let start = self.row.get(place).map_or(0, |(start, _)| *start);
        let pushed = (start + TICKS_IN_AN_EIGHTH).is_multiple_of(STRONG_BEAT_TICKS);
        tones_at(
            self.chords,
            if pushed {
                start + TICKS_IN_AN_EIGHTH
            } else {
                start
            },
        )
    }

    fn weight(&self, drawn: &[i64], step: i64) -> f64 {
        let Some(last) = drawn.last() else {
            return middle_pull(step, self.middle) * self.degree_weight(step);
        };
        move_weight(step - last)
            * middle_pull(step, self.middle)
            * self.degree_weight(step)
            * self.chord_weight(drawn.len(), step)
            * self.history_weight(drawn, step)
    }

    fn degree_weight(&self, step: i64) -> f64 {
        let place = (degree_of(step) - 1) as usize;
        self.degree_weights.get(place).copied().unwrap_or(0.0)
    }

    /// The chord's pull on a long note, or on the line's first note on a strong beat; none on the others.
    fn chord_weight(&self, place: usize, step: i64) -> f64 {
        let Some((start, length)) = self.row.get(place) else {
            return 1.0;
        };
        let is_salient =
            *length >= SALIENT_TICKS || (place == 0 && start.is_multiple_of(STRONG_BEAT_TICKS));
        if !is_salient {
            return 1.0;
        }
        let tones = self.tones_under(place);
        let degree = degree_of(step);
        if tones.contains(&degree) {
            return CHORD_TONE_WEIGHT;
        }
        let avoided = AVOIDED
            .iter()
            .any(|(above, tone)| degree == *above && tones.contains(tone));
        if avoided {
            0.0
        } else {
            1.0
        }
    }

    /// What came before: going back to the note before last, a step back after a leap, a leaning degree resolving,
    /// and a fall late in the line.
    fn history_weight(&self, drawn: &[i64], step: i64) -> f64 {
        let [.., before, last] = drawn else {
            return self.late_fall(drawn.len(), drawn.last().copied(), step);
        };
        let last_move = last - before;
        let mut factor = self.late_fall(drawn.len(), Some(*last), step);
        if step == *before {
            factor *= BACK_AND_FORTH;
        }
        let back = (last - step) * last_move.signum();
        if last_move.abs() >= LEAP_STEPS && (1..=ANSWER_MOST_STEPS).contains(&back) {
            factor *= ANSWERED_LEAP;
        }
        factor * resolution_weight(*last, step)
    }

    fn late_fall(&self, place: usize, last: Option<i64>, step: i64) -> f64 {
        let is_late = place as f64 >= self.row.len() as f64 * LATE_FROM;
        if is_late && last.is_some_and(|last| step < last) {
            LATE_FALL
        } else {
            1.0
        }
    }
}

fn move_weight(moved: i64) -> f64 {
    MOVE_WEIGHTS
        .iter()
        .find(|(each, _)| *each == moved)
        .map_or(0.0, |(_, weight)| *weight)
}

fn middle_pull(step: i64, middle: i64) -> f64 {
    let distance = (step - middle).unsigned_abs() as usize;
    MIDDLE_PULL.get(distance).copied().unwrap_or(0.0)
}

/// A leaning degree going on by step to the degree it resolves to.
fn resolution_weight(last: i64, step: i64) -> f64 {
    let by_step = (step - last).abs() <= 1;
    RESOLUTIONS
        .iter()
        .find(|(from, to, _)| by_step && degree_of(last) == *from && degree_of(step) == *to)
        .map_or(1.0, |(_, _, factor)| *factor)
}
