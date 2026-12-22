// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a struck note changes at once, such as how loud it is, moved from where the last note left it, so that a note
//! struck in a voice or through a filter that still sounds makes no click.

use crate::dsp::smoother::{TwoPoleSmoother, ALL_LEFT, SETTLED};
use crate::synth::matrix::SourceValues;
use crate::synth::modulators::LFO_COUNT;
use crate::synth::note_details::NoteMarks;

/// How long the move takes, in seconds: as fast as the Acid Gate's accented attack, and long enough not to click.
const MOVE_SECONDS: f64 = 0.001;

/// How much of the move from the last note a struck note has still to go, a sample at a time: none on a note that starts
/// from silence, so that its attack is whole from its first sample.
#[derive(Clone, Copy, Debug)]
pub struct StruckShare {
    left: TwoPoleSmoother,
}

impl StruckShare {
    /// No move left, at a sample rate.
    pub fn settled(rate: f64) -> StruckShare {
        StruckShare { left: TwoPoleSmoother::at(SETTLED, MOVE_SECONDS, rate) }
    }

    /// Start again as a note is struck while the last one sounds: all of the move still to go.
    pub fn start(&mut self) {
        self.left.stand_at(ALL_LEFT);
    }

    /// One sample's move, and how much is then still to go.
    #[inline]
    pub fn next_left(&mut self) -> f64 {
        self.left.next_value()
    }
}

/// A value a struck note changes at once, moving from where the last note left it.
#[derive(Clone, Copy, Debug, Default)]
pub struct StruckValue {
    /// Where it last stood, or None before its first sample.
    last: Option<f64>,
    /// Where the last note left it, until the struck note's first sample takes how far that is from its own.
    found: Option<f64>,
    distance: f64,
}

impl StruckValue {
    /// Move on from where it last stood, as a note is struck.
    pub fn strike(&mut self) {
        self.found = self.last;
        self.distance = 0.0;
    }

    /// Where it last stood; 0 before its first sample.
    #[inline]
    pub fn last(&self) -> f64 {
        self.last.unwrap_or(0.0)
    }

    /// The struck note's own value at a sample, as much of the distance from the last note's added as the move has
    /// still to go.
    #[inline]
    pub fn moved(&mut self, own: f64, left: f64) -> f64 {
        if let Some(found) = self.found.take() {
            self.distance = found - own;
        }
        let value = own + self.distance * left;
        self.last = Some(value);
        value
    }
}

/// What the Mod Matrix reads of a struck note itself, which stands still through the note: its velocity, from 0 to 1, its
/// random value and its marks.
#[derive(Clone, Copy)]
pub struct NoteSources {
    pub velocity: f64,
    pub random: f64,
    pub marks: NoteMarks,
}

/// The sources of the Mod Matrix that a struck note changes at once: the note's own, and the LFOs each note restarts.
#[derive(Clone, Copy, Debug, Default)]
pub struct StruckSources {
    velocity: StruckValue,
    random: StruckValue,
    accent: StruckValue,
    glide: StruckValue,
    lfos: [StruckValue; LFO_COUNT],
}

impl StruckSources {
    /// Move each on from where it last stood, as a note is struck.
    pub fn strike(&mut self) {
        let StruckSources { velocity, random, accent, glide, lfos } = self;
        for value in [velocity, random, accent, glide].into_iter().chain(lfos) {
            value.strike();
        }
    }

    /// Give the Mod Matrix a note's own sources and the LFOs it is given, as much of the move from the last note's still
    /// to go as given.
    #[inline]
    pub fn move_into(&mut self, sources: &mut SourceValues, note: NoteSources, left: f64) {
        sources.velocity = self.velocity.moved(note.velocity, left);
        sources.random = self.random.moved(note.random, left);
        sources.accent = self.accent.moved(f64::from(note.marks.accent), left);
        sources.glide = self.glide.moved(f64::from(note.marks.glide), left);
        for (lfo, value) in sources.lfos.iter_mut().zip(&mut self.lfos) {
            *lfo = value.moved(*lfo, left);
        }
    }
}
