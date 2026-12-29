// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sounds of a clip as parts a generator reshapes one by one: where each starts,
//! how long its place is and how long it is heard. A generator that delivers a tune, or plays a part as a musician would,
//! changes how long a note is heard inside its place and how loud it is, and leaves where it starts alone.

use llamatron_math::Rational;
use llamatron_midi::{MAX_VELOCITY, MIN_VELOCITY};
use llamatron_synthesis::synth::note_details::NoteMarks;

use crate::clip_loudness::with_velocity;
use crate::sound::{NoteSound, Playable};

#[derive(Clone, Debug)]
pub struct ClipEvent {
    pub start: Rational,
    pub(crate) place: Rational,
    pub(crate) heard: Rational,
    pub(crate) sound: Playable,
}

impl ClipEvent {
    fn of(start: Rational, sound: &Playable) -> ClipEvent {
        let place = sound.place();
        let sound = match sound {
            Playable::Held { sound, .. } => sound.as_ref().clone(),
            other => other.clone(),
        };
        let heard = sound.length().unwrap_or(place);
        ClipEvent { start, place, heard, sound }
    }

    /// A note or chord struck at a time, heard for its own length, in a place that lasts until the next part starts.
    pub(crate) fn struck(start: Rational, place: Rational, sound: Playable) -> ClipEvent {
        let heard = sound.length().unwrap_or(place);
        ClipEvent { start, place, heard, sound }
    }

    /// A rest that fills a place.
    pub(crate) fn rest(start: Rational, place: Rational) -> ClipEvent {
        ClipEvent { start, place, heard: place, sound: Playable::Rest(place) }
    }

    /// The part struck a number of times, evenly over the time it is heard within its place, the last strike filling what
    /// is left of the place and sounding on for what is left of the note.
    pub(crate) fn struck_again(&self, count: i128) -> Vec<ClipEvent> {
        let spacing = self.heard.min(self.place) / Rational::whole(count);
        let before = |strike: i128| spacing * Rational::whole(strike);
        let strike_at = |strike: i128| ClipEvent {
            start: self.start + before(strike),
            place: spacing,
            heard: spacing,
            sound: self.sound.clone(),
        };
        let mut strikes: Vec<ClipEvent> = (0..count).map(strike_at).collect();
        if let Some(last) = strikes.last_mut() {
            last.place = self.place - before(count - 1);
            last.heard = self.heard - before(count - 1);
        }
        strikes
    }

    /// Whether the sound is a note or a chord, which a generator reshapes; a rest and a phrase are left as they are.
    pub fn is_note(&self) -> bool {
        matches!(self.sound, Playable::Note(_) | Playable::Chord { .. })
    }

    pub fn notes(&self) -> Vec<NoteSound> {
        crate::positions::notes_of(&self.sound)
    }

    /// The highest pitch that sounds.
    pub(crate) fn pitch(&self) -> i64 {
        self.notes().iter().map(|note| note.midi).max().unwrap_or(-1)
    }

    /// How loud the sound is, the loudest of a chord's notes, or None for a sound with no note.
    pub(crate) fn loudness(&self) -> Option<i64> {
        self.notes().iter().map(|note| note.velocity).max()
    }

    /// The lowest pitch that sounds, or None for a sound with no pitch.
    pub(crate) fn lowest(&self) -> Option<i64> {
        self.notes().iter().map(|note| note.midi).min()
    }

    /// Make the sound a rest as long as its place.
    pub(crate) fn silence(&mut self) {
        self.sound = Playable::Rest(self.place);
        self.heard = self.place;
    }

    /// Move every note of the sound some half steps, or leave it where any note would pass out of the MIDI range.
    pub(crate) fn moved_by(&mut self, half_steps: i64) {
        let moved: Option<Vec<NoteSound>> =
            self.notes().iter().map(|note| note.half_step(half_steps)).collect();
        match (&self.sound, moved) {
            (Playable::Chord { .. }, Some(notes)) => self.sound = Playable::chord(notes),
            (Playable::Note(_), Some(notes)) => self.sound = Playable::Note(notes[0]),
            _ => {}
        }
    }

    /// Make the sound louder or softer by steps of velocity, held to what MIDI allows.
    pub(crate) fn louder_by(&mut self, steps: i64) {
        self.sound = match &self.sound {
            Playable::Chord { notes, .. } => {
                Playable::chord(notes.iter().map(|note| louder(note, steps)).collect())
            }
            Playable::Note(note) => Playable::Note(louder(note, steps)),
            other => other.clone(),
        };
    }

    /// Make the sound play at a percentage of its loudness, held to what MIDI allows.
    pub(crate) fn scale_velocity(&mut self, percent: Rational) {
        self.sound = with_velocity(&self.sound, percent);
    }

    /// Mark every note of the sound accented.
    pub(crate) fn accent(&mut self) {
        let accented = NoteMarks { accent: true, ..NoteMarks::default() };
        self.sound = self.sound.clone().marked(accented);
    }

    /// The sounds that take this one's place: itself as heard, held where it outlasts its place and followed by a rest where
    /// it stops short.
    pub(crate) fn sounds(&self) -> Vec<Playable> {
        if !self.is_note() {
            if matches!(self.sound, Playable::Rest(_) | Playable::Phrase { .. }) {
                return vec![self.sound.with_length(Some(self.place))];
            }
            if self.heard == self.place {
                return vec![self.sound.clone()];
            }
            return vec![Playable::held(self.sound.clone(), self.place)];
        }
        let played = lasting(&self.sound, self.heard);
        if self.heard == self.place {
            return vec![played];
        }
        if self.heard > self.place {
            return vec![Playable::held(played, self.place)];
        }
        vec![played, Playable::Rest(self.place - self.heard)]
    }
}

/// Each sound of a clip as a part, with the time it starts at from the clip's start.
pub fn parts_of(sounds: &[Playable]) -> Vec<ClipEvent> {
    let mut parts = Vec::new();
    let mut now = Rational::ZERO;
    for sound in sounds {
        parts.push(ClipEvent::of(now, sound));
        now = now + sound.place();
    }
    parts
}

/// A note or chord heard for a time, every note of a chord that long.
pub(crate) fn lasting(sound: &Playable, heard: Rational) -> Playable {
    match sound {
        Playable::Chord { notes, .. } => Playable::chord(
            notes.iter().map(|note| NoteSound { length: Some(heard), ..*note }).collect(),
        ),
        other => other.with_length(Some(heard)),
    }
}

/// A note louder or softer by steps of velocity, within what MIDI allows.
pub(crate) fn louder(note: &NoteSound, steps: i64) -> NoteSound {
    NoteSound { velocity: (note.velocity + steps).clamp(MIN_VELOCITY, MAX_VELOCITY), ..*note }
}
