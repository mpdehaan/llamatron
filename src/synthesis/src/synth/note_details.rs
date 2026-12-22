// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a note carries to a built-in synth beside its pitch and its velocity: the line of Words it says, and its marks,
//! whether it is accented and whether it glides, with what the Mod Matrix reads of those. No MIDI message carries any
//! of it.

use crate::dsp::smoother::TwoPoleSmoother;
use crate::synth::oscillators::speech::SaidLine;

/// What a mark reads as where a note has it, and where it does not.
const MARKED: f64 = 1.0;
const UNMARKED: f64 = 0.0;
/// How long a mark takes to move from one note's to the next's where the next takes over a voice that still sounds, in
/// seconds: as fast as the Acid Gate's accented attack, and long enough not to click.
const MOVE_SECONDS: f64 = 0.001;

/// A note's marks: whether its step, its hit or a generator accents it, and whether its step glides, whatever its
/// synth's own Glide.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct NoteMarks {
    pub accent: bool,
    pub glide: bool,
}

impl NoteMarks {
    /// These marks with another's added.
    pub fn with(self, added: NoteMarks) -> NoteMarks {
        NoteMarks { accent: self.accent || added.accent, glide: self.glide || added.glide }
    }
}

/// What a note carries to a built-in synth: the line of Words a pass of a pattern starts, on the note that says it,
/// which only a speech synth hears, and the note's marks. Ordered by its line first, so that at one moment a note that
/// steers a speech synth comes before the note that says a line, whatever their marks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct NoteDetails {
    pub words_line: Option<SaidLine>,
    pub marks: NoteMarks,
}

impl From<NoteMarks> for NoteDetails {
    /// What a note that says no line carries.
    fn from(marks: NoteMarks) -> NoteDetails {
        NoteDetails { marks, ..NoteDetails::default() }
    }
}

/// How far each of a sounding note's marks is on, from 0 to 1, as the Mod Matrix reads them: there from the start on a
/// fresh voice, and moving from the last note's on a voice taken over while it sounds or while a filter the
/// notes share rings.
#[derive(Clone, Copy, Debug, Default)]
pub struct MarkLevels {
    accent: TwoPoleSmoother,
    glide: TwoPoleSmoother,
}

impl MarkLevels {
    /// A note's marks, standing where they are, at a sample rate.
    pub fn new(marks: NoteMarks, rate: f64) -> MarkLevels {
        let level = |marked| {
            TwoPoleSmoother::at(if marked { MARKED } else { UNMARKED }, MOVE_SECONDS, rate)
        };
        MarkLevels { accent: level(marks.accent), glide: level(marks.glide) }
    }

    /// Move to these marks from where another note's stand.
    pub fn carry(&mut self, from: &MarkLevels) {
        self.accent.carry(&from.accent);
        self.glide.carry(&from.glide);
    }

    /// One sample's move, and how far the accent is then on.
    #[inline]
    pub fn next_accent(&mut self) -> f64 {
        self.accent.next_value()
    }

    /// One sample's move, and how far the glide is then on.
    #[inline]
    pub fn next_glide(&mut self) -> f64 {
        self.glide.next_value()
    }
}
