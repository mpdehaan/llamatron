// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Finds the inversion and octave of a chord that is nearest to the chord before it.

use llamatron_model::fundamentals::voice_leading;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;

const OCTAVES_TRIED: i64 = 4;

/// The pitches must be given lowest first. None where no voicing fits.
pub(crate) fn nearest_voicing(
    pitches: &[i64],
    before: &[i64],
    fits: impl Fn(&[i64]) -> bool,
) -> Option<Vec<i64>> {
    let mut best: Option<((i64, i64), Vec<i64>)> = None;
    for shape in voice_leading::inversions(pitches) {
        for octaves in -OCTAVES_TRIED..=OCTAVES_TRIED {
            let tried: Vec<i64> =
                shape.iter().map(|pitch| pitch + octaves * HALF_STEPS_PER_OCTAVE).collect();
            if !fits(&tried) {
                continue;
            }
            let score = (voice_leading::movement(&tried, before), octaves.abs());
            if best.as_ref().is_none_or(|(found, _)| score < *found) {
                best = Some((score, tried));
            }
        }
    }
    best.map(|(_, voiced)| voiced)
}
