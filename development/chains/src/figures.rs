// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A score's figures: each note of its melody, the highest note of its top staff at each moment, as the Roman numeral of
//! the chord sounding on its beat, its degree of the key, its half steps above the chord's root, its length and the step
//! of the bar it starts on, both in sixteenths. Each key signature's stretch is heard in the key its notes are in, the
//! major or minor scale that the signature writes.

use llamatron_importers::keys::{degree_of, key_of_notes, key_of_signature, Heard, MusicalKey};
use llamatron_math::Rational;
use llamatron_model::values::tables::note::{FLAT_NAMES, SHARP_NAMES};
use llamatron_tracker::music::chord_text::ChordScale;
use llamatron_tracker::music::heard_chords::{beat_chords, BeatChord, SoundingNote};

use crate::kern::{Score, ScoreNote};
use crate::names;

/// The sixteenths in a whole note, the unit of a figure's length and step.
const SIXTEENTHS_A_WHOLE: i128 = 16;
/// What a melody note's chord is written as where no chord is heard on its beat or any before it.
const NO_CHORD: &str = "N";
/// The half steps a sharp in a key signature moves the major key's root, a fifth.
const FIFTH: i64 = 7;
const HALF_STEPS_AN_OCTAVE: i64 = 12;
/// A relative minor's tonic in fifths from its major key's tonic: three fifths up, A from C.
const MINOR_FROM_MAJOR: i64 = 3;
/// What follows a tonic's name to make a major key's name for the importer: nothing.
const MAJOR_MARK: &str = "";
/// The staff whose last note is the bass a stretch ends on.
const LOWEST_STAFF: usize = 0;

/// A stretch of the score under one key signature, and the key its notes are heard in.
#[derive(Clone, Debug)]
pub(crate) struct KeyStretch {
    pub(crate) from: Rational,
    pub(crate) to: Rational,
    pub(crate) key: MusicalKey,
}

/// One melody note as a figure: its chord's Roman numeral, its degree of the key, its half steps above the chord's root
/// (None where no chord is heard), its length and the step of the bar it starts on, in sixteenths, and its bar, counted
/// from 1 at the first bar line, which only the printed list of figures shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Figure {
    pub(crate) chord: String,
    pub(crate) key_degree: String,
    pub(crate) chord_steps: Option<i64>,
    pub(crate) length: Rational,
    pub(crate) step: Rational,
    pub(crate) bar: i128,
}

/// A score's figures, in order, with the keys they were heard in.
#[derive(Clone, Debug)]
pub(crate) struct Figures {
    pub(crate) keys: Vec<KeyStretch>,
    pub(crate) figures: Vec<Figure>,
}

impl Heard for ScoreNote {
    fn start(&self) -> Rational {
        self.start
    }
    fn end(&self) -> Rational {
        self.end
    }
    fn pitch(&self) -> i64 {
        self.pitch
    }
}

/// A score's figures: the keys of its stretches, the chords of their beats, and its melody's notes against both.
pub(crate) fn figures_of(score: &Score) -> Figures {
    let keys = key_stretches(score);
    let chords: Vec<BeatChord> = keys
        .iter()
        .flat_map(|stretch| chords_of(score, stretch))
        .collect();
    let figures = melody_of(score)
        .iter()
        .map(|note| figure_of(note, score, &keys, &chords))
        .collect();
    Figures { keys, figures }
}

/// Each key signature's stretch and its key: the signature's major key, or its relative minor where the stretch ends
/// with the minor key's tonic in the bass, as a piece's sections end on their tonic; and where it ends on neither, the
/// one of the two that its notes' lengths fit best.
pub(crate) fn key_stretches(score: &Score) -> Vec<KeyStretch> {
    let signatures = &score.signatures;
    let mut stretches = Vec::new();
    for (place, signature) in signatures.iter().enumerate() {
        let to = signatures
            .get(place + 1)
            .map_or(score.length, |next| next.at);
        let notes: Vec<ScoreNote> = score
            .notes
            .iter()
            .filter(|note| note.start >= signature.at && note.start < to)
            .cloned()
            .collect();
        let key = key_of_stretch(&notes, signature.sharps);
        stretches.push(KeyStretch {
            from: signature.at,
            to,
            key,
        });
    }
    stretches
}

fn key_of_stretch(notes: &[ScoreNote], sharps: i64) -> MusicalKey {
    let major = key_with(sharps, MAJOR_MARK);
    let minor = key_with(sharps + MINOR_FROM_MAJOR, names::MINOR_MARK);
    let last_bass = notes
        .iter()
        .filter(|note| note.staff == LOWEST_STAFF)
        .max_by(|first, second| {
            first
                .start
                .cmp(&second.start)
                .then(second.pitch.cmp(&first.pitch))
        })
        .map(|note| note.pitch.rem_euclid(HALF_STEPS_AN_OCTAVE));
    if last_bass == Some(major.root_place()) {
        return major;
    }
    if last_bass == Some(minor.root_place()) {
        return minor;
    }
    let heard = key_of_notes(notes);
    if heard.places() == major.places() {
        heard
    } else {
        major
    }
}

/// The key whose tonic is a number of fifths above C, a flat counting as a fifth below, major or minor by its mark.
fn key_with(fifths: i64, mark: &str) -> MusicalKey {
    let root = (FIFTH * fifths).rem_euclid(HALF_STEPS_AN_OCTAVE) as usize;
    let names = if fifths < 0 { FLAT_NAMES } else { SHARP_NAMES };
    key_of_signature(&format!("{}{mark}", names[root]))
}

/// The chord on each beat of a stretch, as the Roman numerals of its key, at their times in the score; the beats are
/// counted from the first bar line, so that a pickup does not move them. Each note is heard to the end of its beat at
/// least, as a piano's pedal holds a broken chord's quick notes through the beat they are played in.
fn chords_of(score: &Score, stretch: &KeyStretch) -> Vec<BeatChord> {
    let origin = score.beat_at_or_before(stretch.from);
    let sounding: Vec<SoundingNote> = score
        .notes
        .iter()
        .filter(|note| note.start >= stretch.from && note.start < stretch.to)
        .map(|note| SoundingNote {
            start: note.start - origin,
            end: note
                .end
                .max(score.beat_at_or_before(note.start) + score.beat)
                - origin,
            pitch: note.pitch,
            drum: false,
        })
        .collect();
    let scale = ChordScale::new(&stretch.key.root, &stretch.key.kind);
    let mut chords = beat_chords(&sounding, stretch.to - origin, score.beat, scale.as_ref());
    for chord in &mut chords {
        chord.start = chord.start + origin;
    }
    chords
}

/// The melody: at each moment a note of the top staff starts, the highest that starts then.
fn melody_of(score: &Score) -> Vec<ScoreNote> {
    let mut top = score.top_staff_notes();
    top.sort_by(|first, second| {
        first
            .start
            .cmp(&second.start)
            .then(second.pitch.cmp(&first.pitch))
    });
    let mut melody: Vec<ScoreNote> = Vec::new();
    for note in top {
        if melody.last().is_some_and(|last| last.start == note.start) {
            continue;
        }
        melody.push(note.clone());
    }
    melody
}

/// A melody note's figure: the numeral of the last chord heard at or before it, and its degree of its stretch's key.
fn figure_of(note: &ScoreNote, score: &Score, keys: &[KeyStretch], chords: &[BeatChord]) -> Figure {
    let chord = chords
        .iter()
        .take_while(|chord| chord.start <= note.start)
        .last()
        .filter(|chord| !chord.numeral.is_empty());
    let key_degree = keys
        .iter()
        .find(|stretch| note.start >= stretch.from && note.start < stretch.to)
        .and_then(|stretch| degree_of(note.pitch, &stretch.key))
        .map(|(degree, accidental, _)| format!("{}{degree}", accidental.unwrap_or_default()))
        .unwrap_or_default();
    let sixteenths = Rational::whole(SIXTEENTHS_A_WHOLE);
    let from_downbeat = note.start - score.downbeat;
    let into_bar = from_downbeat - score.bar * Rational::whole((from_downbeat / score.bar).floor());
    Figure {
        chord: chord.map_or(NO_CHORD.to_string(), |chord| chord.numeral.clone()),
        key_degree,
        chord_steps: chord.map(|chord| (note.pitch - chord.root).rem_euclid(HALF_STEPS_AN_OCTAVE)),
        length: (note.end - note.start) * sixteenths,
        step: into_bar * sixteenths,
        bar: (from_downbeat / score.bar).floor() + 1,
    }
}
