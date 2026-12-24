// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a piano roll shows behind its pattern's notes: the chords that sound under the pattern, and the notes of another
//! pattern compared with it, on the shown pattern's rows and in its steps.

use std::ops::Range;

use llamatron_math::Rational;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;

use crate::objects::pattern::chord_spans::SoundingChord;
use crate::objects::pattern::roll::Roll;
use crate::objects::pattern::roll_notes::RollNote;

/// A note of a pattern compared with the one shown: its row, and where it starts and ends in the shown pattern's steps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoteBehind {
    pitch: i64,
    span: Range<Rational>,
}

/// The chords under a pattern, in the order they sound, and the notes of the pattern compared with it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RollBackdrop {
    chords: Vec<SoundingChord>,
    notes: Vec<NoteBehind>,
}

/// A backdrop with nothing in it, which a roll nothing is given shows.
pub(super) static EMPTY_BACKDROP: RollBackdrop =
    RollBackdrop { chords: Vec::new(), notes: Vec::new() };

impl RollBackdrop {
    pub fn new(chords: Vec<SoundingChord>, notes: Vec<NoteBehind>) -> RollBackdrop {
        RollBackdrop { chords, notes }
    }

    /// The chords under the pattern, in the order they sound.
    pub fn chords(&self) -> &[SoundingChord] {
        &self.chords
    }

    /// The chord that sounds under a step.
    pub fn chord_at(&self, step: usize) -> Option<&SoundingChord> {
        self.chords.iter().find(|chord| chord.steps().contains(&step))
    }

    /// The chord whose name is over a step: where one comes in late in a bar with its name at the bar's start, that one.
    pub(super) fn chord_named_at(&self, step: usize) -> Option<&SoundingChord> {
        self.chords.iter().rfind(|chord| chord.named_steps().contains(&step))
    }

    /// The half steps above C of every note of its chords, each once.
    pub(super) fn chord_notes(&self) -> Vec<i64> {
        let is_note = |note: &i64| self.chords.iter().any(|chord| chord.has_note(*note));
        (0..HALF_STEPS_PER_OCTAVE).filter(is_note).collect()
    }

    /// The rows of the notes compared.
    pub(super) fn compared_pitches(&self) -> impl Iterator<Item = i64> + '_ {
        self.notes.iter().map(|note| note.pitch)
    }

    /// The parts of the notes compared on a row that none of the row's own notes covers.
    pub(super) fn uncovered(&self, pitch: i64, covering: &[&RollNote]) -> Vec<Range<Rational>> {
        let on_row = self.notes.iter().filter(|note| note.pitch == pitch);
        on_row.flat_map(|note| parts_around(&note.span, covering)).collect()
    }
}

/// The parts of a span that leave out each of some notes, given in the order they start.
fn parts_around(span: &Range<Rational>, covering: &[&RollNote]) -> Vec<Range<Rational>> {
    let mut parts = Vec::new();
    let mut start = span.start;
    for note in covering {
        let covered = Rational::whole(note.first_step() as i128)..note.end();
        if covered.end <= start || covered.start >= span.end {
            continue;
        }
        if covered.start > start {
            parts.push(start..covered.start);
        }
        start = covered.end;
    }
    if start < span.end {
        parts.push(start..span.end);
    }
    parts
}

impl NoteBehind {
    /// The notes of a pattern on the rows and in the steps of another's roll, each at the pitch and the time it sounds
    /// at, or by its degree where either pattern plays in no scale; none past the shown pattern's last step.
    pub fn compared(shown: &Roll<'_>, behind: &Roll<'_>) -> Vec<NoteBehind> {
        let pace = behind.context.step_size / shown.context.step_size;
        let last = Rational::whole(shown.pattern.step_count());
        let placed = |note: &RollNote| {
            let start = Rational::whole(note.first_step() as i128) * pace;
            let end = (note.end() * pace).min(last);
            let pitch = shown.pitch_of_other(behind, note.pitch())?;
            (start < end).then_some(NoteBehind { pitch, span: start..end })
        };
        behind.notes().filter_map(placed).collect()
    }
}
