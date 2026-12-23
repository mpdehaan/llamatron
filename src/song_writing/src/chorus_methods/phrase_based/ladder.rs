// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pentatonic ladder of the song's scale: in major `... 5 6 1 2 3 5 6 1 2 3 ...`, in minor the minor pentatonic
//! `... 5 7 1 3 4 5 7 1 ...` (the blues singer's scale); and a figure fitted to its chord whole: moved by 0, then one
//! rung down, one up, two down or two up, never note by note, to a placement whose long note is not a note to avoid
//! over the chord (a note a half step above one of the chord's tones). Among the placements that pass, one whose long
//! note is a tone of the chord weighs three times one whose long note is a color.

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::{KeyScale, Numeral, DEGREES_IN_A_SCALE};
use llamatron_music_theory::tune::{degree_of, eighths, step_of, TuneNote};

use crate::chorus_methods::lines::TUNE_OCTAVE;
use crate::chorus_methods::phrase_based::figures::MelodicFigure;

/// A scale's pentatonic: its degrees, a rung each from the home note, and each degree a long note avoids over a
/// chord holding the tone a half step under it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PentatonicRungs {
    degrees: [i64; PENTATONIC_NOTES],
    avoided: [(i64, i64); 1],
}

/// The notes of a pentatonic scale.
const PENTATONIC_NOTES: usize = 5;
/// The major pentatonic, and the minor pentatonic in the natural minor's degrees.
const MAJOR_LADDER: PentatonicRungs =
    PentatonicRungs { degrees: [1, 2, 3, 5, 6], avoided: [(1, 7)] };
const MINOR_LADDER: PentatonicRungs =
    PentatonicRungs { degrees: [1, 3, 4, 5, 7], avoided: [(3, 2)] };
/// How a figure may be moved to fit its chord, in rungs, the plainest first.
const FIT_MOVES: [i64; 5] = [0, -1, 1, -2, 2];
/// How much a placement weighs whose long note is a tone of its chord, and one whose long note is a color.
const CHORD_TONE_WEIGHT: f64 = 3.0;
const COLOR_WEIGHT: f64 = 1.0;

impl PentatonicRungs {
    /// The ladder of a scale.
    pub(crate) fn of(scale: KeyScale) -> PentatonicRungs {
        match scale {
            KeyScale::Major => MAJOR_LADDER,
            KeyScale::Minor => MINOR_LADDER,
        }
    }

    /// The step of a rung of the ladder, rung 0 the home note in the tune's octave.
    pub(crate) fn step_of_rung(&self, rung: i64) -> i64 {
        let rungs = self.degrees.len() as i64;
        let degree = self.degrees[rung.rem_euclid(rungs) as usize];
        step_of(degree, TUNE_OCTAVE + rung.div_euclid(rungs))
    }

    /// The rung whose step lies nearest a step, the lower where two are as near.
    pub(crate) fn rung_near(&self, step: i64) -> i64 {
        let rungs = self.degrees.len() as i64;
        let around = (step - step_of(1, TUNE_OCTAVE)) * rungs / DEGREES_IN_A_SCALE;
        (around - rungs..=around + rungs)
            .min_by_key(|rung| ((self.step_of_rung(*rung) - step).abs(), *rung))
            .unwrap_or(0)
    }

    /// A figure placed in a bar starting at a tick, moved whole to fit the chord's tones; None where no placement
    /// passes.
    pub(crate) fn fitted(
        &self,
        figure: &MelodicFigure,
        placing: &FigurePlacement<'_>,
        generator: &mut MersenneTwister,
    ) -> Option<Vec<TuneNote>> {
        let long_rung = *figure.rungs.get(figure.long)?;
        let passing: Vec<(i64, f64)> = FIT_MOVES
            .iter()
            .filter_map(|moved| {
                self.placement_weight(long_rung + moved, placing.tones)
                    .map(|weight| (*moved, weight))
            })
            .collect();
        let weights: Vec<f64> = passing.iter().map(|(_, weight)| *weight).collect();
        if weights.is_empty() {
            return None;
        }
        let place = generator.choices_places(weights.len(), Some(&weights), 1)[0];
        let moved = passing.get(place).map_or(0, |(moved, _)| *moved);
        Some(self.placed(figure, placing.bar_start, moved))
    }

    /// A placement's weight by its long note's rung: None where the long note is avoided over the chord.
    fn placement_weight(&self, long_rung: i64, tones: &[i64]) -> Option<f64> {
        let degree = degree_of(self.step_of_rung(long_rung));
        let avoided =
            self.avoided.iter().any(|(note, under)| degree == *note && tones.contains(under));
        if avoided {
            return None;
        }
        Some(if tones.contains(&degree) { CHORD_TONE_WEIGHT } else { COLOR_WEIGHT })
    }

    /// A figure's notes in a bar starting at a tick, moved by some rungs.
    fn placed(&self, figure: &MelodicFigure, bar_start: usize, moved: i64) -> Vec<TuneNote> {
        figure
            .rhythm
            .iter()
            .zip(figure.rungs)
            .map(|((start, length), rung)| TuneNote {
                start: bar_start + eighths(*start),
                length: eighths(*length),
                step: self.step_of_rung(rung + moved),
            })
            .collect()
    }
}

/// Where a figure is placed: the tick its bar starts on, and the tones of the chord over the bar.
pub(crate) struct FigurePlacement<'a> {
    pub(crate) bar_start: usize,
    pub(crate) tones: &'a [i64],
}

/// The tones of a chord, or none where there is no chord.
pub(crate) fn tones_of(chord: Option<&Numeral>) -> Vec<i64> {
    chord.map(|chord| chord.tones_in_key()).unwrap_or_default()
}
