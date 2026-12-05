// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Recognizes the chord on each beat from the notes that sound during it. Scene View shows the
//! result.

use llamatron_engine::tables::FIXED_CHORDS;
use llamatron_engine::units::{
    AUGMENTED_FIFTH, DIMINISHED_FIFTH, MAJOR_SEVENTH, MAJOR_SIXTH, MINOR_SEVENTH, MINOR_THIRD,
    PERFECT_FIFTH, TRITONE,
};
use llamatron_math::Rational;
use llamatron_model::values::note::semitones_above_c;
use llamatron_model::values::tables::note::{FLAT_NAMES, SHARP_NAMES};
use llamatron_names::file_format::{ChordSymbol, Quality, INTERVAL_CHORDS};
use llamatron_names::pairs::{lookup, push_onto};
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;
use llamatron_names::{characters, file_format, fill};
use llamatron_strings::{marks, named};

use crate::music::chord_text::ChordScale;
use crate::music::scales::scale_notes;

/// Extra notes are allowed so that a melody's passing notes do not hide the chord.
const MAX_EXTRA_NOTES: usize = 2;
/// A chord's notes must sound for more than this share of the beat, so that a passing note cannot
/// be one.
const MIN_CHORD_TONE_SHARE: (i128, i128) = (1, 4);
const LETTERS: [char; 7] = ['C', 'D', 'E', 'F', 'G', 'A', 'B'];
const ROMAN_NUMERALS: [&str; 7] = ["I", "II", "III", "IV", "V", "VI", "VII"];
const MIN_PITCH_CLASSES: usize = 2;
const THIRD_STEPS: usize = 2;
const FIFTH_STEPS: usize = 4;
const HALF_STEP_BELOW: i64 = -1;
const LETTERS_BY_STEP: [(i64, usize); 10] = [
    (0, 0),
    (1, 1),
    (2, 1),
    (3, 2),
    (4, 2),
    (5, 3),
    (7, 4),
    (9, 5),
    (10, 6),
    (11, 6),
];
const RAISED_FIFTH: i64 = 8;
const SHARP_ELEVENTH_LETTERS: usize = 3;
const FIFTH_LETTERS: usize = 4;
const SIXTH_LETTERS: usize = 5;
const SEVENTH_LETTERS: usize = 6;

/// The chord heard on a beat: when the beat starts, the chord's name, its Roman numeral, and its root's pitch class.
#[derive(Clone, Debug, PartialEq)]
pub struct BeatChord {
    pub start: Rational,
    pub name: String,
    pub numeral: String,
    pub root: i64,
}

/// Times are in whole notes.
pub struct SoundingNote {
    pub start: Rational,
    pub end: Rational,
    pub pitch: i64,
    pub drum: bool,
}

fn short_symbol(symbol: &str) -> &str {
    match symbol {
        ChordSymbol::MAJOR => "",
        ChordSymbol::DOMINANT7 => "7",
        ChordSymbol::DOMINANT9 => "9",
        ChordSymbol::DOMINANT11 => "11",
        ChordSymbol::DOMINANT13 => "13",
        ChordSymbol::POWER => "5",
        other => other,
    }
}

fn pitch_class_of_name(name: &str) -> i64 {
    semitones_above_c(name)
        .unwrap_or(0)
        .rem_euclid(HALF_STEPS_PER_OCTAVE)
}

fn chord_shapes() -> Vec<(&'static str, Vec<i64>)> {
    FIXED_CHORDS
        .iter()
        .filter(|(symbol, _)| !INTERVAL_CHORDS.contains(symbol))
        .map(|(symbol, steps)| {
            let mut shape: Vec<i64> = std::iter::once(0)
                .chain(
                    steps
                        .iter()
                        .map(|step| step.rem_euclid(HALF_STEPS_PER_OCTAVE)),
                )
                .collect();
            shape.sort_unstable();
            shape.dedup();
            (*symbol, shape)
        })
        .collect()
}

fn symbol_shape(symbol: &str) -> Vec<i64> {
    chord_shapes()
        .into_iter()
        .find(|(found, _)| *found == symbol)
        .map(|(_, shape)| shape)
        .unwrap_or_default()
}

type Candidate = ((Rational, usize, usize, bool), i64, &'static str, Vec<i64>);

fn find_chord(
    weights: &[(i64, Rational)],
    bass: Option<i64>,
) -> Option<(i64, &'static str, Option<i64>)> {
    if weights.len() < MIN_PITCH_CLASSES {
        return None;
    }
    let weight = |class: i64| lookup(weights, &class).copied().unwrap_or(Rational::ZERO);
    let share = Rational::new(MIN_CHORD_TONE_SHARE.0, MIN_CHORD_TONE_SHARE.1);
    let mut held: Vec<i64> = weights
        .iter()
        .filter(|(_, weight)| *weight > share)
        .map(|(class, _)| *class)
        .collect();
    held.sort_unstable();
    let shapes = chord_shapes();
    let mut best: Option<Candidate> = None;
    for root in &held {
        for (symbol, shape) in &shapes {
            let members: Vec<i64> = shape
                .iter()
                .map(|step| (root + step).rem_euclid(HALF_STEPS_PER_OCTAVE))
                .collect();
            let extra_notes = weights
                .iter()
                .filter(|(class, _)| !members.contains(class))
                .count();
            if !members.iter().all(|member| held.contains(member)) || extra_notes > MAX_EXTRA_NOTES
            {
                continue;
            }
            let time_sounding = members
                .iter()
                .fold(Rational::ZERO, |total, member| total + weight(*member));
            let rank = (
                Rational::ZERO - time_sounding,
                extra_notes,
                shape.len(),
                Some(*root) != bass,
            );
            let better = match &best {
                None => true,
                Some((best_rank, ..)) => rank < *best_rank,
            };
            if better {
                best = Some((rank, *root, symbol, members));
            }
        }
    }
    let (_, root, symbol, members) = best?;
    let bass = bass.filter(|bass| Some(root) != Some(*bass) && members.contains(bass));
    Some((root, symbol, bass))
}

fn shape_quality(shape: &[i64]) -> &'static str {
    if shape.contains(&MINOR_THIRD) {
        return if shape.contains(&DIMINISHED_FIFTH) && !shape.contains(&(AUGMENTED_FIFTH - 1)) {
            Quality::DIMINISHED
        } else {
            Quality::MINOR
        };
    }
    if shape.contains(&AUGMENTED_FIFTH) && !shape.contains(&(AUGMENTED_FIFTH - 1)) {
        Quality::AUGMENTED
    } else {
        Quality::MAJOR
    }
}

fn spell_on_letter(pitch_class: i64, letter: char) -> Option<String> {
    SHARP_NAMES
        .iter()
        .chain(FLAT_NAMES.iter())
        .find(|name| name.starts_with(letter) && pitch_class_of_name(name) == pitch_class)
        .map(|name| name.to_string())
}

fn spell_scale_by_letter(scale: &ChordScale) -> Option<Vec<String>> {
    if scale.shape.len() != LETTERS.len() {
        return None;
    }
    let first = scale.root.chars().next()?;
    let start = LETTERS.iter().position(|letter| *letter == first)?;
    let root = semitones_above_c(&scale.root)?;
    scale
        .shape
        .iter()
        .enumerate()
        .map(|(degree, step)| {
            spell_on_letter(
                (root + step).rem_euclid(HALF_STEPS_PER_OCTAVE),
                LETTERS[(start + degree) % LETTERS.len()],
            )
        })
        .collect()
}

fn scale_names(scale: Option<&ChordScale>) -> Vec<String> {
    let Some(scale) = scale else {
        return Vec::new();
    };
    spell_scale_by_letter(scale).unwrap_or_else(|| {
        scale_notes(&scale.root, &scale.kind)
            .split(characters::SPACE)
            .map(str::to_string)
            .collect()
    })
}

fn spell_pitch_class(pitch_class: i64, scale: Option<&ChordScale>) -> String {
    if scale.is_none() {
        return SHARP_NAMES[pitch_class as usize].to_string();
    }
    let names = scale_names(scale);
    if let Some(name) = names
        .iter()
        .find(|name| pitch_class_of_name(name) == pitch_class)
    {
        return name.clone();
    }
    let flats = names
        .iter()
        .any(|name| FLAT_NAMES.contains(&name.as_str()) && !SHARP_NAMES.contains(&name.as_str()));
    (if flats { FLAT_NAMES } else { SHARP_NAMES })[pitch_class as usize].to_string()
}

struct AppliedChord {
    numeral: String,
    degree: usize,
    letters: usize,
}

fn degree_triad(shape: &[i64], degree: usize) -> Vec<i64> {
    let length = shape.len();
    let third =
        (shape[(degree + THIRD_STEPS) % length] - shape[degree]).rem_euclid(HALF_STEPS_PER_OCTAVE);
    let fifth =
        (shape[(degree + FIFTH_STEPS) % length] - shape[degree]).rem_euclid(HALF_STEPS_PER_OCTAVE);
    let mut triad = vec![0, third, fifth];
    triad.sort_unstable();
    triad.dedup();
    triad
}

fn applied_chord(root: i64, symbol: &str, scale: Option<&ChordScale>) -> Option<AppliedChord> {
    let scale = scale?;
    let (numeral, below, letters) = match symbol {
        ChordSymbol::MAJOR => (marks::MSG_DOMINANT_NUMERAL, PERFECT_FIFTH, FIFTH_LETTERS),
        ChordSymbol::DOMINANT7 => (
            marks::MSG_DOMINANT_SEVENTH_NUMERAL,
            PERFECT_FIFTH,
            FIFTH_LETTERS,
        ),
        ChordSymbol::DIMINISHED => (
            marks::MSG_LEADING_TONE_NUMERAL,
            HALF_STEP_BELOW,
            SEVENTH_LETTERS,
        ),
        ChordSymbol::DIMINISHED7 => (
            marks::MSG_LEADING_TONE_SEVENTH_NUMERAL,
            HALF_STEP_BELOW,
            SEVENTH_LETTERS,
        ),
        _ => return None,
    };
    if scale.shape.len() != ROMAN_NUMERALS.len() {
        return None;
    }
    let tonic = semitones_above_c(&scale.root)?;
    let in_scale = symbol_shape(symbol).iter().all(|step| {
        scale
            .shape
            .contains(&(root + step - tonic).rem_euclid(HALF_STEPS_PER_OCTAVE))
    });
    let target = (root - below - tonic).rem_euclid(HALF_STEPS_PER_OCTAVE);
    if in_scale || !scale.shape.contains(&target) || target == 0 {
        return None;
    }
    let degree = scale.shape.iter().position(|step| *step == target)?;
    let quality = shape_quality(&degree_triad(&scale.shape, degree));
    if quality != Quality::MAJOR && quality != Quality::MINOR {
        return None;
    }
    let mut target_numeral = ROMAN_NUMERALS[degree].to_string();
    if quality == Quality::MINOR {
        target_numeral = target_numeral.to_lowercase();
    }
    Some(AppliedChord {
        numeral: named(
            marks::MSG_SECONDARY_DOMINANT,
            &[
                (fill::DOMINANT, numeral.into()),
                (fill::TARGET, target_numeral.as_str().into()),
            ],
        ),
        degree,
        letters,
    })
}

fn root_name(root: i64, applied: Option<&AppliedChord>, scale: Option<&ChordScale>) -> String {
    let names = scale_names(scale);
    if let Some(name) = names.iter().find(|name| pitch_class_of_name(name) == root) {
        return name.clone();
    }
    if let Some(applied) = applied {
        if let Some(start) = names
            .get(applied.degree)
            .and_then(|name| name.chars().next())
            .and_then(|first| LETTERS.iter().position(|letter| *letter == first))
        {
            if let Some(found) =
                spell_on_letter(root, LETTERS[(start + applied.letters) % LETTERS.len()])
            {
                return found;
            }
        }
    }
    if scale.is_none() {
        return SHARP_NAMES[root as usize].to_string();
    }
    FLAT_NAMES[root as usize].to_string()
}

fn letters_above(step: i64, shape: &[i64]) -> usize {
    if step == TRITONE {
        return if shape.contains(&PERFECT_FIFTH) {
            SHARP_ELEVENTH_LETTERS
        } else {
            FIFTH_LETTERS
        };
    }
    if step == RAISED_FIFTH {
        return if shape.contains(&PERFECT_FIFTH) {
            SIXTH_LETTERS
        } else {
            FIFTH_LETTERS
        };
    }
    if step == MAJOR_SIXTH
        && shape.contains(&MINOR_THIRD)
        && shape.contains(&TRITONE)
        && !shape.contains(&MINOR_SEVENTH)
        && !shape.contains(&MAJOR_SEVENTH)
    {
        return SEVENTH_LETTERS;
    }
    lookup(&LETTERS_BY_STEP, &step).copied().unwrap_or(0)
}

fn chord_tone_names(root: i64, symbol: &str, scale: Option<&ChordScale>) -> Vec<(i64, String)> {
    let root_spelling = root_name(root, applied_chord(root, symbol, scale).as_ref(), scale);
    let start = root_spelling
        .chars()
        .next()
        .and_then(|first| LETTERS.iter().position(|letter| *letter == first))
        .unwrap_or(0);
    let shape = symbol_shape(symbol);
    shape
        .iter()
        .map(|step| {
            let letter = LETTERS[(start + letters_above(*step, &shape)) % LETTERS.len()];
            let pitch_class = (root + step).rem_euclid(HALF_STEPS_PER_OCTAVE);
            (
                pitch_class,
                spell_on_letter(pitch_class, letter)
                    .unwrap_or_else(|| spell_pitch_class(pitch_class, scale)),
            )
        })
        .collect()
}

fn root_numeral(root: i64, symbol: &str, scale: &ChordScale) -> String {
    let shape = &scale.shape;
    let mut above =
        (root - semitones_above_c(&scale.root).unwrap_or(0)).rem_euclid(HALF_STEPS_PER_OCTAVE);
    let mut accidental = String::new();
    if !shape.contains(&above) {
        above = (above + 1).rem_euclid(HALF_STEPS_PER_OCTAVE);
        accidental = marks::MSG_ACCIDENTAL_MARKS
            .iter()
            .find(|(sign, _)| *sign == file_format::Accidental::FLAT)
            .map_or(String::new(), |(_, mark)| mark.to_string());
        if !shape.contains(&above) {
            return String::new();
        }
    }
    let degree = shape.iter().position(|step| *step == above).unwrap_or(0);
    let quality = shape_quality(&symbol_shape(symbol));
    let mut numeral = ROMAN_NUMERALS[degree % ROMAN_NUMERALS.len()].to_string();
    if quality == Quality::MINOR || quality == Quality::DIMINISHED {
        numeral = numeral.to_lowercase();
    }
    let mark = lookup(marks::MSG_QUALITY_MARKS, &quality)
        .copied()
        .unwrap_or("");
    format!("{accidental}{numeral}{mark}")
}

pub fn chord_texts(
    root: i64,
    symbol: &str,
    scale: Option<&ChordScale>,
    bass: Option<i64>,
) -> (String, String) {
    let applied = applied_chord(root, symbol, scale);
    let mut name = format!(
        "{}{}",
        root_name(root, applied.as_ref(), scale),
        short_symbol(symbol)
    );
    if let Some(bass) = bass {
        let tones = chord_tone_names(root, symbol, scale);
        let bass_name = tones
            .iter()
            .find(|(class, _)| *class == bass)
            .map_or_else(|| spell_pitch_class(bass, scale), |(_, name)| name.clone());
        name = named(
            marks::MSG_SCENE_VIEW_SLASH_CHORD,
            &[
                (fill::CHORD, name.as_str().into()),
                (fill::BASS, bass_name.as_str().into()),
            ],
        );
    }
    let Some(scale) = scale else {
        return (name, String::new());
    };
    match applied {
        Some(applied) => (name, applied.numeral),
        None => {
            let numeral = root_numeral(root, symbol, scale);
            (name, numeral)
        }
    }
}

fn covered_time(spans: &mut [(Rational, Rational)]) -> Rational {
    spans.sort();
    let mut total = Rational::ZERO;
    let mut covered_until: Option<Rational> = None;
    for (start, end) in spans.iter() {
        match covered_until {
            Some(until) if *start <= until => {
                if *end > until {
                    total = total + (*end - until);
                    covered_until = Some(*end);
                }
            }
            _ => {
                total = total + (*end - *start);
                covered_until = Some(*end);
            }
        }
    }
    total
}

pub fn beat_chords(
    notes: &[SoundingNote],
    length: Rational,
    beat: Rational,
    scale: Option<&ChordScale>,
) -> Vec<BeatChord> {
    let mut chords = Vec::new();
    let mut start = Rational::ZERO;
    while start < length {
        let end = start + beat;
        let mut spans: Vec<(i64, Vec<(Rational, Rational)>)> = Vec::new();
        let mut lowest: Option<i64> = None;
        for note in notes {
            if note.drum || note.end <= start || note.start >= end {
                continue;
            }
            let class = note.pitch.rem_euclid(HALF_STEPS_PER_OCTAVE);
            let span = (note.start.max(start), note.end.min(end));
            push_onto(&mut spans, class, span);
            lowest = Some(lowest.map_or(note.pitch, |held: i64| held.min(note.pitch)));
        }
        let weights: Vec<(i64, Rational)> = spans
            .iter_mut()
            .map(|(class, spans)| (*class, covered_time(spans) / beat))
            .collect();
        if let Some((root, symbol, bass)) = find_chord(
            &weights,
            lowest.map(|pitch| pitch.rem_euclid(HALF_STEPS_PER_OCTAVE)),
        ) {
            let (name, numeral) = chord_texts(root, symbol, scale, bass);
            chords.push(BeatChord {
                start,
                name,
                numeral,
                root,
            });
        }
        start = end;
    }
    chords
}
