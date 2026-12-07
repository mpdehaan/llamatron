// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The main idea built toward the rules of a hook, with no score (WIZ-28.41's first trial): a rhythm row of its
//! family, then the notes that matter planned first (the long note on a third or fifth of its chord, the peak placed
//! by the contour on a tone of its chord), then the notes between filled by step toward them, the other strong notes
//! settled on their chords, and one weak note moved a step aside. The family, the contour, the long note's tone and
//! the peak's height are drawn, so that songs differ.

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::Numeral;
use llamatron_music_theory::tune::{step_of, TuneNote};

use crate::main_idea::rhythm::{RhythmFamily, Row};
use crate::main_idea::shape::{move_one_aside, nearest_tone};
use crate::main_idea::MainIdea;
use crate::subgenre::EIGHTHS_IN_A_BAR;

/// The octave the main idea's long note is in: the singer's middle.
const HOOK_OCTAVE: i64 = 4;
/// The eighths of the half bar whose start is a strong beat.
const EIGHTHS_IN_A_STRONG_BEAT: usize = 4;
/// How far above the long note the peak stands, in scale steps, at the least and the most.
const PEAK_LEAST: i64 = 2;
const PEAK_MOST: i64 = 4;
/// The leap that opens a contour that jumps, in scale steps: a fifth.
const LEAP: i64 = 4;
/// The places of a chord's third and fifth among its tones, root first.
const THIRD_PLACE: usize = 1;
const FIFTH_PLACE: usize = 2;

/// The shape a built hook's notes make, from the shapes a person names (HOOKS, "What Makes a Hook Good").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Contour {
    /// Rises to the long note, which is the peak.
    RisesToTheLongNote,
    /// Rises to a peak in its middle and comes down to the long note.
    Arch,
    /// Starts on the peak and falls to the long note.
    FallsFromThePeak,
    /// Steps up from the long note's pitch and comes back to it.
    UpAndBack,
    /// Stays on one note, then moves to the long note.
    StaysPut,
    /// Jumps up a fifth to the peak, then steps down to the long note.
    JumpsThenSteps,
}

pub const CONTOURS: [Contour; 6] = [
    Contour::RisesToTheLongNote,
    Contour::Arch,
    Contour::FallsFromThePeak,
    Contour::UpAndBack,
    Contour::StaysPut,
    Contour::JumpsThenSteps,
];

/// What a built hook is built from: its rhythm family and its contour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HookPlan {
    pub family: RhythmFamily,
    pub contour: Contour,
}

/// The main idea built from a plan over its two chords, its free choices drawn from the generator.
pub fn build_hook(plan: HookPlan, chords: &[Numeral], generator: &mut MersenneTwister) -> MainIdea {
    let rows = plan.family.rows(generator);
    let row = generator.choice(&rows).clone();
    let anchors = planned_notes(plan.contour, &row, chords, generator);
    let mut notes = filled(&row, &anchors);
    settle_others(&mut notes, &anchors, chords);
    move_one_aside(&mut notes, generator);
    MainIdea { notes }
}

/// A planned note: its place in the row and its scale step.
type Anchor = (usize, i64);

/// The two notes every contour plans around: the long note, and the peak at its place in the middle.
struct Plan {
    long: Anchor,
    peak: Anchor,
}

impl Plan {
    /// The notes a contour plans, from the first to the long note.
    fn anchors(&self, contour: Contour) -> Vec<Anchor> {
        let (long, long_step) = self.long;
        let (middle, peak_step) = self.peak;
        match contour {
            Contour::RisesToTheLongNote => vec![(0, long_step - PEAK_MOST), self.long],
            Contour::Arch => vec![(0, long_step - 1), self.peak, self.long],
            Contour::FallsFromThePeak => vec![(0, peak_step), self.long],
            Contour::UpAndBack => vec![(0, long_step), (middle, long_step + PEAK_LEAST), self.long],
            Contour::StaysPut => vec![
                (0, peak_step),
                (long.saturating_sub(1), peak_step),
                self.long,
            ],
            Contour::JumpsThenSteps => {
                vec![(0, peak_step - LEAP), (1.min(long), peak_step), self.long]
            }
        }
    }
}

/// The notes planned first: the first, the peak and the long note, and the last where it follows the long one.
fn planned_notes(
    contour: Contour,
    row: &Row,
    chords: &[Numeral],
    generator: &mut MersenneTwister,
) -> Vec<Anchor> {
    let last = row.len().saturating_sub(1);
    let long = longest_place(row);
    let long_step = long_note_step(row, long, chords, generator);
    let height = generator.randint(i128::from(PEAK_LEAST), i128::from(PEAK_MOST)) as i64;
    let middle = middle_place(row, long);
    let plan = Plan {
        long: (long, long_step),
        peak: (middle, tone_near(long_step + height, row, middle, chords)),
    };
    let mut anchors = plan.anchors(contour);
    if long < last {
        anchors.push((last, tone_near(long_step - 1, row, last, chords)));
    }
    anchors.dedup_by_key(|anchor| anchor.0);
    anchors
}

/// The place of the row's longest note, the last of equals.
fn longest_place(row: &Row) -> usize {
    (0..row.len())
        .max_by_key(|place| (row[*place].1, *place))
        .unwrap_or(0)
}

/// The place of the strong note nearest the middle before the long note, or the middle note where none is strong.
fn middle_place(row: &Row, long: usize) -> usize {
    let middle = (long / 2).max(1);
    (1..long)
        .filter(|place| row[*place].0.is_multiple_of(EIGHTHS_IN_A_STRONG_BEAT))
        .min_by_key(|place| place.abs_diff(middle))
        .unwrap_or(middle)
}

/// The long note: the third or the fifth of the chord under it, drawn, in the singer's middle.
fn long_note_step(
    row: &Row,
    long: usize,
    chords: &[Numeral],
    generator: &mut MersenneTwister,
) -> i64 {
    let tones = chord_at(row, long, chords)
        .map(|chord| chord.tones_in_key())
        .unwrap_or_default();
    let place = *generator.choice(&[THIRD_PLACE, FIFTH_PLACE]);
    step_of(tones.get(place).copied().unwrap_or(1), HOOK_OCTAVE)
}

fn chord_at(row: &Row, place: usize, chords: &[Numeral]) -> Option<Numeral> {
    let start = row.get(place).map_or(0, |note| note.0);
    chords.get(start / EIGHTHS_IN_A_BAR).copied()
}

/// The tone of the chord under a note nearest a step.
fn tone_near(step: i64, row: &Row, place: usize, chords: &[Numeral]) -> i64 {
    let tones = chord_at(row, place, chords)
        .map(|chord| chord.tones_in_key())
        .unwrap_or_default();
    nearest_tone(step, &tones)
}

/// The row's notes, the planned ones at their steps and those between moving evenly from one planned note to the next.
fn filled(row: &Row, anchors: &[Anchor]) -> Vec<TuneNote> {
    (0..row.len())
        .map(|place| TuneNote {
            start: row[place].0,
            length: row[place].1,
            step: step_between(place, anchors),
        })
        .collect()
}

/// A note's step: its planned step, or the step on the way between the planned notes around it.
fn step_between(place: usize, anchors: &[Anchor]) -> i64 {
    let before = anchors.iter().rev().find(|anchor| anchor.0 <= place);
    let after = anchors.iter().find(|anchor| anchor.0 >= place);
    match (before, after) {
        (Some(&(from, from_step)), Some(&(to, to_step))) if to > from => {
            from_step + (to_step - from_step) * (place - from) as i64 / (to - from) as i64
        }
        (Some(&(_, step)), _) => step,
        (None, Some(&(_, step))) => step,
        (None, None) => step_of(1, HOOK_OCTAVE),
    }
}

/// The strong notes that were not planned moved to the nearest tone of the chord under them.
fn settle_others(notes: &mut [TuneNote], anchors: &[Anchor], chords: &[Numeral]) {
    for (place, note) in notes.iter_mut().enumerate() {
        let planned = anchors.iter().any(|anchor| anchor.0 == place);
        let strong = note.start.is_multiple_of(EIGHTHS_IN_A_STRONG_BEAT);
        let Some(chord) = chords
            .get(note.start / EIGHTHS_IN_A_BAR)
            .filter(|_| strong && !planned)
        else {
            continue;
        };
        note.step = nearest_tone(note.step, &chord.tones_in_key());
    }
}
