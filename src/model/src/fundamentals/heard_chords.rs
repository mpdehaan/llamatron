// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Recognizes the chord on each beat from the notes that sound during it. Scene View shows the
//! result.

use llamatron_core::editing::word::ClosedSet;
use llamatron_math::Rational;
use llamatron_music_theory::constants::units::{
    AUGMENTED_FIFTH, DIMINISHED_FIFTH, HALF_STEPS_PER_OCTAVE, MINOR_THIRD, PERFECT_FIFTH,
};
use llamatron_music_theory::numeral::ROMAN_NUMERALS;
use llamatron_strings::text::fill;
use llamatron_strings::utils::pairs::{lookup, push_onto};
use llamatron_strings::{marks, named};

use crate::file::constants::file_format::{
    ChordQualityWords, ChordSymbol, ACCIDENTALS, INTERVAL_CHORDS,
};
use crate::fundamentals::chord_text::{
    degrees_reaching, pitch_class_name, root_name, spelled_note, ChordScale,
};
use crate::fundamentals::fixed_chords::FIXED_CHORDS;
use crate::fundamentals::triads::{half_steps_above, triad_quality, FIFTH_STEPS, THIRD_STEPS};
use crate::objects::choices::accidental_sign::{accidental_mark, AccidentalSign};
use crate::objects::choices::chord_quality::quality_mark;
use crate::values::note::semitones_above_c;

/// Extra notes are allowed so that a melody's passing notes do not hide the chord.
const MAX_EXTRA_NOTES: usize = 2;
/// A chord's notes must sound for more than this share of the beat, so that a passing note cannot
/// be one.
const MIN_CHORD_TONE_SHARE: (i128, i128) = (1, 4);
const MIN_PITCH_CLASSES: usize = 2;
const HALF_STEP_BELOW: i64 = -1;
/// The scale steps an applied chord's root stands above the degree it leads to.
const FIFTH_LETTERS: usize = 4;
const SEVENTH_LETTERS: usize = 6;

/// The chord heard on a beat: when the beat starts, the chord's name, its Roman numeral, and its root's pitch class.
#[derive(Clone, Debug, PartialEq)]
pub struct BeatChord {
    pub start: Rational,
    pub name: String,
    pub numeral: String,
    pub(crate) root: i64,
}

/// Times are in whole notes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundingNote {
    pub start: Rational,
    pub end: Rational,
    pub pitch: i64,
    pub drum: bool,
}

fn short_symbol(symbol: &str) -> &str {
    match symbol {
        ChordSymbol::MAJOR => "",
        ChordSymbol::DOMINANT7 => marks::MSG_DOMINANT7_CHORD_SUFFIX,
        ChordSymbol::DOMINANT9 => marks::MSG_DOMINANT9_CHORD_SUFFIX,
        ChordSymbol::DOMINANT11 => marks::MSG_DOMINANT11_CHORD_SUFFIX,
        ChordSymbol::DOMINANT13 => marks::MSG_DOMINANT13_CHORD_SUFFIX,
        ChordSymbol::POWER => marks::MSG_POWER_CHORD_SUFFIX,
        other => other,
    }
}

fn chord_shapes() -> Vec<(&'static str, Vec<i64>)> {
    FIXED_CHORDS
        .iter()
        .filter(|(symbol, _)| !INTERVAL_CHORDS.contains(symbol))
        .map(|(symbol, steps)| {
            let mut shape: Vec<i64> = std::iter::once(0)
                .chain(steps.iter().map(|step| step.rem_euclid(HALF_STEPS_PER_OCTAVE)))
                .collect();
            shape.sort_unstable();
            shape.dedup();
            (*symbol, shape)
        })
        .collect()
}

fn symbol_shape(symbol: &str) -> Vec<i64> {
    lookup(&chord_shapes(), &symbol).cloned().unwrap_or_default()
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
    let mut held: Vec<i64> =
        weights.iter().filter(|(_, weight)| *weight > share).map(|(class, _)| *class).collect();
    held.sort_unstable();
    let shapes = chord_shapes();
    let mut best: Option<Candidate> = None;
    for root in &held {
        for (symbol, shape) in &shapes {
            let members: Vec<i64> =
                shape.iter().map(|step| (root + step).rem_euclid(HALF_STEPS_PER_OCTAVE)).collect();
            let extra_notes = weights.iter().filter(|(class, _)| !members.contains(class)).count();
            if !members.iter().all(|member| held.contains(member)) || extra_notes > MAX_EXTRA_NOTES
            {
                continue;
            }
            let time_sounding =
                members.iter().fold(Rational::ZERO, |total, member| total + weight(*member));
            let rank =
                (Rational::ZERO - time_sounding, extra_notes, shape.len(), Some(*root) != bass);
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

/// The chord some pitch classes make where they are struck together, its root and its symbol, one struck first taken as
/// the root where two chords fit; None where they are no chord that has a name.
pub(crate) fn sounded_together(struck: &[i64], first: i64) -> Option<(i64, &'static str)> {
    let class = |note: &i64| note.rem_euclid(HALF_STEPS_PER_OCTAVE);
    let mut classes: Vec<i64> = struck.iter().map(class).collect();
    classes.sort_unstable();
    classes.dedup();
    let weights: Vec<(i64, Rational)> =
        classes.into_iter().map(|note| (note, Rational::whole(1))).collect();
    find_chord(&weights, Some(class(&first))).map(|(root, symbol, _)| (root, symbol))
}

fn shape_quality(shape: &[i64]) -> &'static str {
    if shape.contains(&MINOR_THIRD) {
        return if shape.contains(&DIMINISHED_FIFTH) && !shape.contains(&(AUGMENTED_FIFTH - 1)) {
            ChordQualityWords::DIMINISHED
        } else {
            ChordQualityWords::MINOR
        };
    }
    if shape.contains(&AUGMENTED_FIFTH) && !shape.contains(&(AUGMENTED_FIFTH - 1)) {
        ChordQualityWords::AUGMENTED
    } else {
        ChordQualityWords::MAJOR
    }
}

/// A chord that leads to a degree of its scale, as a dominant or a leading-tone chord: its numeral, and the degree its
/// root is written on, counted from 1, with the sign that raises or lowers that degree's note to the root.
struct AppliedChord {
    numeral: String,
    root: Option<(i64, Option<AccidentalSign>)>,
}

/// The degree at a place in a scale, counted from 1, with the sign that raises or lowers its note to a pitch class, or
/// nothing where one sign does not reach it.
fn degree_reaching(
    pitch_class: i64,
    scale: &ChordScale,
    place: usize,
) -> Option<(i64, Option<AccidentalSign>)> {
    let tonic = semitones_above_c(&scale.root)?;
    let above_note = (pitch_class - tonic - scale.shape[place]).rem_euclid(HALF_STEPS_PER_OCTAVE);
    let degree = place as i64 + 1;
    if above_note == 0 {
        return Some((degree, None));
    }
    let (word, _) = ACCIDENTALS
        .iter()
        .find(|(_, half_steps)| half_steps.rem_euclid(HALF_STEPS_PER_OCTAVE) == above_note)?;
    AccidentalSign::from_word(word).map(|sign| (degree, Some(sign)))
}

fn applied_chord(root: i64, symbol: &str, scale: Option<&ChordScale>) -> Option<AppliedChord> {
    let scale = scale?;
    let (numeral, below, letters) = match symbol {
        ChordSymbol::MAJOR => (marks::MSG_DOMINANT_NUMERAL, PERFECT_FIFTH, FIFTH_LETTERS),
        ChordSymbol::DOMINANT7 => {
            (marks::MSG_DOMINANT_SEVENTH_NUMERAL, PERFECT_FIFTH, FIFTH_LETTERS)
        }
        ChordSymbol::DIMINISHED => {
            (marks::MSG_LEADING_TONE_NUMERAL, HALF_STEP_BELOW, SEVENTH_LETTERS)
        }
        ChordSymbol::DIMINISHED7 => {
            (marks::MSG_LEADING_TONE_SEVENTH_NUMERAL, HALF_STEP_BELOW, SEVENTH_LETTERS)
        }
        _ => return None,
    };
    if scale.shape.len() != ROMAN_NUMERALS.len() {
        return None;
    }
    let tonic = semitones_above_c(&scale.root)?;
    let in_scale = symbol_shape(symbol)
        .iter()
        .all(|step| scale.shape.contains(&(root + step - tonic).rem_euclid(HALF_STEPS_PER_OCTAVE)));
    let target = (root - below - tonic).rem_euclid(HALF_STEPS_PER_OCTAVE);
    if in_scale || !scale.shape.contains(&target) || target == 0 {
        return None;
    }
    let degree = scale.shape.iter().position(|step| *step == target)?;
    let place = degree as i64;
    let quality = triad_quality(
        half_steps_above(&scale.shape, place, THIRD_STEPS),
        half_steps_above(&scale.shape, place, FIFTH_STEPS),
    );
    if quality != ChordQualityWords::MAJOR && quality != ChordQualityWords::MINOR {
        return None;
    }
    let mut target_numeral = ROMAN_NUMERALS[degree].to_string();
    if quality == ChordQualityWords::MINOR {
        target_numeral = target_numeral.to_lowercase();
    }
    Some(AppliedChord {
        numeral: named(
            marks::MSG_SECONDARY_DOMINANT,
            &[(fill::DOMINANT, numeral.into()), (fill::TARGET, target_numeral.as_str().into())],
        ),
        root: degree_reaching(root, scale, (degree + letters) % scale.shape.len()),
    })
}

fn root_numeral(root: i64, symbol: &str, scale: &ChordScale) -> String {
    // A numeral names a root outside the scale by the degree above it, flattened.
    let Some((degree, sign)) =
        degrees_reaching(scale, root, &[AccidentalSign::Flat]).first().copied()
    else {
        return String::new();
    };
    let quality = shape_quality(&symbol_shape(symbol));
    let place = (degree - 1) as usize % ROMAN_NUMERALS.len();
    let mut numeral = ROMAN_NUMERALS[place].to_string();
    if quality == ChordQualityWords::MINOR || quality == ChordQualityWords::DIMINISHED {
        numeral = numeral.to_lowercase();
    }
    let accidental = accidental_mark(sign.map(AccidentalSign::word));
    let mark = quality_mark(quality);
    format!("{accidental}{numeral}{mark}")
}

/// The name of a chord's root, as the applied chord it is spells it, else as the scale does.
fn spelled_root(applied: Option<&AppliedChord>, root: i64, scale: Option<&ChordScale>) -> String {
    match applied.and_then(|applied| applied.root) {
        Some((degree, sign)) => root_name(scale, degree, sign.map(AccidentalSign::word)),
        None => pitch_class_name(scale, root),
    }
}

/// The name of a heard chord's root, as the chord's own name spells it.
pub(crate) fn chord_root_name(root: i64, symbol: &str, scale: Option<&ChordScale>) -> String {
    spelled_root(applied_chord(root, symbol, scale).as_ref(), root, scale)
}

/// A heard chord's name, its bass after a slash where the bass is not its root, and its numeral in the scale.
pub fn chord_texts(
    root: i64,
    symbol: &str,
    scale: Option<&ChordScale>,
    bass: Option<i64>,
) -> (String, String) {
    let applied = applied_chord(root, symbol, scale);
    let root_spelling = spelled_root(applied.as_ref(), root, scale);
    let mut name = format!("{root_spelling}{}", short_symbol(symbol));
    if let Some(bass) = bass {
        let above_root = (bass - root).rem_euclid(HALF_STEPS_PER_OCTAVE);
        let bass_name = spelled_note(&root_spelling, above_root);
        name = named(
            marks::MSG_SCENE_VIEW_SLASH_CHORD,
            &[(fill::CHORD, name.as_str().into()), (fill::BASS, bass_name.as_str().into())],
        );
    }
    let Some(scale) = scale else {
        return (name, String::new());
    };
    match applied {
        Some(applied) => (name, applied.numeral),
        None => (name, root_numeral(root, symbol, scale)),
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
        let weights: Vec<(i64, Rational)> =
            spans.iter_mut().map(|(class, spans)| (*class, covered_time(spans) / beat)).collect();
        if let Some((root, symbol, bass)) =
            find_chord(&weights, lowest.map(|pitch| pitch.rem_euclid(HALF_STEPS_PER_OCTAVE)))
        {
            let (name, numeral) = chord_texts(root, symbol, scale, bass);
            chords.push(BeatChord { start, name, numeral, root });
        }
        start = end;
    }
    chords
}

#[cfg(test)]
mod tests {
    use llamatron_music_theory::constants::scales::ScaleTypeWords;

    use super::*;

    const F_SHARP: &str = "F#";

    #[test]
    fn a_diminished_chord_on_f_sharp_majors_seventh_degree_is_spelled_on_e_sharp() {
        let e_sharp = 5;
        let scale = ChordScale::new(F_SHARP, ScaleTypeWords::MAJOR);
        let (name, _) = chord_texts(e_sharp, ChordSymbol::DIMINISHED, scale.as_ref(), None);
        assert_eq!(name, format!("E#{}", short_symbol(ChordSymbol::DIMINISHED)));
    }

    #[test]
    fn a_black_key_root_with_no_scale_is_spelled_from_the_no_scale_set() {
        let c_sharp = 1;
        let e_flat = 3;
        assert_eq!(chord_texts(c_sharp, ChordSymbol::MAJOR, None, None).0, "C#");
        assert_eq!(chord_texts(e_flat, ChordSymbol::MAJOR, None, None).0, "Eb");
    }
}
