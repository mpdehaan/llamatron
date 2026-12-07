// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The chords a finished clip plays, by when each starts, which a Follow Chords reads from the track it follows.

use llamatron_math::Rational;
use llamatron_model::values::scale::Scale;
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;

use crate::clip::Clip;
use crate::error::Rendered;
use crate::sound::Sound;
use crate::timing::degree_note;

/// A chord as a follower hears it: its root's MIDI number, and its notes within an octave.
pub type HeardChord = (i64, Vec<i64>);

/// Half the half steps of an octave: a root is placed within this many half steps below or above another note.
const HALF_AN_OCTAVE: i64 = 6;

/// The note of a pitch class nearest another note, within half an octave below or above it.
pub fn nearest(pitch_class: i64, near: i64) -> i64 {
    let up = (pitch_class - near).rem_euclid(HALF_STEPS_PER_OCTAVE);
    if up >= HALF_AN_OCTAVE {
        near + up - HALF_STEPS_PER_OCTAVE
    } else {
        near + up
    }
}

pub struct ChordSource {
    chords: Vec<(Rational, HeardChord)>,
}

impl ChordSource {
    /// The chords a clip starts, each note or chord a chord of its first note and its notes, the first at each time kept.
    pub fn of(clip: &Clip) -> Rendered<ChordSource> {
        let sounds = clip.resolved_sounds()?;
        let end = clip.total_length()?;
        let mut chords: Vec<(Rational, HeardChord)> = Vec::new();
        let mut start = Rational::ZERO;
        for sound in &sounds {
            place_chord(sound, start, end, clip.scale.as_ref(), &mut chords)?;
            start = start + sound.place();
        }
        chords.sort_by_key(|(time, _)| *time);
        Ok(ChordSource { chords })
    }

    /// The chord most recently started at or before a time, or None before the first; a chord goes on through the rests after it.
    pub fn chord_at(&self, time: Rational) -> Option<&HeardChord> {
        let started = self.chords.partition_point(|(start, _)| *start <= time);
        (started > 0).then(|| &self.chords[started - 1].1)
    }

    /// The first chord that starts after a time, with when it starts, or None where no chord starts later.
    pub fn chord_after(&self, time: Rational) -> Option<(Rational, &HeardChord)> {
        let started = self.chords.partition_point(|(start, _)| *start <= time);
        self.chords
            .get(started)
            .map(|(start, chord)| (*start, chord))
    }
}

fn place_chord(
    sound: &Sound,
    start: Rational,
    end: Rational,
    scale: Option<&Scale>,
    chords: &mut Vec<(Rational, HeardChord)>,
) -> Rendered<()> {
    match sound {
        Sound::Held { sound, .. } => place_chord(sound, start, end, scale, chords),
        Sound::Phrase { parts, .. } => {
            let mut start = start;
            for part in parts {
                place_chord(part, start, end, scale, chords)?;
                start = start + part.place();
            }
            Ok(())
        }
        Sound::Rest(_) => Ok(()),
        other => {
            if start < end && !chords.iter().any(|(time, _)| *time == start) {
                chords.push((start, chord_of(other, scale)?));
            }
            Ok(())
        }
    }
}

fn chord_of(sound: &Sound, scale: Option<&Scale>) -> Rendered<HeardChord> {
    let numbers: Vec<i64> = match sound {
        Sound::Note(note) => vec![note.midi],
        Sound::Chord { notes, .. } => notes.iter().map(|note| note.midi).collect(),
        Sound::Degree { .. } => {
            degree_note(sound, scale)?.map_or(Vec::new(), |note| vec![note.midi])
        }
        _ => Vec::new(),
    };
    let mut within: Vec<i64> = numbers
        .iter()
        .map(|number| number.rem_euclid(HALF_STEPS_PER_OCTAVE))
        .collect();
    within.sort();
    within.dedup();
    Ok((numbers.first().copied().unwrap_or(0), within))
}
