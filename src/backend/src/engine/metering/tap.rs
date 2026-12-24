// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The copy the audio callback makes of one instrument's output, into a queue made before: it waits for nothing and asks
//! for no memory, and where the queue is full what does not fit is left out.

use crate::constants::audio::STEREO;

/// How many samples the queue takes: a third of a second at 48 kHz, many times what comes between two looks of the
/// thread that reads it.
const QUEUED_SAMPLES: usize = 16_384;

/// The output a meter reads: a built-in instrument's, by its number, or a FluidSynth channel's, from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MeteredOutput {
    Instrument(usize),
    FluidChannel(usize),
}

/// The callback's end of the queue, and the output it copies.
pub struct OutputTap {
    output: MeteredOutput,
    samples: rtrb::Producer<[f32; STEREO]>,
}

impl OutputTap {
    /// A tap on an output, and the end of its queue that the samples come out of.
    pub(crate) fn new(output: MeteredOutput) -> (OutputTap, rtrb::Consumer<[f32; STEREO]>) {
        let (samples, taken) = rtrb::RingBuffer::new(QUEUED_SAMPLES);
        (OutputTap { output, samples }, taken)
    }

    /// Whether it copies an output.
    pub(crate) fn is_on(&self, output: MeteredOutput) -> bool {
        self.output == output
    }

    /// Copy a block's two sides, each at its gain.
    pub(crate) fn copy(&mut self, (left, right): (&[f32], &[f32]), gains: (f32, f32)) {
        let count = left.len().min(self.samples.slots());
        let Ok(room) = self.samples.write_chunk_uninit(count) else { return };
        let turned = left.iter().zip(right).map(|(left, right)| [left * gains.0, right * gains.1]);
        room.fill_from_iter(turned);
    }
}
