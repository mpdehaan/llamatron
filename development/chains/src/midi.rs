// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reading a MIDI file into a score, through llamatron's MIDI importer: each part a staff, ordered from the lowest by
//! the parts' average pitch, its keys as key signatures, its first time signature as its meter. A file with no key is
//! given the key its notes are in. MIDI has no bar lines, so the first bar is taken to start at the file's start.

use llamatron_importers::keys::{key_of_notes, key_of_signature, MusicalKey};
use llamatron_importers::reading::{read_midi, Change};
use llamatron_math::Rational;
use llamatron_names::file_format;

use crate::kern::{KeySignature, Score, ScoreNote};

/// The half steps a sharp in a key signature moves the major key's root, a fifth; a relative minor's tonic above its
/// major key's, in half steps; and the most sharps or flats a signature has.
const FIFTH: i64 = 7;
const MINOR_ABOVE_MAJOR: i64 = 9;
const HALF_STEPS_AN_OCTAVE: i64 = 12;
const MOST_ACCIDENTALS: i64 = 7;
/// The staff whose first note marks the first bar's start after a pickup, the lowest; and middle C, under which a
/// single staff's notes are its accompaniment.
const LOWEST_STAFF: usize = 0;
const MIDDLE_C: i64 = 60;
/// A file with no time signature counts quarter-note beats in bars of 4/4.
const QUARTER: i128 = 4;

/// A score read from the bytes of a MIDI file, or why the file is not one.
pub(crate) fn read_midi_score(data: &[u8]) -> Result<Score, String> {
    let contents = read_midi(data).map_err(|problem| problem.0)?;
    let mut parts: Vec<_> = contents
        .parts
        .iter()
        .filter(|part| !part.is_drums() && !part.notes.is_empty())
        .collect();
    parts.sort_by_key(|part| {
        part.notes.iter().map(|note| note.pitch).sum::<i64>() / part.notes.len() as i64
    });
    let notes: Vec<ScoreNote> = parts
        .iter()
        .enumerate()
        .flat_map(|(staff, part)| {
            part.notes.iter().map(move |note| ScoreNote {
                start: note.start,
                end: note.end,
                pitch: note.pitch,
                staff,
            })
        })
        .collect();
    let length = notes
        .iter()
        .map(|note| note.end)
        .max()
        .unwrap_or(Rational::ZERO);
    let (beat, bar) = contents.time_signatures.first().map_or(
        (Rational::new(1, QUARTER), Rational::ONE),
        |change| {
            let (upper, lower) = change.value;
            let beat = Rational::new(1, i128::from(lower));
            (beat, beat * Rational::whole(i128::from(upper)))
        },
    );
    let signatures = signatures_of(&contents.keys, &notes);
    let downbeat = downbeat_of(&notes, bar, parts.len());
    Ok(Score {
        notes,
        signatures,
        beat,
        bar,
        downbeat,
        length,
        staves: parts.len(),
    })
}

/// Where the first bar starts, since a MIDI file has no bar lines: the accompaniment comes in on a downbeat, perhaps
/// after a pickup and some bars of the melody alone, so the first bar starts a whole number of bars before it, within a
/// bar of the first note. The accompaniment is the lowest staff, or, where the file has one staff for both hands, its
/// notes under middle C.
fn downbeat_of(notes: &[ScoreNote], bar: Rational, staves: usize) -> Rational {
    let first = notes
        .iter()
        .map(|note| note.start)
        .min()
        .unwrap_or(Rational::ZERO);
    let accompaniment = notes
        .iter()
        .filter(|note| note.staff == LOWEST_STAFF)
        .filter(|note| staves > 1 || note.pitch < MIDDLE_C)
        .map(|note| note.start)
        .min()
        .unwrap_or(first);
    let bars_before = ((accompaniment - first) / bar).floor();
    accompaniment - bar * Rational::whole(bars_before)
}

/// A file's key signatures, the last where several are set at one moment; or, where it sets none, the signature of the
/// key its notes are in.
fn signatures_of(keys: &[Change<String>], notes: &[ScoreNote]) -> Vec<KeySignature> {
    let mut signatures: Vec<KeySignature> = keys
        .iter()
        .map(|change| KeySignature {
            at: change.time,
            sharps: sharps_of(&key_of_signature(&change.value)),
        })
        .collect();
    signatures.dedup_by(|later, earlier| {
        let same_time = later.at == earlier.at;
        if same_time {
            earlier.sharps = later.sharps;
        }
        same_time
    });
    if signatures.is_empty() {
        signatures.push(KeySignature {
            at: Rational::ZERO,
            sharps: sharps_of(&key_of_notes(notes)),
        });
    }
    signatures
}

/// The sharps of a key's signature, a flat counting as minus one: the count of fifths from C to its major key's tonic,
/// flats where the key is spelled with flats.
fn sharps_of(key: &MusicalKey) -> i64 {
    let is_minor = key.kind == file_format::NamedProgression::MINOR;
    let minor_shift = if is_minor { MINOR_ABOVE_MAJOR } else { 0 };
    let major_tonic = (key.root_place() - minor_shift).rem_euclid(HALF_STEPS_AN_OCTAVE);
    let fifths = (0..HALF_STEPS_AN_OCTAVE)
        .find(|fifths| (FIFTH * fifths).rem_euclid(HALF_STEPS_AN_OCTAVE) == major_tonic)
        .unwrap_or(0);
    let written_in_flats = (key.flats && fifths > 0) || fifths > MOST_ACCIDENTALS;
    if written_in_flats {
        fifths - HALF_STEPS_AN_OCTAVE
    } else {
        fifths
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One of the public-domain MIDI files the importer's tests read, kept in the repository for importing.
    const CANON: &[u8] = include_bytes!("../../../examples/midi/pachelbel_canon.mid");

    /// A MIDI file reads into staves ordered from the lowest, a key signature, its meter's beat and bar, and a first
    /// bar within one bar of its start.
    #[test]
    fn a_midi_file_reads_into_a_score() {
        let score = read_midi_score(CANON).unwrap();
        assert!(score.staves > 1);
        assert!(!score.notes.is_empty());
        assert!(!score.signatures.is_empty());
        assert!(score.downbeat < score.bar);
        let average = |staff: usize| {
            let pitches: Vec<i64> = score
                .notes
                .iter()
                .filter(|note| note.staff == staff)
                .map(|note| note.pitch)
                .collect();
            pitches.iter().sum::<i64>() / pitches.len() as i64
        };
        assert!(average(0) <= average(score.staves - 1));
    }
}
