// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Works out the notes that a step's chord adds to its root. The piano roll draws them, and voice
//! leading compares them.

use std::borrow::Cow;

use llamatron_core::data::Data;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_math::Rational;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::utils::pairs::lookup;

use crate::file::constants::file_format;
use crate::file::constants::file_format::{
    Accidental, PatternRowWords, BASS_NOTES, OMITTED_ROLES, SCALE_CHORDS,
};
use crate::fundamentals::chord_text::{borrowed, own_half_steps, with_tensions, ChordScale};
use crate::fundamentals::role_of;
use crate::fundamentals::tables::chord_shapes;
use crate::objects::choices::note_doubling::NoteDoubling;
use crate::objects::pattern::notes::value;
use crate::objects::pattern::rows::MIN_DEGREE;
use crate::objects::pattern::Pattern;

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

fn degree_above(
    scale: &ChordScale,
    from: &SpelledDegreeTuple,
    half_steps: i64,
) -> Option<SpelledDegreeTuple> {
    let steps = &scale.shape;
    let length = steps.len() as i64;
    let total = tone_half_steps(from, scale) + half_steps;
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

/// A step's value on a row as text, whether the pattern holds it as text or as a whole number, such as a chord's 7;
/// None where the step is blank there.
pub fn value_text(pattern: &Pattern, row: &str, step: usize) -> Option<String> {
    match value(pattern, row, step)? {
        Data::Text(text) => Some(text.clone()),
        Data::Whole(whole) => Some(whole.to_string()),
        _ => None,
    }
}

/// A chord's symbol as a step stores it: a whole number where the symbol is one, such as the 7 of a scale's seventh
/// chord, else its text.
pub(crate) fn chord_symbol_data(symbol: &str) -> Data {
    Rational::parse_whole(symbol).map_or_else(|_| Data::text(symbol), Data::Whole)
}

/// The scale a step's notes are of: the scale type its Scale row borrows, on the root of the clip's scale, else the
/// clip's scale; none where the clip has none.
pub(crate) fn step_scale<'s>(
    pattern: &Pattern,
    step: usize,
    scale: Option<&'s ChordScale>,
) -> Option<Cow<'s, ChordScale>> {
    match value(pattern, PatternRowWords::CHORD_SCALE, step).and_then(Data::as_str) {
        Some(kind) => borrowed(scale, Some(kind)).map(Cow::Owned),
        None => scale.map(Cow::Borrowed),
    }
}

/// How many half steps above the scale's root in octave 0 a note spelled in the scale is.
pub(crate) fn tone_half_steps(tone: &SpelledDegreeTuple, scale: &ChordScale) -> i64 {
    let (degree, octave, accidental) = tone;
    let length = scale.shape.len() as i64;
    let (octaves_up, place) =
        ((degree - MIN_DEGREE).div_euclid(length), (degree - MIN_DEGREE).rem_euclid(length));
    (octave + octaves_up) * HALF_STEPS_PER_OCTAVE
        + scale.shape[place as usize]
        + accidental_steps(accidental.as_deref())
}

/// The notes a step's chord and its Bass add to its root, spelled in the step's own scale, which `step_scale` gives.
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
    let bass = tones_below(&sounding_tones(&root, &tones, inverted), bass, scale);
    tones.into_iter().chain(bass).collect()
}

/// Whether the root of a step's chord sounds in another octave than the step's or not at all, as its Inversion or its
/// Omit says; `chord_tones` then gives it where it sounds.
pub(crate) fn is_root_moved_or_omitted(pattern: &Pattern, step: usize) -> bool {
    if value(pattern, PatternRowWords::CHORD, step).is_none() {
        return false;
    }
    let inversion = value(pattern, PatternRowWords::INVERSION, step).and_then(Data::as_whole);
    if inversion.is_some_and(|inversion| inversion != 0) {
        return true;
    }
    let omit = value(pattern, PatternRowWords::OMIT, step).and_then(Data::as_str);
    omit.and_then(|omit| lookup(OMITTED_ROLES, &omit))
        .is_some_and(|roles| roles.contains(&file_format::ScaleWords::ROOT))
}

/// How many half steps each note that a step sounds is above the root in octave 0 of the step's own scale, which
/// `step_scale` gives, as a step in octave 0 plays them.
pub(crate) fn sounding_half_steps(pattern: &Pattern, step: usize, scale: &ChordScale) -> Vec<i64> {
    let degree = value(pattern, PatternRowWords::DEGREE, step).and_then(Data::as_i64);
    let Some(degree) = degree else { return Vec::new() };
    let root = (degree, 0, value_text(pattern, PatternRowWords::ACCIDENTAL, step));
    let tones = chord_tones(pattern, step, 0, Some(scale));
    let sounding = sounding_tones(&root, &tones, is_root_moved_or_omitted(pattern, step));
    sounding.iter().map(|tone| tone_half_steps(tone, scale)).collect()
}

/// The notes a step sounds: its chord's tones, and its root where they do not contain it already.
fn sounding_tones(
    root: &SpelledDegreeTuple,
    tones: &[SpelledDegreeTuple],
    inverted: bool,
) -> Vec<SpelledDegreeTuple> {
    let root = (!inverted).then_some(root);
    root.into_iter().chain(tones).cloned().collect()
}

#[derive(Clone, Copy)]
struct StepChord<'c> {
    root: &'c SpelledDegreeTuple,
    symbol: &'c str,
    omitted: &'c [&'c str],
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
    let has_only_scale_notes = scale.is_none() || tensions.is_empty();
    let scale_chord = SCALE_CHORDS.iter().find(|(name, _)| *name == symbol);
    if let Some((_, scale_steps)) = scale_chord.filter(|_| has_only_scale_notes) {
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
    let own_steps = own_half_steps(Some(scale), degree, Some(symbol));
    let own = own_steps.len();
    Some(
        with_tensions(own_steps, &tensions)
            .into_iter()
            .enumerate()
            .filter(|(place, steps)| {
                *place >= own || role_of(*steps).is_none_or(|role| !omitted.contains(&role))
            })
            .filter_map(|(_, steps)| degree_above(scale, root, steps))
            .collect(),
    )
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
    let Some(doubling) = doubling.and_then(NoteDoubling::from_word) else {
        return tones;
    };
    let sounding = sounding_tones(root, &tones, inverted);
    let mut added: Vec<SpelledDegreeTuple> = Vec::new();
    for (degree, octave, accidental) in doubling.doubled(&sounding) {
        let tone = (*degree, octave + doubling.octaves(), accidental.clone());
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

/// The Bass's notes moved together by octaves, the first to the nearest octave below the lowest note that sounds.
fn tones_below(
    sounding: &[SpelledDegreeTuple],
    bass: Vec<SpelledDegreeTuple>,
    scale: Option<&ChordScale>,
) -> Vec<SpelledDegreeTuple> {
    let per_octave = scale.map_or(DIATONIC_NOTES, |_| HALF_STEPS_PER_OCTAVE);
    let height = |tone: &SpelledDegreeTuple| match scale {
        Some(scale) => tone_half_steps(tone, scale),
        None => tone.1 * DIATONIC_NOTES + tone.0,
    };
    let lowest = sounding.iter().map(height).min();
    let Some((first, lowest)) = bass.first().map(height).zip(lowest) else {
        return bass;
    };
    let moved = (lowest - 1 - first).div_euclid(per_octave);
    bass.into_iter()
        .map(|(degree, octave, accidental)| (degree, octave + moved, accidental))
        .collect()
}
