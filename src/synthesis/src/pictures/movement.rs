// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What moves on a part's pictures while a note sounds: what the voice reports of the newest note, and where on a
//! picture that note is.

use crate::pictures::PicturePoint;
use crate::synth::matrix::MATRIX_SLOTS;
use crate::synth::modulators::LFO_COUNT;
use crate::synth::sound::ENVELOPE_PARTS;

/// The newest note of an instrument as its voice plays it at one moment, reported by the audio callback: its age; the
/// time since its key went up, in seconds, once it has; the levels of its envelopes, none for one that nothing in the
/// voice reads; its modulators, none for one that no route reads; how far its filter is moved, in octaves and as a share of resonance; and how far each route of the Mod Matrix moves its destination, as
/// a share of what its Amount can.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NoteOnPictures {
    pub age: f64,
    pub released: Option<f64>,
    pub envelopes: [Option<f64>; ENVELOPE_PARTS.len()],
    pub modulators: [Option<SoundingModulator>; LFO_COUNT],
    pub octaves: f64,
    pub resonance: f64,
    pub routes: [f64; MATRIX_SLOTS as usize],
}

/// A modulator as a note's voice reads it: its value, and how many cycles it has gone through.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SoundingModulator {
    pub value: f64,
    pub cycles: f64,
}

/// The place in a sound that a picture is of, by what a sounding note reports there: an envelope or a modulator, by its
/// place from 0; or what each voice has one of, as its filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundingPlace {
    Envelope(usize),
    Modulator(usize),
    Voice,
}

/// What moves on a picture while a note sounds: nothing; a point along an envelope's level; a point along some cycles of
/// a modulator, so many a second; the whole curve of a filter; or which moment of an envelope's level is the one now,
/// each moment a curve of a surface.
#[derive(Clone, Debug, PartialEq)]
pub enum Follows {
    Nothing,
    Level(NoteLevels),
    Cycles(DrawnCycles),
    Response,
    Moment(NoteLevels),
}

/// The levels of an envelope over a drawn note, each at its time in seconds, and when the note's key goes up.
#[derive(Clone, Debug, PartialEq)]
pub struct NoteLevels {
    pub(crate) key_up: f64,
    pub(crate) levels: Vec<(f64, f64)>,
}

/// Where the newest note is on a picture: a point, a curve with the point of the note's cutoff on it, or the number of a
/// curve, from 0.
#[derive(Clone, Debug, PartialEq)]
pub enum PictureMoment {
    Point((f64, f64)),
    Curve { points: Vec<(f64, f64)>, cutoff: PicturePoint },
    Row(usize),
}

impl NoteLevels {
    /// Where a sounding note is among the levels. While its key is down that is its age, and the last level before the
    /// key goes up from there on, as the drawn key goes up at a time of its own; once its key is up it is the first
    /// place after the drawn key's where the level has fallen to the note's, or, for a level that nothing in the voice
    /// reads, as long after the drawn key's.
    pub(crate) fn place_of(&self, note: &NoteOnPictures, level: Option<f64>) -> usize {
        let key_up = self.levels.partition_point(|(time, _)| *time < self.key_up);
        let last = self.levels.len().saturating_sub(1);
        let Some(released) = note.released else {
            return self.levels.partition_point(|(time, _)| *time < note.age).min(key_up).min(last);
        };
        let Some(level) = level else {
            let time_now = self.key_up + released;
            return self.levels.partition_point(|(time, _)| *time < time_now).min(last);
        };
        let fallen = self.levels[key_up.min(last)..].iter().position(|(_, drawn)| *drawn <= level);
        fallen.map_or(last, |place| key_up + place).min(last)
    }

    /// The time that the drawn note lasts, in seconds.
    pub(crate) fn seconds(&self) -> f64 {
        self.levels.last().map_or(0.0, |(time, _)| *time)
    }
}

/// Some drawn cycles of a modulator, so many a second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawnCycles {
    pub(crate) a_second: f64,
    pub(crate) count: usize,
}

impl DrawnCycles {
    /// The time among them at which a modulator is after some cycles of its own: in the cycle of the note's age while
    /// its Fade in lasts, and in the last one drawn from then on. One that nothing reads has no cycles of its own, and
    /// is where it would be had it started with the note.
    pub(crate) fn seconds_of(&self, age: f64, read: Option<SoundingModulator>) -> f64 {
        let since_start = age * self.a_second;
        let cycles = read.map_or(since_start, |modulator| modulator.cycles);
        let last = self.count.saturating_sub(1) as f64;
        let cycle = since_start.floor().clamp(0.0, last);
        (cycle + cycles.rem_euclid(1.0)) / self.a_second
    }
}
