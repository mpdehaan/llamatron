// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the Pitch Shifter follows on an instrument: the notes held, the newest of which the grains follow, and the
//! scale the playing clip is in, from which Pitch in steps and the Chord's notes are worked out. On a mixer it hears
//! neither, and Pitch counts half steps with no chord.

use llamatron_names::midi::MIDDLE_C;

use crate::instrument::clip_scale::ClipScale;

/// How many held notes are kept; past it, the oldest is let go.
pub(super) const MOST_HELD: usize = 16;
/// The scale followed before a clip tells its own: C major.
const MAJOR_SHAPE: [i64; 7] = [0, 2, 4, 5, 7, 9, 11];
/// The most notes a chord stacks above the shifted note, and the steps of the scale each stands above it.
pub(super) const MOST_CHORD_NOTES: usize = 3;
const THIRD_STEPS: i64 = 2;
const FIFTH_STEPS: i64 = 4;
const SEVENTH_STEPS: i64 = 6;

/// The chord stacked above the shifted note: none, its 3rd, its 5th, both, or its 3rd, 5th and 7th, each in the scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Chord {
    Off,
    Third,
    Fifth,
    ThirdAndFifth,
    Seventh,
}

impl Chord {
    /// The steps of the scale its notes stand above the shifted note.
    fn steps(self) -> &'static [i64] {
        match self {
            Chord::Off => &[],
            Chord::Third => &[THIRD_STEPS],
            Chord::Fifth => &[FIFTH_STEPS],
            Chord::ThirdAndFifth => &[THIRD_STEPS, FIFTH_STEPS],
            Chord::Seventh => &[THIRD_STEPS, FIFTH_STEPS, SEVENTH_STEPS],
        }
    }
}

/// How far Pitch moves a note: some steps of the clip's scale, or some half steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Shift {
    Steps(i64),
    Semitones(i64),
}

/// A note shifted and the chord stacked above it, in MIDI note numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ShiftedNotes {
    pub(super) shifted: i64,
    pub(super) chord: [i64; MOST_CHORD_NOTES],
    pub(super) chord_count: usize,
}

impl ShiftedNotes {
    /// The shifted note, then each note of its chord.
    pub(super) fn all(&self) -> impl Iterator<Item = i64> + '_ {
        std::iter::once(self.shifted).chain(self.chord[..self.chord_count].iter().copied())
    }
}

/// The held notes, the newest struck, and the clip's scale.
#[derive(Clone, Debug)]
pub(super) struct Following {
    held: [i64; MOST_HELD],
    held_count: usize,
    newest: Option<i64>,
    scale: ClipScale,
    hears_notes: bool,
}

impl Default for Following {
    fn default() -> Following {
        Following {
            held: [0; MOST_HELD],
            held_count: 0,
            newest: None,
            scale: ClipScale::new(0, &MAJOR_SHAPE),
            hears_notes: false,
        }
    }
}

impl Following {
    /// Follow an instrument's notes and scale, as an effect in an instrument's slot does.
    pub(super) fn hear_notes(&mut self) {
        self.hears_notes = true;
    }

    /// Whether it follows notes and a scale, as on an instrument, or neither, as on a mixer.
    pub(super) fn hears_notes(&self) -> bool {
        self.hears_notes
    }

    pub(super) fn note_on(&mut self, pitch: i64) {
        self.note_off(pitch);
        if self.held_count == MOST_HELD {
            self.held.copy_within(1.., 0);
            self.held_count -= 1;
        }
        self.held[self.held_count] = pitch;
        self.held_count += 1;
        self.newest = Some(pitch);
    }

    pub(super) fn note_off(&mut self, pitch: i64) {
        let Some(place) = self.held().iter().position(|held| *held == pitch) else {
            return;
        };
        self.held.copy_within(place + 1..self.held_count, place);
        self.held_count -= 1;
    }

    /// Every note let go; the newest is still followed, so that what rings on keeps its pitch.
    pub(super) fn notes_off(&mut self) {
        self.held_count = 0;
    }

    pub(super) fn set_scale(&mut self, scale: ClipScale) {
        self.scale = scale;
    }

    pub(super) fn held(&self) -> &[i64] {
        &self.held[..self.held_count]
    }

    /// The note the grains follow: the newest struck, or middle C on the scale's root before any note.
    pub(super) fn followed(&self) -> i64 {
        self.newest.unwrap_or(MIDDLE_C)
    }

    /// Whether a note has been struck to follow.
    pub(super) fn has_followed(&self) -> bool {
        self.newest.is_some()
    }

    /// A note shifted and the chord above it: on a mixer, by half steps alone and with no chord.
    pub(super) fn shifted(&self, note: i64, shift: Shift, chord: Chord) -> ShiftedNotes {
        let shifted = match shift {
            Shift::Steps(steps) if self.hears_notes => self.scale.stepped(note, steps),
            Shift::Steps(_) => note,
            Shift::Semitones(semitones) => note + semitones,
        };
        let mut notes = ShiftedNotes {
            shifted,
            chord: [shifted; MOST_CHORD_NOTES],
            chord_count: 0,
        };
        if !self.hears_notes {
            return notes;
        }
        for steps in chord.steps() {
            notes.chord[notes.chord_count] = self.scale.stepped(shifted, *steps);
            notes.chord_count += 1;
        }
        notes
    }
}
