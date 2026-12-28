// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The clips that the tests of an Accompaniment's modes start from: notes and chords above a C, one after another, in the
//! key of C major.

use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::ChordQualityWords;
use llamatron_model::values::note::{Expression, Note, Spelling};
use llamatron_model::values::scale::{Scale, ScaleType};
use llamatron_model::values::tables::note::NoteName;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_synthesis::synth::note_details::NoteMarks;

use crate::clip::Clip;
use crate::generators::parts::lasting;
use crate::sound::{NoteGlide, NoteSound, Playable};

/// The octave the chords are written in; the loudness the written notes are struck at.
pub(super) const MIDDLE_OCTAVE: i64 = 4;
pub(super) const WRITTEN_LOUDNESS: i64 = 90;
/// The sixteenths of a whole note, which the clips' lengths are counted in.
pub(super) const SIXTEENTHS: i128 = 16;

/// The notes of two chords, in half steps above a C: a C major triad, and an F major triad above it.
pub(super) const C_TRIAD: &[i64] = &[0, 4, 7];
pub(super) const F_TRIAD: &[i64] = &[5, 9, 12];

/// A C in an octave.
pub(super) fn c_in(octave: i64) -> NoteSound {
    NoteSound {
        length: None,
        midi: octave * HALF_STEPS_PER_OCTAVE,
        velocity: WRITTEN_LOUDNESS,
        glide: NoteGlide::Off,
        marks: NoteMarks::default(),
        name: NoteName::C,
    }
}

fn c_major_key() -> Scale {
    let spelling = Spelling { name: NoteName::C, octave: MIDDLE_OCTAVE };
    let root = Note::new(spelling, Expression::default()).expect("C");
    Scale::new(root, ScaleType::named(ChordQualityWords::MAJOR).expect(ChordQualityWords::MAJOR))
}

/// A single note some half steps above a C, heard for a length.
fn note_above(c: NoteSound, above: i64, length: Rational) -> Playable {
    lasting(&Playable::Note(c.half_step(above).expect("in range")), length)
}

/// Notes some half steps above a C, struck together and heard for a length.
pub(super) fn chord_above(c: NoteSound, above: &[i64], length: Rational) -> Playable {
    let notes: Vec<NoteSound> =
        above.iter().map(|steps| c.half_step(*steps).expect("in range")).collect();
    lasting(&Playable::chord(notes), length)
}

/// A clip in the key of C that plays sounds one after another.
pub(super) fn clip_of(sounds: Vec<Playable>) -> Clip {
    Clip { looping: false, ..Clip::of(sounds, Some(c_major_key())) }
}

/// A sound of a clip: a chord or a single note, in half steps above a C, or a rest, and how many sixteenths it lasts; or
/// a chord that lasts the first number of sixteenths while the next sound starts after the second.
#[derive(Clone, Copy)]
pub(super) enum Written {
    Chord(&'static [i64], i128),
    ChordPast(&'static [i64], i128, i128),
    Note(i64, i128),
    Rest(i128),
}

fn sixteenths(count: i128) -> Rational {
    Rational::new(count, SIXTEENTHS)
}

impl Written {
    pub(super) fn to_playable(self) -> Playable {
        let c = c_in(MIDDLE_OCTAVE);
        match self {
            Written::Chord(above, lasts) => chord_above(c, above, sixteenths(lasts)),
            Written::ChordPast(above, lasts, place) => {
                Playable::held(chord_above(c, above, sixteenths(lasts)), sixteenths(place))
            }
            Written::Note(above, lasts) => note_above(c, above, sixteenths(lasts)),
            Written::Rest(lasts) => Playable::Rest(sixteenths(lasts)),
        }
    }
}

/// A clip in the key of C as it is written.
pub(super) fn clip_written(written: &[Written]) -> Clip {
    clip_of(written.iter().map(|sound| sound.to_playable()).collect())
}
