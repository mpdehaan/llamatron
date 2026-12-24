// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Writes a chord's name and spells its notes.

use llamatron_core::editing::word::ClosedSet;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::spoken::as_words;
use llamatron_strings::text::fill;
use llamatron_strings::utils::pairs::lookup;
use llamatron_strings::{marks, messages, named};

use crate::file::constants::file_format;
use crate::file::constants::file_format::{ChordSymbol, ACCIDENTALS, SCALE_CHORDS, TENSIONS};
use crate::fundamentals::fixed_chords::FIXED_CHORDS;
use crate::objects::choices::accidental_sign::{accidental_mark, AccidentalSign};
use crate::objects::choices::note_doubling::NoteDoubling;
use crate::objects::choices::written_chord::{chord_said, StoredChord};
use crate::values::note::semitones_above_c;
use crate::values::scale::ScaleType;
use crate::values::tables::note::{FIRST_DEGREE, FLAT_NAMES, SHARP_NAMES};

const FALLBACK_LETTER: char = 'C';

const HALF_OCTAVE: i64 = 6;
const LETTERS: &str = "CDEFGAB";
const MAX_SIGNS: i64 = 1;
const DEFAULT_ROOT: &str = "C";
const DEFAULT_SHAPE: [i64; 7] = [0, 2, 4, 5, 7, 9, 11];
const LETTER_PER_NOTE_SIZE: usize = 7;
const LETTER_STEPS_WITHIN_OCTAVE: [usize; 12] = [0, 1, 1, 2, 2, 3, 4, 4, 4, 5, 6, 6];
const LETTER_STEPS_PAST_OCTAVE: [(i64, usize); 7] =
    [(1, 1), (2, 1), (3, 1), (5, 3), (6, 3), (8, 5), (9, 5)];
/// Each black key's degree of C major and sign where there is no scale: C#, Eb, F#, G#, Bb (2703 A).
const BLACK_KEYS_WITHOUT_SCALE: [(i64, (i64, Option<AccidentalSign>)); 5] = [
    (1, (1, Some(AccidentalSign::Sharp))),
    (3, (3, Some(AccidentalSign::Flat))),
    (6, (4, Some(AccidentalSign::Sharp))),
    (8, (5, Some(AccidentalSign::Sharp))),
    (10, (7, Some(AccidentalSign::Flat))),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChordScale {
    pub(crate) root: String,
    pub(crate) kind: String,
    pub(crate) shape: Vec<i64>,
    /// The shape of seven notes that gives its notes their letters, all of them or all but one; none where no scale does.
    lettered_shape: Option<&'static [i64]>,
}

impl ChordScale {
    pub fn new(root: &str, kind: &str) -> Option<ChordScale> {
        let found = ScaleType::named(kind)?;
        Some(ChordScale {
            root: root.to_string(),
            kind: kind.to_string(),
            shape: found.shape().to_vec(),
            lettered_shape: found.lettered_shape(),
        })
    }

    /// The MIDI number of its root in octave 0.
    pub(crate) fn root_key(&self) -> i64 {
        semitones(&self.root)
    }

    /// The names of its notes from its root up, such as F G A Bb C D E.
    pub(crate) fn note_names(&self) -> Vec<String> {
        (FIRST_DEGREE..).zip(&self.shape).map(|(degree, _)| self.degree_name(degree)).collect()
    }

    /// The name of its note that a MIDI number sounds in any octave; none for a number that sounds none of its notes.
    pub(crate) fn note_name(&self, key: i64) -> Option<String> {
        let above_root = (key - self.root_key()).rem_euclid(HALF_STEPS_PER_OCTAVE);
        degree_on(&self.shape, above_root).map(|degree| self.degree_name(degree))
    }

    fn degree_name(&self, degree: i64) -> String {
        root_name(Some(self), degree, None)
    }

    /// Whether it is written with flats: its root has one, or a note of it that has a letter is that letter's flat.
    fn has_flats(&self) -> bool {
        self.root.contains(marks::MSG_FLAT_SPELLED)
            || (FIRST_DEGREE..)
                .zip(&self.shape)
                .filter_map(|(degree, _)| degree_letter(Some(self), degree, None))
                .any(|(_, signs)| signs < 0)
    }
}

/// The name of the note a MIDI number sounds beside a scale: the scale's own for a note of it, else a black key's with
/// a flat where the scale's notes have flats and with a sharp elsewhere, so that their names do not mix the two; with
/// no scale, as C major's degrees write it.
pub(crate) fn key_name(scale: Option<&ChordScale>, key: i64) -> String {
    match scale {
        Some(scale) => scale.note_name(key).unwrap_or_else(|| pitch_name(key, scale.has_flats())),
        None => pitch_class_name(None, key.rem_euclid(HALF_STEPS_PER_OCTAVE)),
    }
}

pub(crate) struct SpelledChord {
    pub(crate) name: String,
    pub(crate) long_name: String,
    pub(crate) notes: Vec<String>,
}

pub fn in_title_case(text: &str) -> String {
    let mut result = String::new();
    let mut after_letter = false;
    for character in text.chars() {
        if character.is_alphabetic() {
            if after_letter {
                result.extend(character.to_lowercase());
            } else {
                result.extend(character.to_uppercase());
            }
            after_letter = true;
        } else {
            result.push(character);
            after_letter = false;
        }
    }
    result
}

pub fn borrowed(scale: Option<&ChordScale>, kind: Option<&str>) -> Option<ChordScale> {
    match (scale, kind) {
        (Some(scale), Some(kind)) => {
            ChordScale::new(&scale.root, kind).or_else(|| Some(scale.clone()))
        }
        (scale, _) => scale.cloned(),
    }
}

pub(crate) fn scale_text(scale: &ChordScale) -> String {
    named(
        marks::MSG_SCALE_NAMED,
        &[
            (fill::ROOT, scale.root.as_str().into()),
            (fill::KIND, in_title_case(&as_words(&scale.kind)).as_str().into()),
        ],
    )
}

pub(crate) fn degree_text(degree: i64, accidental: Option<&str>) -> String {
    let mark = accidental_mark(accidental);
    format!("{mark}{degree}")
}

pub fn scale_shape(scale: Option<&ChordScale>) -> Vec<i64> {
    scale.map_or(DEFAULT_SHAPE.to_vec(), |scale| scale.shape.clone())
}

fn semitones(name: &str) -> i64 {
    semitones_above_c(name).unwrap_or(0)
}

fn letter_steps(half_steps: i64) -> usize {
    let within = half_steps.rem_euclid(HALF_STEPS_PER_OCTAVE);
    if half_steps > HALF_STEPS_PER_OCTAVE {
        if let Some((_, steps)) =
            LETTER_STEPS_PAST_OCTAVE.iter().find(|(found, _)| *found == within)
        {
            return *steps;
        }
    }
    LETTER_STEPS_WITHIN_OCTAVE[within as usize]
}

fn nth_letter(place: usize) -> char {
    LETTERS.chars().nth(place % LETTERS.len()).unwrap_or(FALLBACK_LETTER)
}

fn letter_index(name: &str) -> usize {
    name.chars().next().and_then(|first| LETTERS.find(first)).unwrap_or(0)
}

fn accidentals_needed(pitch: i64, letter: char) -> i64 {
    (pitch - semitones(&letter.to_string()) + HALF_OCTAVE).rem_euclid(HALF_STEPS_PER_OCTAVE)
        - HALF_OCTAVE
}

fn spell_note(letter: char, signs: i64) -> String {
    if signs > 0 {
        format!("{letter}{}", marks::MSG_SHARP_SPELLED.repeat(signs as usize))
    } else {
        format!("{letter}{}", marks::MSG_FLAT_SPELLED.repeat((-signs) as usize))
    }
}

fn pitch_name(pitch: i64, flat: bool) -> String {
    let place = pitch.rem_euclid(HALF_STEPS_PER_OCTAVE) as usize;
    if flat { FLAT_NAMES[place] } else { SHARP_NAMES[place] }.to_string()
}

/// The note a number of half steps above a spelled root, on the letter its interval names.
pub(crate) fn spelled_note(root: &str, half_steps: i64) -> String {
    let letter = nth_letter(letter_index(root) + letter_steps(half_steps));
    let pitch = (semitones(root) + half_steps).rem_euclid(HALF_STEPS_PER_OCTAVE);
    let signs = accidentals_needed(pitch, letter);
    if signs.abs() > MAX_SIGNS {
        return pitch_name(pitch, root.contains(marks::MSG_FLAT_SPELLED));
    }
    spell_note(letter, signs)
}

fn scale_root(scale: Option<&ChordScale>) -> &str {
    scale.map_or(DEFAULT_ROOT, |scale| scale.root.as_str())
}

/// The place in its scale's shape of a degree, counted from 1.
fn degree_place(shape: &[i64], degree: i64) -> usize {
    (degree - 1).rem_euclid(shape.len() as i64) as usize
}

/// The pitch class of a scale's note on a degree, raised or lowered by an accidental.
fn degree_pitch(scale: Option<&ChordScale>, degree: i64, accidental: Option<&str>) -> i64 {
    let shape = scale_shape(scale);
    let raised = accidental
        .and_then(|accidental| lookup(ACCIDENTALS, &accidental))
        .map_or(0, |half_steps| *half_steps);
    (semitones(scale_root(scale)) + shape[degree_place(&shape, degree)] + raised)
        .rem_euclid(HALF_STEPS_PER_OCTAVE)
}

/// How many letters over its root's a scale's note on a degree is written: a note a letter in a scale of seven notes, and
/// in another as in the scale of seven notes that gives it its letters; none for a note that scale has not.
fn letters_over_root(scale: Option<&ChordScale>, degree: i64) -> Option<usize> {
    let shape = scale_shape(scale);
    let written = shape[degree_place(&shape, degree)];
    let lettered = scale.map_or(Some(DEFAULT_SHAPE.as_slice()), |scale| scale.lettered_shape)?;
    lettered.iter().position(|note| *note == written)
}

/// The letter a degree's note, raised or lowered by an accidental, is written on, with its sharps (above zero) or flats
/// (below): where the scale has a letter for the note and at most one sign reaches it.
fn degree_letter(
    scale: Option<&ChordScale>,
    degree: i64,
    accidental: Option<&str>,
) -> Option<(char, i64)> {
    let over_root = letters_over_root(scale, degree)?;
    let letter = nth_letter(letter_index(scale_root(scale)) + over_root);
    let signs = accidentals_needed(degree_pitch(scale, degree, accidental), letter);
    (signs.abs() <= MAX_SIGNS).then_some((letter, signs))
}

pub(crate) fn root_name(
    scale: Option<&ChordScale>,
    degree: i64,
    accidental: Option<&str>,
) -> String {
    if let Some((letter, signs)) = degree_letter(scale, degree, accidental) {
        return spell_note(letter, signs);
    }
    let pitch = degree_pitch(scale, degree, accidental);
    let is_flattened = accidental == Some(file_format::Accidental::FLAT);
    let is_beside_flats =
        |scale: &ChordScale| scale.shape.len() != LETTER_PER_NOTE_SIZE && scale.has_flats();
    pitch_name(pitch, is_flattened || scale.is_some_and(is_beside_flats))
}

/// The degree a number of half steps above a scale's root stands on, counted from 1.
fn degree_on(shape: &[i64], above_root: i64) -> Option<i64> {
    shape.iter().position(|step| *step == above_root).map(|place| place as i64 + 1)
}

/// The degrees of a scale that reach a pitch class: its own degree alone where it is one, else each degree a half step
/// away that one of the signs given raises or lowers to it, in the signs' order.
pub(crate) fn degrees_reaching(
    scale: &ChordScale,
    pitch_class: i64,
    signs: &[AccidentalSign],
) -> Vec<(i64, Option<AccidentalSign>)> {
    let above_root = (pitch_class - semitones(&scale.root)).rem_euclid(HALF_STEPS_PER_OCTAVE);
    if let Some(degree) = degree_on(&scale.shape, above_root) {
        return vec![(degree, None)];
    }
    signs
        .iter()
        .filter_map(|sign| {
            let half_steps = lookup(ACCIDENTALS, &sign.word()).copied().unwrap_or(0);
            let below_sign = (above_root - half_steps).rem_euclid(HALF_STEPS_PER_OCTAVE);
            degree_on(&scale.shape, below_sign).map(|degree| (degree, Some(*sign)))
        })
        .collect()
}

/// The degree of a scale a pitch class is, with the sign that raises or lowers that degree's note to it: its own
/// degree, else whichever of the degree a half step above, flattened, and the degree a half step below, sharpened, is
/// written with fewer signs, the flat where they tie (2775 A). With no scale, C major's degree, and a black key's from
/// its table.
fn degree_of_pitch_class(
    scale: Option<&ChordScale>,
    pitch_class: i64,
) -> Option<(i64, Option<AccidentalSign>)> {
    let Some(found) = scale else {
        return degree_on(&DEFAULT_SHAPE, pitch_class)
            .map(|degree| (degree, None))
            .or_else(|| lookup(&BLACK_KEYS_WITHOUT_SCALE, &pitch_class).copied());
    };
    let signs_written = |degree: i64, sign: Option<AccidentalSign>| {
        degree_letter(scale, degree, sign.map(AccidentalSign::word))
            .map_or(MAX_SIGNS + 1, |(_, signs)| signs.abs())
    };
    degrees_reaching(found, pitch_class, &[AccidentalSign::Flat, AccidentalSign::Sharp])
        .into_iter()
        .min_by_key(|(degree, sign)| signs_written(*degree, *sign))
}

/// The degree of a scale a MIDI note number is, with the sign that raises or lowers that degree's note to it and the
/// octave the scale's root starts it from, as a step writes it; C major's where there is no scale (2703 A); none where
/// no degree is a half step from it.
pub fn key_degree(
    scale: Option<&ChordScale>,
    key: i64,
) -> Option<(i64, i64, Option<AccidentalSign>)> {
    let (degree, sign) = degree_of_pitch_class(scale, key.rem_euclid(HALF_STEPS_PER_OCTAVE))?;
    let raised = sign.and_then(|sign| lookup(ACCIDENTALS, &sign.word())).copied().unwrap_or(0);
    let shape = scale_shape(scale);
    let written = semitones(scale_root(scale)) + shape[degree_place(&shape, degree)] + raised;
    Some((degree, (key - written).div_euclid(HALF_STEPS_PER_OCTAVE), sign))
}

/// The letter a MIDI note number is written on, as a drum's step writes its note, with its octave and its sign: C major's
/// letters, the black keys as C#, Eb, F#, G# and Bb (2703 A).
pub fn key_letter(key: i64) -> Option<(char, i64, Option<AccidentalSign>)> {
    let (degree, octave, sign) = key_degree(None, key)?;
    Some((nth_letter(degree_place(&DEFAULT_SHAPE, degree)), octave, sign))
}

/// A pitch class's name in a scale: its degree's note, raised or lowered, or its plain name where no degree reaches it.
pub(crate) fn pitch_class_name(scale: Option<&ChordScale>, pitch_class: i64) -> String {
    match degree_of_pitch_class(scale, pitch_class) {
        Some((degree, sign)) => root_name(scale, degree, sign.map(AccidentalSign::word)),
        None => pitch_name(pitch_class, scale_root(scale).contains(marks::MSG_FLAT_SPELLED)),
    }
}

fn scale_chord_half_steps(scale: Option<&ChordScale>, degree: i64, places: &[i64]) -> Vec<i64> {
    let shape = scale_shape(scale);
    let length = shape.len() as i64;
    let start = (degree - 1).rem_euclid(length);
    places
        .iter()
        .map(|above| {
            let (octaves, place) =
                ((start + above).div_euclid(length), (start + above).rem_euclid(length));
            octaves * HALF_STEPS_PER_OCTAVE + shape[place as usize] - shape[start as usize]
        })
        .collect()
}

fn fixed_half_steps(symbol: Option<&str>) -> Option<&'static [i64]> {
    symbol.and_then(|symbol| lookup(FIXED_CHORDS, &symbol)).copied()
}

/// The half steps above its root of a chord's own notes, past the root: a fixed chord's, else its symbol's scale notes
/// above its degree, or above its own degree where it has one.
pub fn own_half_steps(
    scale: Option<&ChordScale>,
    degree: i64,
    symbol: Option<&str>,
    own_degree: Option<i64>,
) -> Vec<i64> {
    if let Some(half_steps) = fixed_half_steps(symbol) {
        return half_steps.to_vec();
    }
    let wanted = symbol.unwrap_or(ChordSymbol::SCALE_TRIAD);
    let places: Vec<i64> = lookup(SCALE_CHORDS, &wanted)
        .map_or(Vec::new(), |places| places.iter().copied().filter(|place| *place != 0).collect());
    scale_chord_half_steps(scale, own_degree.unwrap_or(degree), &places)
}

/// A chord's half steps with the tensions written on it added, each once.
pub(crate) fn with_tensions(mut half_steps: Vec<i64>, tensions: &[String]) -> Vec<i64> {
    for tension in tensions {
        if let Some(added) = lookup(TENSIONS, tension) {
            if !half_steps.contains(added) {
                half_steps.push(*added);
            }
        }
    }
    half_steps
}

fn first_chord_name(symbol: &str) -> String {
    let names = chord_said(symbol);
    in_title_case(names.split(',').next().unwrap_or(""))
}

/// The tensions written on a chord that its own notes do not already hold, each with its half steps above the root.
fn added_tensions(written: &[String], own: &[i64]) -> Vec<(&'static str, i64)> {
    TENSIONS
        .iter()
        .filter(|(tension, half_steps)| {
            written.iter().any(|found| found == tension) && !own.contains(half_steps)
        })
        .copied()
        .collect()
}

/// The added tensions as a chord's name shows them, or nothing where none are added.
fn shown_tensions(added: &[(&str, i64)]) -> String {
    if added.is_empty() {
        return String::new();
    }
    let tensions: Vec<&str> = added.iter().map(|(tension, _)| *tension).collect();
    named(
        marks::MSG_CHORD_TENSIONS_SHOWN,
        &[(fill::TENSIONS, tensions.join(marks::MSG_TENSION_SEPARATOR).as_str().into())],
    )
}

/// The suffix a chord's short name puts after its root, and its long name, for the symbol its notes make.
fn suffix_and_long_name(found_symbol: Option<&str>, root: &str) -> (String, String) {
    match found_symbol {
        Some(symbol) => {
            let suffix = StoredChord::from_word(symbol).map_or("", StoredChord::suffix);
            (suffix.to_string(), format!("{root} {}", first_chord_name(symbol)))
        }
        None => (marks::MSG_UNNAMED_CHORD_SUFFIX.to_string(), root.to_string()),
    }
}

pub struct ChordInWords {
    pub scale: Option<ChordScale>,
    pub degree: i64,
    pub accidental: Option<String>,
    pub kind: Option<String>,
    pub symbol: Option<String>,
    pub tensions: Vec<String>,
    pub own_degree: Option<i64>,
    /// If there is no chord symbol, a pattern's step is one note, but a progression's chord is the
    /// scale's triad.
    pub single_note: bool,
    pub doubling: Option<String>,
}

impl ChordInWords {
    /// A scale degree's chord as its scale builds it, or as the scale of a kind borrowed from builds it, with nothing
    /// written on it.
    pub fn of_degree(scale: Option<ChordScale>, degree: i64, kind: Option<&str>) -> ChordInWords {
        ChordInWords {
            scale,
            degree,
            accidental: None,
            kind: kind.map(str::to_string),
            symbol: None,
            tensions: Vec::new(),
            own_degree: None,
            single_note: false,
            doubling: None,
        }
    }

    fn is_one_note(&self) -> bool {
        self.single_note && self.symbol.is_none()
    }

    pub fn note_names(&self) -> Vec<String> {
        if self.scale.is_none() {
            return Vec::new();
        }
        if self.is_one_note() {
            return vec![self.name()];
        }
        self.spelled(self.kind.as_deref()).notes
    }

    pub fn sentences(&self) -> Vec<String> {
        let Some(scale) = &self.scale else {
            return vec![messages::MSG_CHORD_NO_SCALE_KNOWN.to_string()];
        };
        let degree = degree_text(self.degree, self.accidental.as_deref());
        let source_scale =
            borrowed(Some(scale), self.kind.as_deref()).unwrap_or_else(|| scale.clone());
        let doubled: Vec<String> = self
            .doubling
            .iter()
            .map(|doubling| {
                let doubling_text =
                    NoteDoubling::from_word(doubling).map_or("", NoteDoubling::said);
                named(messages::MSG_DOUBLED_SENTENCE, &[(fill::DOUBLED, doubling_text.into())])
            })
            .collect();
        let shown = scale_text(&source_scale);
        if self.is_one_note() {
            let mut lines = vec![named(
                messages::MSG_NOTE_SENTENCE,
                &[
                    (fill::SCALE, shown.as_str().into()),
                    (fill::DEGREE, degree.as_str().into()),
                    (fill::NAME, self.name().as_str().into()),
                ],
            )];
            lines.extend(doubled);
            return lines;
        }
        let long_name = self.spelled(self.kind.as_deref()).long_name;
        let mut lines = vec![named(
            messages::MSG_CHORD_SENTENCE,
            &[
                (fill::SCALE, shown.as_str().into()),
                (fill::DEGREE, degree.as_str().into()),
                (fill::NAME, long_name.as_str().into()),
            ],
        )];
        if self.kind.is_some() {
            lines.push(named(
                messages::MSG_CHORD_OWN_SENTENCE,
                &[
                    (fill::SCALE, scale_text(scale).as_str().into()),
                    (fill::NAME, self.spelled(None).long_name.as_str().into()),
                ],
            ));
        }
        lines
            .push(named(messages::MSG_CHORD_NOTES, &[(fill::NOTES, self.notes().as_str().into())]));
        lines.extend(doubled);
        lines
    }

    /// The chord spelled from its scale, with the scale it borrows from where a kind is given.
    fn spelled(&self, kind: Option<&str>) -> SpelledChord {
        let source_scale = borrowed(self.scale.as_ref(), kind);
        let root = root_name(source_scale.as_ref(), self.degree, self.accidental.as_deref());
        let symbol = self.symbol.as_deref();
        let own = own_half_steps(source_scale.as_ref(), self.degree, symbol, self.own_degree);
        let found_symbol = if fixed_half_steps(symbol).is_some() {
            symbol
        } else {
            FIXED_CHORDS
                .iter()
                .find(|(_, half_steps)| *half_steps == own.as_slice())
                .map(|(found, _)| *found)
        };
        let added = added_tensions(&self.tensions, &own);
        let tensions = shown_tensions(&added);
        let (suffix, long_name) = suffix_and_long_name(found_symbol, &root);
        let mut notes = vec![root.clone()];
        let half_steps = own.iter().chain(added.iter().map(|(_, half_steps)| half_steps));
        notes.extend(half_steps.map(|half_steps| spelled_note(&root, *half_steps)));
        SpelledChord {
            name: format!("{root}{suffix}{tensions}"),
            long_name: format!("{long_name} {tensions}").trim().to_string(),
            notes,
        }
    }

    pub fn name(&self) -> String {
        if self.is_one_note() {
            return root_name(
                borrowed(self.scale.as_ref(), self.kind.as_deref()).as_ref(),
                self.degree,
                self.accidental.as_deref(),
            );
        }
        self.spelled(self.kind.as_deref()).name
    }

    pub(crate) fn notes(&self) -> String {
        if self.is_one_note() {
            return self.name();
        }
        self.spelled(self.kind.as_deref()).notes.join(marks::MSG_NOTES_SEPARATOR)
    }

    /// The chord in one line after the place it stands, in the scale it is drawn from with its notes, and in the
    /// scale it stands in where it borrows another's; nothing where no scale is known or it is one note.
    pub fn summary(&self, place: &str) -> String {
        let Some(scale) = self.scale.as_ref().filter(|_| !self.is_one_note()) else {
            return String::new();
        };
        let source_scale =
            borrowed(Some(scale), self.kind.as_deref()).unwrap_or_else(|| scale.clone());
        let degree = degree_text(self.degree, self.accidental.as_deref());
        let long_name = self.spelled(self.kind.as_deref()).long_name;
        let mut text = named(
            messages::MSG_CHORD_RESTING,
            &[
                (fill::WHERE, place.into()),
                (fill::SCALE, scale_text(&source_scale).as_str().into()),
                (fill::DEGREE, degree.as_str().into()),
                (fill::NAME, long_name.as_str().into()),
                (fill::NOTES, self.notes().as_str().into()),
            ],
        );
        if self.kind.is_some() {
            let own_name = self.spelled(None).long_name;
            text.push_str(&named(
                messages::MSG_CHORD_RESTING_OWN,
                &[
                    (fill::SCALE, scale_text(scale).as_str().into()),
                    (fill::NAME, own_name.as_str().into()),
                ],
            ));
        }
        text
    }
}
