// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Chooses chord inversions that move the notes as little as possible from one chord to the next.
//! For example, from C major to F major, C stays, E moves to F and G moves to A.

use llamatron_core::data::Data;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_model::file::constants::file_format;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::schema::tables::pattern_rows::{INVERSIONS, MIN_DEGREE};
use llamatron_model::values::note::{MAX_OCTAVE, MIN_OCTAVE};
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;

use crate::music::chord_text::ChordScale;
use crate::music::chord_tones::{chord_tones, SpelledDegreeTuple};
use crate::music::patterns::value;

/// Zero is first, so that the written octave wins when two choices move the notes equally.
const OCTAVE_SHIFTS: [i64; 3] = [0, -1, 1];

fn movement(pitches: &[i64], before: &[i64]) -> i64 {
    let mut now = pitches.to_vec();
    now.sort_unstable();
    if now.len() == before.len() {
        return now.iter().zip(before).map(|(pitch, other)| (pitch - other).abs()).sum();
    }
    now.iter()
        .map(|pitch| before.iter().map(|other| (pitch - other).abs()).min().unwrap_or(0))
        .sum()
}

/// Expects the lowest pitch first. An inversion never raises every note.
fn invert(pitches: &[i64], inversion: usize) -> Vec<i64> {
    let moved = inversion.min(pitches.len().saturating_sub(1));
    pitches
        .iter()
        .enumerate()
        .map(
            |(position, pitch)| {
                if position < moved {
                    pitch + HALF_STEPS_PER_OCTAVE
                } else {
                    *pitch
                }
            },
        )
        .collect()
}

fn voice_chord(pitches: &[i64], inversion: usize, shift: i64) -> Vec<i64> {
    invert(pitches, inversion)
        .into_iter()
        .map(|pitch| pitch + shift * HALF_STEPS_PER_OCTAVE)
        .collect()
}

fn tone_half_steps(tone: &SpelledDegreeTuple, scale: &ChordScale) -> i64 {
    let (degree, octave, accidental) = tone;
    let length = scale.shape.len() as i64;
    let (octaves_above, position) =
        ((degree - MIN_DEGREE).div_euclid(length), (degree - MIN_DEGREE).rem_euclid(length));
    let shift = match accidental.as_deref() {
        Some("#") => 1,
        Some(file_format::Accidental::FLAT) => -1,
        _ => 0,
    };
    (octave + octaves_above) * HALF_STEPS_PER_OCTAVE + scale.shape[position as usize] + shift
}

fn octave_at(pattern: &Pattern, step: usize, default_octave: i64) -> i64 {
    value(pattern, PatternRowWords::OCTAVE, step).and_then(Data::as_i64).unwrap_or(default_octave)
}

fn chord_pitches(
    pattern: &Pattern,
    step: usize,
    scale: &ChordScale,
    default_octave: i64,
) -> Result<Vec<i64>, NearestValueError> {
    let octave = octave_at(pattern, step, default_octave);
    let degree =
        value(pattern, PatternRowWords::DEGREE, step).and_then(Data::as_whole).unwrap_or(1) as i64;
    let accidental = value(pattern, PatternRowWords::ACCIDENTAL, step)
        .and_then(Data::as_str)
        .map(str::to_string);
    let mut rooted = pattern.clone();
    rooted.set_value(PatternRowWords::INVERSION, step, None)?;
    let tones = chord_tones(&rooted, step, octave, Some(scale));
    if tones.is_empty() {
        return Ok(Vec::new());
    }
    let root: SpelledDegreeTuple = (degree, octave, accidental);
    Ok(std::iter::once(&root).chain(&tones).map(|tone| tone_half_steps(tone, scale)).collect())
}

fn nearest_voicing(
    pitches: &[i64],
    octave: i64,
    can_move_octaves: bool,
    before: &[i64],
) -> (usize, i64) {
    let shifts: &[i64] = if can_move_octaves { &OCTAVE_SHIFTS } else { &OCTAVE_SHIFTS[..1] };
    let inversions: Vec<usize> =
        std::iter::once(0).chain(INVERSIONS.iter().map(|inversion| *inversion as usize)).collect();
    let mut best: Option<(i64, usize, usize, i64)> = None;
    let mut position = 0;
    for shift in shifts {
        for inversion in &inversions {
            let order = position;
            position += 1;
            let in_range = (MIN_OCTAVE..=MAX_OCTAVE).contains(&(octave + shift));
            if *inversion >= pitches.len() || !in_range {
                continue;
            }
            let moved = movement(&voice_chord(pitches, *inversion, *shift), before);
            let choice = (moved, order, *inversion, *shift);
            if best.is_none_or(|held| (choice.0, choice.1) < (held.0, held.1)) {
                best = Some(choice);
            }
        }
    }
    best.map_or((0, 0), |(_, _, inversion, shift)| (inversion, shift))
}

pub fn apply_voice_leading(
    pattern: &mut Pattern,
    scale: &ChordScale,
    default_octave: i64,
    can_move_octaves: bool,
) -> Result<(), NearestValueError> {
    let mut before: Option<Vec<i64>> = None;
    let steps: Vec<usize> = (0..pattern.step_count().max(0) as usize)
        .filter(|step| value(pattern, PatternRowWords::DEGREE, *step).is_some())
        .collect();
    for step in steps {
        let pitches = chord_pitches(pattern, step, scale, default_octave)?;
        if pitches.is_empty() {
            continue;
        }
        let Some(previous) = &before else {
            let inversion = value(pattern, PatternRowWords::INVERSION, step)
                .and_then(Data::as_whole)
                .unwrap_or(0) as usize;
            let mut first = invert(&pitches, inversion);
            first.sort_unstable();
            before = Some(first);
            continue;
        };
        let octave = octave_at(pattern, step, default_octave);
        let (inversion, shift) = nearest_voicing(&pitches, octave, can_move_octaves, previous);
        pattern.set_value(
            PatternRowWords::INVERSION,
            step,
            (inversion != 0).then_some(Data::Whole(inversion as i128)),
        )?;
        if shift != 0 {
            pattern.set_value(PatternRowWords::OCTAVE, step, Some(Data::whole(octave + shift)))?;
        }
        let mut next = voice_chord(&pitches, inversion, shift);
        next.sort_unstable();
        before = Some(next);
    }
    Ok(())
}
