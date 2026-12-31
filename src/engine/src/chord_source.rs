// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The chords a finished clip plays, by when each starts, for a generator that plays over chords.

use llamatron_math::Rational;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;

use crate::clip::Clip;
use crate::error::Rendered;
use crate::positions::{latest_started, notes_of};
use crate::sound::{struck_sounds, NoteSound, Playable};

/// A chord as a follower hears it: its root's MIDI number, and its notes within an octave.
pub(crate) type HeardChord = (i64, Vec<i64>);

/// A chord struck: what a follower hears of it, and when the last of its notes ends.
struct StruckChord {
    heard: HeardChord,
    end: Rational,
}

/// Half the half steps of an octave: a root is placed within this many half steps below or above another note.
const HALF_AN_OCTAVE: i64 = 6;

/// The note of a pitch class nearest another note, within half an octave below or above it.
pub(crate) fn nearest(pitch_class: i64, near: i64) -> i64 {
    let up = (pitch_class - near).rem_euclid(HALF_STEPS_PER_OCTAVE);
    if up >= HALF_AN_OCTAVE {
        near + up - HALF_STEPS_PER_OCTAVE
    } else {
        near + up
    }
}

/// The pitch classes of notes, sorted, each once.
pub(crate) fn pitch_classes(notes: &[NoteSound]) -> Vec<i64> {
    let mut classes: Vec<i64> =
        notes.iter().map(|note| note.midi.rem_euclid(HALF_STEPS_PER_OCTAVE)).collect();
    classes.sort();
    classes.dedup();
    classes
}

pub(crate) struct ChordSource {
    chords: Vec<(Rational, StruckChord)>,
}

impl ChordSource {
    /// The chords a clip starts, each note or chord a chord of its first note and its notes, the first at each time kept.
    pub(crate) fn of(clip: &Clip) -> Rendered<ChordSource> {
        let sounds = clip.resolved_sounds()?;
        let end = clip.total_length()?;
        let mut chords: Vec<(Rational, StruckChord)> = Vec::new();
        for (time, sound) in struck_sounds(&sounds, end) {
            chords.push((time, StruckChord { heard: chord_of(sound), end: time + sound.place() }));
        }
        chords.sort_by_key(|(time, _)| *time);
        Ok(ChordSource { chords })
    }

    /// Every chord, a note alone among them, in the order they are struck.
    pub(crate) fn chords(&self) -> impl Iterator<Item = &HeardChord> {
        self.chords.iter().map(|(_, chord)| &chord.heard)
    }

    /// The chord most recently started at or before a time, or None before the first; a chord goes on through the rests after it.
    pub(crate) fn chord_at(&self, time: Rational) -> Option<&HeardChord> {
        latest_started(&self.chords, time).map(|chord| &chord.heard)
    }

    /// The chord struck last before a wait after a time is over, where its own notes sound after that time.
    pub(crate) fn sounding_at(&self, time: Rational, wait: Rational) -> Option<&HeardChord> {
        let chord = latest_started(&self.chords, time + wait)?;
        (time < chord.end).then_some(&chord.heard)
    }

    /// The first chord that starts after a time, with when it starts, or None where no chord starts later.
    pub(crate) fn chord_after(&self, time: Rational) -> Option<(Rational, &HeardChord)> {
        let started = self.chords.partition_point(|(start, _)| *start <= time);
        self.chords.get(started).map(|(start, chord)| (*start, &chord.heard))
    }
}

fn chord_of(sound: &Playable) -> HeardChord {
    let notes = notes_of(sound);
    (notes.first().map_or(0, |note| note.midi), pitch_classes(&notes))
}
