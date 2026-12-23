// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The span the engine works sound out in: always as many samples, starting on a whole multiple of its length from the
//! start of the stream, whatever the length of the chunks the sound card or a file asks for, so that what moves once a
//! span (an effect's knob, a bend, the limiter's look ahead) moves alike in every chunk.

/// How many samples a span holds: about three thousandths of a second. The sound card is asked for chunks as long, so
/// that a chunk is one span and none is worked out ahead.
pub(crate) const SPAN: usize = 128;

/// The span worked out last: its first sample, where one has been worked out, and its two channels.
pub(super) struct WorkedSpan {
    pub(super) start: Option<i64>,
    pub(super) left: Vec<f32>,
    pub(super) right: Vec<f32>,
}

impl WorkedSpan {
    /// Room for a span of a length, none worked out yet.
    pub(super) fn new(frames: usize) -> WorkedSpan {
        WorkedSpan { start: None, left: vec![0.0; frames], right: vec![0.0; frames] }
    }

    /// The first sample of the span a sample falls in.
    pub(super) fn start_of(&self, sample: i64) -> i64 {
        sample - sample.rem_euclid(self.left.len() as i64)
    }

    /// Write the span's samples from a sample on into two channels as long as each other, as far as either goes; how many
    /// it wrote.
    pub(super) fn write(&self, sample: i64, left: &mut [f32], right: &mut [f32]) -> usize {
        let place = (sample - self.start_of(sample)) as usize;
        let count = (self.left.len() - place).min(left.len());
        left[..count].copy_from_slice(&self.left[place..place + count]);
        right[..count].copy_from_slice(&self.right[place..place + count]);
        count
    }
}
