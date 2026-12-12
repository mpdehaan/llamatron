// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Works out the notes that a step's chord adds to its root. The piano roll draws them, and voice
//! leading compares them.

use llamatron_core::data::Data;
use llamatron_engine::tables::fixed_chord;
use llamatron_model::file::constants::file_format;
use llamatron_model::file::constants::file_format::{
    Accidental, PatternRowWords, BASS_NOTES, OMITTED_ROLES, SCALE_CHORDS,
};
use llamatron_model::fundamentals::role_of;
use llamatron_model::fundamentals::tables::chord_shapes;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::schema::tables::pattern_rows::MIN_DEGREE;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::utils::pairs::lookup;

use crate::music::chord_text::{borrowed, own_half_steps, with_tensions, ChordScale};
use crate::music::patterns::value;
use crate::tables::choices::doubled_notes::{doubled_notes, DoubleChoice};

/// Degree, octave and accidental.
pub(crate) type SpelledDegreeTuple = (i64, i64, Option<String>);

const SCALE_CHORD_ROLES: [(i64, &str); 2] = [(2, chord_shapes::THIRD), (4, chord_shapes::FIFTH)];
const HALF_STEP_DOWN: i64 = -1;
const HALF_STEP_UP: i64 = 1;
const DIATONIC_NOTES: i64 = 7;
const SHARP: &str = "#";

fn accidental_steps(accidental: Option<&str>) -> i64 {
    match accidental {
        Some(SHARP) => 1,
        Some(Accidental::FLAT) => -1,
        _ => 0,
    }
}

#[derive(Clone, Copy)]
pub(crate) struct SpelledDegree<'a> {
    pub(crate) degree: i64,
    pub(crate) octave: i64,
    pub(crate) accidental: Option<&'a str>,
}

pub(crate) fn degree_above(
    scale: &ChordScale,
    from: &SpelledDegree<'_>,
    half_steps: i64,
) -> Option<SpelledDegreeTuple> {
    let SpelledDegree { degree, octave, accidental } = *from;
    let steps = &scale.shape;
    let length = steps.len() as i64;
    let (octaves_up, place) =
        ((degree - MIN_DEGREE).div_euclid(length), (degree - MIN_DEGREE).rem_euclid(length));
    let total = (octave + octaves_up) * HALF_STEPS_PER_OCTAVE
        + steps[place as usize]
        + accidental_steps(accidental)
        + half_steps;
    let (tone_octave, within) =
        (total.div_euclid(HALF_STEPS_PER_OCTAVE), total.rem_euclid(HALF_STEPS_PER_OCTAVE));
    let below = steps.iter().rposition(|step| *step <= within).unwrap_or(0);
    if steps[below] == within {
        return Some((below as i64 + MIN_DEGREE, tone_octave, None));
    }
    if within - steps[below] == 1 {
        return Some((below as i64 + MIN_DEGREE, tone_octave, Some(SHARP.to_string())));
    }
    let above = steps.get(below + 1).copied().unwrap_or(HALF_STEPS_PER_OCTAVE);
    if above - within == 1 {
        let (octaves_more, place_above) =
            ((below as i64 + 1).div_euclid(length), (below as i64 + 1).rem_euclid(length));
        return Some((
            place_above + MIN_DEGREE,
            tone_octave + octaves_more,
            Some(Accidental::FLAT.to_string()),
        ));
    }
    None
}

fn value_text(pattern: &Pattern, row: &str, step: usize) -> Option<String> {
    match value(pattern, row, step)? {
        Data::Text(text) => Some(text.clone()),
        Data::Whole(whole) => Some(whole.to_string()),
        _ => None,
    }
}

pub fn chord_tones(
    pattern: &Pattern,
    step: usize,
    octave: i64,
    scale: Option<&ChordScale>,
) -> Vec<SpelledDegreeTuple> {
    let Some(degree) = value(pattern, PatternRowWords::DEGREE, step).and_then(Data::as_whole)
    else {
        return Vec::new();
    };
    if pattern.is_drum() {
        return Vec::new();
    }
    let degree = degree as i64;
    let accidental = value_text(pattern, PatternRowWords::ACCIDENTAL, step);
    let root: SpelledDegreeTuple = (degree, octave, accidental);
    let omit = value_text(pattern, PatternRowWords::OMIT, step);
    let omitted: &[&str] = omit
        .as_deref()
        .and_then(|omit| OMITTED_ROLES.iter().find(|(name, _)| *name == omit))
        .map_or(&[], |(_, roles)| roles);
    let inversion = value(pattern, PatternRowWords::INVERSION, step)
        .and_then(Data::as_whole)
        .map_or(0, |inversion| inversion as usize);
    let (tones, inverted) = match value_text(pattern, PatternRowWords::CHORD, step) {
        None => (Vec::new(), false),
        Some(symbol) => {
            let chord = StepChord { root: &root, symbol: &symbol, omitted };
            let Some(tones) = tones_above(pattern, step, &chord, scale) else {
                return Vec::new();
            };
            if omitted.contains(&file_format::ScaleWords::ROOT) {
                // A rootless chord sounds as its tones alone, and they are what gets inverted and
                // doubled.
                (inverted_rootless(&tones, inversion), true)
            } else {
                // An inversion never moves all the notes, so any chord of two or more notes can be
                // inverted.
                let inverted = inversion > 0 && !tones.is_empty();
                (inverted_tones(&root, &tones, inversion), inverted)
            }
        }
    };
    let tones = doubled_tones(
        &root,
        tones,
        inverted,
        value_text(pattern, PatternRowWords::DOUBLE, step).as_deref(),
    );
    let bass = bass_tones(pattern, step, &root, scale);
    add_bass_tones(&root, tones, inverted, &bass)
}

#[derive(Clone, Copy)]
struct StepChord<'c> {
    root: &'c SpelledDegreeTuple,
    symbol: &'c str,
    omitted: &'c [&'c str],
}

#[derive(Clone, Copy)]
struct BorrowedParts<'b> {
    tensions: &'b [String],
    kind: Option<&'b str>,
}

fn tones_above(
    pattern: &Pattern,
    step: usize,
    chord: &StepChord<'_>,
    scale: Option<&ChordScale>,
) -> Option<Vec<SpelledDegreeTuple>> {
    let StepChord { root, symbol, omitted } = *chord;
    let (degree, octave, accidental) = root.clone();
    let tensions: Vec<String> = value(pattern, PatternRowWords::TENSION, step)
        .and_then(Data::as_list)
        .map_or(Vec::new(), |tensions| {
            tensions.iter().filter_map(|tension| tension.as_str().map(str::to_string)).collect()
        });
    let kind = value_text(pattern, PatternRowWords::CHORD_SCALE, step);
    let leaves_scale = !tensions.is_empty() || kind.is_some();
    if let Some(scale) = scale.filter(|_| leaves_scale) {
        let borrowed_parts = BorrowedParts { tensions: &tensions, kind: kind.as_deref() };
        return Some(tones_outside_scale(scale, chord, &borrowed_parts));
    }
    if let Some((_, scale_steps)) = SCALE_CHORDS.iter().find(|(name, _)| *name == symbol) {
        let role = |above: i64| lookup(&SCALE_CHORD_ROLES, &above).copied();
        return Some(
            scale_steps
                .iter()
                .filter(|above| {
                    **above != 0 && role(**above).is_none_or(|role| !omitted.contains(&role))
                })
                .map(|above| (degree + above, octave, accidental.clone()))
                .collect(),
        );
    }
    let scale = scale?;
    let half_steps = fixed_chord(symbol)?;
    let root = SpelledDegree { degree, octave, accidental: accidental.as_deref() };
    Some(
        half_steps
            .iter()
            .filter(|steps| role_of(**steps).is_none_or(|role| !omitted.contains(&role)))
            .filter_map(|steps| degree_above(scale, &root, *steps))
            .collect(),
    )
}

fn tones_outside_scale(
    scale: &ChordScale,
    chord: &StepChord<'_>,
    borrowed_parts: &BorrowedParts<'_>,
) -> Vec<SpelledDegreeTuple> {
    let StepChord { root, symbol, omitted } = *chord;
    let BorrowedParts { tensions, kind } = *borrowed_parts;
    let (degree, octave, accidental) = root.clone();
    let source = borrowed(Some(scale), kind).unwrap_or_else(|| scale.clone());
    let at = |shape: &[i64]| {
        let length = shape.len() as i64;
        (degree - MIN_DEGREE).div_euclid(length) * HALF_STEPS_PER_OCTAVE
            + shape[(degree - MIN_DEGREE).rem_euclid(length) as usize]
            + accidental_steps(accidental.as_deref())
    };
    let root_steps = at(&source.shape);
    let own_steps = own_half_steps(Some(&source), degree, Some(symbol), None);
    let own = own_steps.len();
    let mut above: Vec<i64> = with_tensions(own_steps, tensions)
        .into_iter()
        .enumerate()
        .filter(|(place, steps)| {
            *place >= own || role_of(*steps).is_none_or(|role| !omitted.contains(&role))
        })
        .map(|(_, steps)| steps)
        .collect();
    if root_steps != at(&scale.shape) {
        above.insert(0, 0);
    }
    let first = SpelledDegree { degree: MIN_DEGREE, octave, accidental: None };
    above.iter().filter_map(|steps| degree_above(scale, &first, root_steps + steps)).collect()
}

fn inverted_rootless(tones: &[SpelledDegreeTuple], inversion: usize) -> Vec<SpelledDegreeTuple> {
    let moved = inversion.min(tones.len().saturating_sub(1));
    if moved == 0 {
        return tones.to_vec();
    }
    let lifted = tones[..moved]
        .iter()
        .map(|(degree, octave, accidental)| (*degree, octave + 1, accidental.clone()));
    tones[moved..].iter().cloned().chain(lifted).collect()
}

fn inverted_tones(
    root: &SpelledDegreeTuple,
    tones: &[SpelledDegreeTuple],
    inversion: usize,
) -> Vec<SpelledDegreeTuple> {
    if inversion == 0 {
        return tones.to_vec();
    }
    let notes: Vec<SpelledDegreeTuple> =
        std::iter::once(root.clone()).chain(tones.iter().cloned()).collect();
    let moved = inversion.min(notes.len() - 1);
    if moved == 0 {
        return tones.to_vec();
    }
    let lifted = notes[..moved]
        .iter()
        .map(|(degree, octave, accidental)| (*degree, octave + 1, accidental.clone()));
    notes[moved..].iter().cloned().chain(lifted).collect()
}

fn doubled_tones(
    root: &SpelledDegreeTuple,
    tones: Vec<SpelledDegreeTuple>,
    inverted: bool,
    doubling: Option<&str>,
) -> Vec<SpelledDegreeTuple> {
    let Some(&DoubleChoice { first, last, octaves, .. }) = doubling.and_then(doubled_notes) else {
        return tones;
    };
    let sounding: Vec<SpelledDegreeTuple> = if inverted {
        tones.clone()
    } else {
        std::iter::once(root.clone()).chain(tones.iter().cloned()).collect()
    };
    let count = sounding.len() as i64;
    let at =
        |place: i64| if place < 0 { (count + place).max(0) } else { place.min(count) } as usize;
    let (from, to) = (at(first), last.map_or(sounding.len(), at));
    let mut added: Vec<SpelledDegreeTuple> = Vec::new();
    for (degree, octave, accidental) in &sounding[from..to.max(from)] {
        let tone = (*degree, octave + octaves, accidental.clone());
        if !sounding.contains(&tone) && !added.contains(&tone) {
            added.push(tone);
        }
    }
    tones.into_iter().chain(added).collect()
}

fn bass_tones(
    pattern: &Pattern,
    step: usize,
    root: &SpelledDegreeTuple,
    scale: Option<&ChordScale>,
) -> Vec<SpelledDegreeTuple> {
    let Some(bass) = value_text(pattern, PatternRowWords::BASS, step) else {
        return Vec::new();
    };
    let Some((_, note)) = BASS_NOTES.iter().find(|(name, _)| *name == bass) else {
        return Vec::new();
    };
    let (steps, half_steps) = (note[0], note[1]);
    let size = scale.map_or(DIATONIC_NOTES, |scale| scale.shape.len() as i64);
    let (degree, octave, _) = root;
    let total = degree - MIN_DEGREE + steps;
    let accidental = match half_steps {
        HALF_STEP_DOWN => Some(Accidental::FLAT.to_string()),
        HALF_STEP_UP => Some(SHARP.to_string()),
        _ => None,
    };
    let tone = (total.rem_euclid(size) + MIN_DEGREE, octave + total.div_euclid(size), accidental);
    if matches!(value(pattern, PatternRowWords::BASS_OCTAVE, step), Some(Data::Bool(true))) {
        let lower = (tone.0, tone.1 - 1, tone.2.clone());
        return vec![tone, lower];
    }
    vec![tone]
}

fn add_bass_tones(
    root: &SpelledDegreeTuple,
    tones: Vec<SpelledDegreeTuple>,
    inverted: bool,
    bass: &[SpelledDegreeTuple],
) -> Vec<SpelledDegreeTuple> {
    let Some((degree, octave, accidental)) = bass.first().cloned() else {
        return tones;
    };
    let sounding: Vec<SpelledDegreeTuple> = if inverted {
        tones.clone()
    } else {
        std::iter::once(root.clone()).chain(tones.iter().cloned()).collect()
    };
    let lowest = sounding
        .iter()
        .map(|(degree, octave, _)| (*octave, *degree))
        .min()
        .unwrap_or((octave, degree));
    let mut octave = octave;
    while (octave, degree) >= lowest {
        octave -= 1;
    }
    while (octave + 1, degree) < lowest {
        octave += 1;
    }
    let mut placed = vec![(degree, octave, accidental.clone())];
    if bass.len() > 1 {
        placed.push((degree, octave - 1, accidental));
    }
    tones.into_iter().chain(placed).collect()
}
