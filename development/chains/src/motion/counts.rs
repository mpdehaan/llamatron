// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Counts of how melodies move, added up over phrases and pieces: each move by size and direction; what follows a step
//! and a leap, a leap split by whether it lands farther from the melody's middle or nearer; how phrases end; how the
//! leaning degrees resolve; and whether leaps and steps land on strong beats. Only counts are kept, never a note.

use crate::motion::melody::MelodyNote;

/// The largest move that is a step, and that is a third, in half steps; anything larger is a leap.
const STEP_MOST: i64 = 2;
const THIRD_MOST: i64 = 4;
const OCTAVE: i64 = 12;
/// The notes of a move, and of a move and the one after it.
const MOVE_NOTES: usize = 2;
const TURN_NOTES: usize = 3;

/// A move from one note to the next, by size and direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Move {
    Repeat,
    StepDown,
    StepUp,
    ThirdDown,
    ThirdUp,
    LeapDown,
    LeapUp,
    PastOctave,
}

/// The moves in the order they are counted and shown.
pub(crate) const MOVES: [Move; 8] = [
    Move::Repeat,
    Move::StepDown,
    Move::StepUp,
    Move::ThirdDown,
    Move::ThirdUp,
    Move::LeapDown,
    Move::LeapUp,
    Move::PastOctave,
];

impl Move {
    fn of(half_steps: i64) -> Move {
        let size = half_steps.abs();
        let rises = half_steps > 0;
        match (size, rises) {
            (0, _) => Move::Repeat,
            (1..=STEP_MOST, false) => Move::StepDown,
            (1..=STEP_MOST, true) => Move::StepUp,
            (_, false) if size <= THIRD_MOST => Move::ThirdDown,
            (_, true) if size <= THIRD_MOST => Move::ThirdUp,
            (_, false) if size <= OCTAVE => Move::LeapDown,
            (_, true) if size <= OCTAVE => Move::LeapUp,
            _ => Move::PastOctave,
        }
    }

    fn place(self) -> usize {
        MOVES.iter().position(|each| *each == self).unwrap_or(0)
    }
}

/// How often something happened out of how many chances.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Share {
    pub(crate) hits: u64,
    pub(crate) chances: u64,
}

impl Share {
    fn count(&mut self, hit: bool) {
        self.chances += 1;
        self.hits += u64::from(hit);
    }

    fn add(&mut self, other: Share) {
        self.hits += other.hits;
        self.chances += other.chances;
    }

    /// The share, or None where there was no chance.
    pub(crate) fn value(self) -> Option<f64> {
        (self.chances > 0).then(|| self.hits as f64 / self.chances as f64)
    }
}

/// A leaning degree and the degree it resolves to, by step.
pub(crate) struct Resolution {
    pub(crate) from: i64,
    pub(crate) to: i64,
}

pub(crate) const RESOLUTIONS: [Resolution; 4] = [
    Resolution { from: 7, to: 1 },
    Resolution { from: 4, to: 3 },
    Resolution { from: 2, to: 1 },
    Resolution { from: 6, to: 5 },
];
/// The degrees a phrase's last note is counted on.
pub(crate) const FINAL_DEGREES: [i64; 3] = [1, 3, 5];

/// The counts of a group of phrases.
#[derive(Clone, Debug, Default)]
pub(crate) struct MotionCounts {
    pub(crate) pieces: u64,
    pub(crate) notes: u64,
    pub(crate) moves: [u64; MOVES.len()],
    /// After a step up, and after a step down: the next move a step the same way.
    pub(crate) step_goes_on_up: Share,
    pub(crate) step_goes_on_down: Share,
    /// After a leap that lands farther from the middle, and one that lands nearer: the next move turning back.
    pub(crate) leap_outward_turns: Share,
    pub(crate) leap_inward_turns: Share,
    /// A phrase's last move falling, and its last note on each of the final degrees.
    pub(crate) phrase_end_falls: Share,
    pub(crate) phrase_end_on: [Share; FINAL_DEGREES.len()],
    pub(crate) resolved: [Share; RESOLUTIONS.len()],
    pub(crate) leap_lands_strong: Share,
    pub(crate) step_lands_strong: Share,
    /// Each piece's span from its lowest note to its highest, in half steps.
    pub(crate) spans: Vec<i64>,
}

impl MotionCounts {
    /// Count a phrase of a melody whose middle pitch is given.
    pub(crate) fn add_phrase(&mut self, phrase: &[MelodyNote], middle: i64) {
        self.notes += phrase.len() as u64;
        for pair in phrase.windows(MOVE_NOTES) {
            self.count_move(&pair[0], &pair[1]);
        }
        for three in phrase.windows(TURN_NOTES) {
            self.count_turn(three, middle);
        }
        self.count_ending(phrase);
    }

    /// Count a piece and its span.
    pub(crate) fn add_piece(&mut self, span: Option<i64>) {
        self.pieces += 1;
        self.spans.extend(span);
    }

    pub(crate) fn add(&mut self, other: &MotionCounts) {
        self.pieces += other.pieces;
        self.notes += other.notes;
        for (mine, theirs) in self.moves.iter_mut().zip(other.moves) {
            *mine += theirs;
        }
        self.step_goes_on_up.add(other.step_goes_on_up);
        self.step_goes_on_down.add(other.step_goes_on_down);
        self.leap_outward_turns.add(other.leap_outward_turns);
        self.leap_inward_turns.add(other.leap_inward_turns);
        self.phrase_end_falls.add(other.phrase_end_falls);
        add_shares(&mut self.phrase_end_on, &other.phrase_end_on);
        add_shares(&mut self.resolved, &other.resolved);
        self.leap_lands_strong.add(other.leap_lands_strong);
        self.step_lands_strong.add(other.step_lands_strong);
        self.spans.extend(&other.spans);
    }

    /// The share of all moves that are of one kind.
    pub(crate) fn move_share(&self, kind: Move) -> Option<f64> {
        let all: u64 = self.moves.iter().sum();
        (all > 0).then(|| self.moves[kind.place()] as f64 / all as f64)
    }

    /// The share of steps that fall.
    pub(crate) fn steps_falling(&self) -> Share {
        let down = self.moves[Move::StepDown.place()];
        let up = self.moves[Move::StepUp.place()];
        Share {
            hits: down,
            chances: down + up,
        }
    }

    /// The median of the pieces' spans.
    pub(crate) fn middle_span(&self) -> Option<i64> {
        let mut spans = self.spans.clone();
        spans.sort_unstable();
        spans.get(spans.len() / 2).copied()
    }

    fn count_move(&mut self, from: &MelodyNote, to: &MelodyNote) {
        let half_steps = to.pitch - from.pitch;
        let kind = Move::of(half_steps);
        self.moves[kind.place()] += 1;
        if is_leap(half_steps) {
            self.leap_lands_strong.count(to.is_strong);
        }
        if is_step(half_steps) {
            self.step_lands_strong.count(to.is_strong);
        }
        for (resolution, share) in RESOLUTIONS.iter().zip(self.resolved.iter_mut()) {
            if from.degree == Some(resolution.from) {
                share.count(to.degree == Some(resolution.to) && is_step(half_steps));
            }
        }
    }

    /// Count what follows the first move of three notes: after a step, whether a step goes on the same way; after a
    /// leap, whether the next move turns back, split by where the leap landed against the middle.
    fn count_turn(&mut self, three: &[MelodyNote], middle: i64) {
        let [before, at, after] = three else {
            return;
        };
        let first = at.pitch - before.pitch;
        let second = after.pitch - at.pitch;
        let goes_on = is_step(second) && first.signum() == second.signum();
        if is_step(first) && first > 0 {
            self.step_goes_on_up.count(goes_on);
        }
        if is_step(first) && first < 0 {
            self.step_goes_on_down.count(goes_on);
        }
        if !is_leap(first) {
            return;
        }
        let turns = second != 0 && second.signum() != first.signum();
        let lands_farther = (at.pitch - middle).abs() > (before.pitch - middle).abs();
        if lands_farther {
            self.leap_outward_turns.count(turns);
        } else {
            self.leap_inward_turns.count(turns);
        }
    }

    fn count_ending(&mut self, phrase: &[MelodyNote]) {
        let [.., before, last] = phrase else {
            return;
        };
        self.phrase_end_falls.count(last.pitch < before.pitch);
        for (degree, share) in FINAL_DEGREES.iter().zip(self.phrase_end_on.iter_mut()) {
            share.count(last.degree == Some(*degree));
        }
    }
}

fn add_shares(mine: &mut [Share], theirs: &[Share]) {
    for (share, other) in mine.iter_mut().zip(theirs) {
        share.add(*other);
    }
}

fn is_step(half_steps: i64) -> bool {
    (1..=STEP_MOST).contains(&half_steps.abs())
}

fn is_leap(half_steps: i64) -> bool {
    half_steps.abs() > THIRD_MOST
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIDDLE_C: i64 = 60;
    const HALF_STEP: i64 = 1;
    const WHOLE_STEP: i64 = 2;
    const MINOR_SIXTH: i64 = 8;
    const TONIC: i64 = 1;
    const SUPERTONIC: i64 = 2;
    const MEDIANT: i64 = 3;
    const LEADING_NOTE: i64 = 7;

    fn note(pitch: i64, degree: i64) -> MelodyNote {
        MelodyNote {
            pitch,
            degree: Some(degree),
            is_strong: false,
            in_theme: true,
            moment: 0,
            is_minor: false,
        }
    }

    /// A phrase in C major: C, D, E stepping up, a leap up a sixth to C, then down a step to B and up to C again.
    fn rising_then_leaping() -> Vec<MelodyNote> {
        let d = MIDDLE_C + WHOLE_STEP;
        let e = d + WHOLE_STEP;
        let high_c = e + MINOR_SIXTH;
        let b = high_c - HALF_STEP;
        vec![
            note(MIDDLE_C, TONIC),
            note(d, SUPERTONIC),
            note(e, MEDIANT),
            note(high_c, TONIC),
            note(b, LEADING_NOTE),
            note(high_c, TONIC),
        ]
    }

    #[test]
    fn a_phrase_counts_its_moves_turns_ending_and_resolution() {
        let phrase = rising_then_leaping();
        let middle = MIDDLE_C + WHOLE_STEP;
        let mut counts = MotionCounts::default();
        counts.add_phrase(&phrase, middle);
        assert_eq!(counts.notes, phrase.len() as u64);
        let steps_up = 3;
        let once = 1;
        let never = 0;
        assert_eq!(counts.moves[Move::StepUp.place()], steps_up);
        assert_eq!(counts.moves[Move::LeapUp.place()], once);
        assert_eq!(counts.moves[Move::StepDown.place()], once);
        assert_eq!(counts.step_goes_on_up.hits, once);
        assert_eq!(counts.leap_outward_turns.hits, once);
        assert_eq!(counts.leap_inward_turns.chances, never);
        assert_eq!(counts.phrase_end_falls.hits, never);
        let on_tonic = FINAL_DEGREES
            .iter()
            .position(|degree| *degree == TONIC)
            .unwrap();
        assert_eq!(counts.phrase_end_on[on_tonic].hits, once);
        let leading = RESOLUTIONS
            .iter()
            .position(|each| each.from == LEADING_NOTE)
            .unwrap();
        assert_eq!(counts.resolved[leading].hits, once);
    }
}
