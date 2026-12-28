// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The chords a finished clip plays, by when each starts, which a Follow Chords reads from the track it follows.

use llamatron_math::Rational;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_synthesis::synth::note_details::NoteMarks;

use crate::clip::Clip;
use crate::error::Rendered;
use crate::generators::parts::{parts_of, ClipEvent};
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
    /// The first note the followed clip strikes, the lowest of its first chord: what a follower with no notes of its
    /// own holds over its length, so that it plays its figure over these chords (3545 A).
    first_note: Option<NoteSound>,
}

impl ChordSource {
    /// The chords a clip starts, each note or chord a chord of its first note and its notes, the first at each time kept.
    pub(crate) fn of(clip: &Clip) -> Rendered<ChordSource> {
        let sounds = clip.resolved_sounds()?;
        let end = clip.total_length()?;
        let mut chords: Vec<(Rational, StruckChord)> = Vec::new();
        let mut first_note = None;
        for (time, sound) in struck_sounds(&sounds, end) {
            first_note = first_note.or_else(|| lowest_note(sound));
            chords.push((time, StruckChord { heard: chord_of(sound), end: time + sound.place() }));
        }
        chords.sort_by_key(|(time, _)| *time);
        Ok(ChordSource { chords, first_note })
    }

    /// Whether the clip strikes two or more different notes together anywhere, octaves of one note being one.
    pub(crate) fn has_a_chord(&self) -> bool {
        self.chords.iter().any(|(_, chord)| chord.heard.1.len() > 1)
    }

    /// A follower's clip as an Accompaniment plays it over these chords: one with notes of its own as it is; one with
    /// none holding the followed clip's first note over its whole length, which the Accompaniment then cuts at each
    /// chord as it cuts a written note (3545 A). It takes none of that note's marks, which are the followed clip's.
    pub(crate) fn filling(&self, clip: &Clip) -> Rendered<Clip> {
        let sounds = clip.resolved_sounds()?;
        let has_notes = parts_of(&sounds).iter().any(ClipEvent::is_note);
        let Some(first) = self.first_note().filter(|_| !has_notes) else {
            return Ok(Clip { sounds, ..clip.clone() });
        };
        let held = NoteSound { length: Some(clip.total_length()?), ..first };
        Ok(Clip { sounds: vec![Playable::Note(held)], ..clip.clone() })
    }

    /// The first note the followed clip strikes, with none of its marks; None where it strikes none.
    pub(crate) fn first_note(&self) -> Option<NoteSound> {
        self.first_note.map(|note| NoteSound { marks: NoteMarks::default(), ..note })
    }

    /// Whether a chord is struck at a time.
    pub(crate) fn is_struck_at(&self, time: Rational) -> bool {
        self.chords.iter().any(|(start, _)| *start == time)
    }

    /// The chord most recently started at or before a time, or None before the first; a chord goes on through the rests after it.
    pub(crate) fn chord_at(&self, time: Rational) -> Option<&HeardChord> {
        latest_started(&self.chords, time).map(|chord| &chord.heard)
    }

    /// Whether a chord struck at a time or before it still sounds after it, as long as its own notes last.
    fn sounds_past(&self, time: Rational) -> bool {
        self.chords.iter().any(|(start, chord)| *start <= time && time < chord.end)
    }

    /// The spans between two times in which a chord sounds, as long as its own notes last; chords that follow one
    /// another with no gap are one span.
    pub(crate) fn sounding_between(
        &self,
        start: Rational,
        end: Rational,
    ) -> Vec<(Rational, Rational)> {
        let mut spans: Vec<(Rational, Rational)> = Vec::new();
        for (struck, chord) in &self.chords {
            let (from, until) = ((*struck).max(start), chord.end.min(end));
            match spans.last_mut() {
                _ if from >= until => {}
                Some((_, last)) if from <= *last => *last = until.max(*last),
                _ => spans.push((from, until)),
            }
        }
        spans
    }

    /// The first chord struck after a time and a wait, where nothing sounds at the time and no chord comes in during the
    /// wait; None where one does or none is struck later.
    pub(crate) fn chord_after_silence(
        &self,
        time: Rational,
        wait: Rational,
    ) -> Option<&HeardChord> {
        let (struck, chord) = self.chord_after(time)?;
        (struck > time + wait && !self.sounds_past(time)).then_some(chord)
    }

    /// The first chord that starts after a time, with when it starts, or None where no chord starts later.
    pub(crate) fn chord_after(&self, time: Rational) -> Option<(Rational, &HeardChord)> {
        let started = self.chords.partition_point(|(start, _)| *start <= time);
        self.chords.get(started).map(|(start, chord)| (*start, &chord.heard))
    }
}

/// The lowest note of a note or a chord struck; none for anything else.
fn lowest_note(sound: &Playable) -> Option<NoteSound> {
    notes_of(sound).into_iter().min_by_key(|note| note.midi)
}

fn chord_of(sound: &Playable) -> HeardChord {
    let notes = notes_of(sound);
    (notes.first().map_or(0, |note| note.midi), pitch_classes(&notes))
}
