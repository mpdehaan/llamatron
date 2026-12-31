// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Finds the notes of a chord that a figure plays: its third, fifth, sixth, seventh and so on above its root.

use llamatron_model::objects::generators::figures::voices::{ChordTone, FigureTone};
use llamatron_model::objects::generators::figures::ToneSource;
use llamatron_model::values::scale::Scale;
use llamatron_music_theory::constants::units::{
    HALF_STEPS_PER_OCTAVE, MAJOR_SECOND, MAJOR_SEVENTH, MAJOR_SIXTH, MAJOR_THIRD, MINOR_SEVENTH,
    MINOR_SIXTH, MINOR_THIRD, PERFECT_FIFTH, PERFECT_FOURTH, TRITONE,
};

/// Thirds, fifths, sixths and sevenths are counted in steps along a scale of seven notes.
const SEVEN_NOTE_SCALE: usize = 7;
const THIRD_STEPS: usize = 2;
const FIFTH_STEPS: usize = 4;
const SIXTH_STEPS: usize = 5;
const SEVENTH_STEPS: usize = 6;

pub(super) const TRIAD_NOTES: usize = 3;
const THIRDS: [i64; 2] = [MINOR_THIRD, MAJOR_THIRD];
const SUSPENSIONS: [i64; 2] = [PERFECT_FOURTH, MAJOR_SECOND];
const FIFTHS: [i64; 3] = [TRITONE, PERFECT_FIFTH, MINOR_SIXTH];
const SEVENTHS: [i64; 2] = [MINOR_SEVENTH, MAJOR_SEVENTH];
const MAJOR_NINTH: i64 = HALF_STEPS_PER_OCTAVE + MAJOR_SECOND;

/// The root is a MIDI number, and the others are in half steps above it. `sixth` and `seventh` are what a figure plays
/// even over a plain triad, and `own_seventh` is the seventh that the chord itself has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ChordTones {
    pub(super) root: i64,
    third: i64,
    fifth: i64,
    sixth: i64,
    seventh: i64,
    own_seventh: Option<i64>,
    has_ninth: bool,
}

impl ChordTones {
    /// `classes` are the pitch classes of the chord's notes.
    pub(super) fn new(
        root: i64,
        classes: &[i64],
        scale: Option<&Scale>,
        source: ToneSource,
    ) -> ChordTones {
        match source {
            ToneSource::Key => ChordTones::from_key(root, classes, scale),
            ToneSource::Chord => ChordTones::from_chord(root, classes, scale),
        }
    }

    fn from_key(root: i64, classes: &[i64], scale: Option<&Scale>) -> ChordTones {
        let third = only_interval(root, classes, &THIRDS)
            .or(scale_interval(root, scale, THIRD_STEPS))
            .unwrap_or(MAJOR_THIRD);
        let fifth = only_interval(root, classes, &FIFTHS)
            .or(scale_interval(root, scale, FIFTH_STEPS))
            .unwrap_or(PERFECT_FIFTH);
        ChordTones {
            root,
            third,
            fifth,
            sixth: scale_interval(root, scale, SIXTH_STEPS).unwrap_or(MAJOR_SIXTH),
            seventh: scale_interval(root, scale, SEVENTH_STEPS)
                .or(only_interval(root, classes, &SEVENTHS))
                .unwrap_or(MINOR_SEVENTH),
            own_seventh: own_seventh(root, classes),
            has_ninth: has_ninth(root, classes),
        }
    }

    /// The sixth and seventh are the first of their kind that is not a half step from a note of the chord, or else the
    /// fifth. A sixth may be next to a minor seventh, since a line through a seventh chord plays both.
    fn from_chord(root: i64, classes: &[i64], scale: Option<&Scale>) -> ChordTones {
        let intervals: Vec<i64> =
            classes.iter().map(|class| (class - root).rem_euclid(HALF_STEPS_PER_OCTAVE)).collect();
        let third = first_in(&intervals, &[MAJOR_THIRD, MINOR_THIRD])
            .or(first_in(&intervals, &SUSPENSIONS))
            .or(scale_interval(root, scale, THIRD_STEPS))
            .unwrap_or(MAJOR_THIRD);
        let fifth = first_in(&intervals, &[PERFECT_FIFTH, TRITONE, MINOR_SIXTH])
            .or(scale_interval(root, scale, FIFTH_STEPS))
            .unwrap_or(PERFECT_FIFTH);
        let chord: Vec<i64> = intervals.iter().copied().chain([0, third, fifth]).collect();
        let without_seventh: Vec<i64> =
            chord.iter().copied().filter(|interval| *interval != MINOR_SEVENTH).collect();
        ChordTones {
            root,
            third,
            fifth,
            sixth: first_consonant(&without_seventh, &[MAJOR_SIXTH, MINOR_SIXTH]).unwrap_or(fifth),
            seventh: only_interval(root, classes, &SEVENTHS)
                .or(first_consonant(&chord, &[MINOR_SEVENTH, MAJOR_SIXTH]))
                .unwrap_or(fifth),
            own_seventh: own_seventh(root, classes),
            has_ninth: has_ninth(root, classes),
        }
    }

    fn above_root(&self, tone: ChordTone) -> i64 {
        match tone {
            ChordTone::Root => 0,
            ChordTone::Third => self.third,
            ChordTone::Fourth => PERFECT_FOURTH,
            ChordTone::Fifth => self.fifth,
            ChordTone::Sixth => self.sixth,
            ChordTone::Seventh => self.seventh,
            ChordTone::Ninth => MAJOR_NINTH,
        }
    }

    pub(super) fn pitch(&self, voice: FigureTone) -> i64 {
        self.root + voice.octaves * HALF_STEPS_PER_OCTAVE + self.above_root(voice.tone)
    }

    /// The pitch of a seventh or a ninth that the chord itself has.
    pub(super) fn own_pitch(&self, voice: FigureTone) -> Option<i64> {
        match voice.tone {
            ChordTone::Seventh => Some(self.pitch(voice) - self.seventh + self.own_seventh?),
            ChordTone::Ninth if self.has_ninth => Some(self.pitch(voice)),
            _ => None,
        }
    }

    pub(super) fn triad(&self) -> [i64; TRIAD_NOTES] {
        [self.root, self.root + self.third, self.root + self.fifth]
    }
}

fn has_interval(root: i64, classes: &[i64], interval: i64) -> bool {
    classes.contains(&(root + interval).rem_euclid(HALF_STEPS_PER_OCTAVE))
}

/// Nine half steps above the root are a seventh only in a diminished chord.
fn own_seventh(root: i64, classes: &[i64]) -> Option<i64> {
    let is_diminished = [MINOR_THIRD, TRITONE, MAJOR_SIXTH]
        .into_iter()
        .all(|interval| has_interval(root, classes, interval));
    only_interval(root, classes, &SEVENTHS).or(is_diminished.then_some(MAJOR_SIXTH))
}

/// Without a third, a second is a suspension and not a ninth.
fn has_ninth(root: i64, classes: &[i64]) -> bool {
    has_interval(root, classes, MAJOR_SECOND)
        && THIRDS.into_iter().any(|third| has_interval(root, classes, third))
}

fn first_in(chord: &[i64], intervals: &[i64]) -> Option<i64> {
    intervals.iter().copied().find(|interval| chord.contains(interval))
}

/// The first of some intervals that is in the chord, or else the first that is not a half step from one of its notes.
fn first_consonant(chord: &[i64], intervals: &[i64]) -> Option<i64> {
    let is_consonant = |interval: &i64| {
        chord.iter().all(|note| {
            let apart = (interval - note).rem_euclid(HALF_STEPS_PER_OCTAVE);
            apart != 1 && apart != HALF_STEPS_PER_OCTAVE - 1
        })
    };
    first_in(chord, intervals).or(intervals.iter().copied().find(is_consonant))
}

/// None where the chord has none of the intervals, or more than one.
fn only_interval(root: i64, classes: &[i64], kind: &[i64]) -> Option<i64> {
    let found: Vec<i64> =
        kind.iter().copied().filter(|interval| has_interval(root, classes, *interval)).collect();
    match found.as_slice() {
        [interval] => Some(*interval),
        _ => None,
    }
}

/// The half steps from a root up to the note some steps along the scale. None for a root that is not in the scale, and
/// for a scale without seven notes.
fn scale_interval(root: i64, scale: Option<&Scale>, steps: usize) -> Option<i64> {
    let scale = scale?;
    let shape = scale.scale_type().shape();
    if shape.len() != SEVEN_NOTE_SCALE {
        return None;
    }
    let above_key = scale.half_steps_above_root(root);
    let place = shape.iter().position(|offset| *offset == above_key)?;
    let other = shape[(place + steps) % SEVEN_NOTE_SCALE];
    Some((other - shape[place]).rem_euclid(HALF_STEPS_PER_OCTAVE))
}

/// The pitch classes of the triad on the root of the key.
pub(super) fn key_triad(root: i64, scale: &Scale) -> Vec<i64> {
    [0, THIRD_STEPS, FIFTH_STEPS]
        .into_iter()
        .filter_map(|steps| scale_interval(root, Some(scale), steps))
        .map(|interval| (root + interval).rem_euclid(HALF_STEPS_PER_OCTAVE))
        .collect()
}
