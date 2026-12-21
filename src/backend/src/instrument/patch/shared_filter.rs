// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The filter an instrument's notes share: its state, and whether it still rings, so that it runs on through chunks
//! where no voice sounds until it has died away, wherever a chunk ends.

use llamatron_synthesis::synth::filters::FilterState;

/// How many of the song's samples a shared filter is heard over before it is judged to have died away, counted from
/// the song's start, so that the judgment falls on the same samples however the song is cut into chunks.
const REST_SPAN: i64 = 64;
/// The loudest a shared filter's input and output may be over a span and still have died away: 160 dB below full scale,
/// under the least step of a 24-bit sample.
const REST_FLOOR: f32 = 1e-8;

/// A filter the notes share. It rings from the first sample given it until a whole span passes with nothing above the
/// floor in or out; it then rests, its state cleared, as it would be had it run on.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct SharedFilter {
    pub(super) state: FilterState,
    /// The loudest sample in or out over the span so far.
    loudest: f32,
    rings: bool,
}

/// A side of a chunk's sound, and the song's sample its first sample is.
pub(super) struct ChunkSamples<'a> {
    pub(super) samples: &'a mut [f32],
    pub(super) first: i64,
}

/// The loudest of some samples, by size.
pub(super) fn loudest(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0, |most, sample| most.max(sample.abs()))
}

impl SharedFilter {
    /// How many samples from a sample of the song to the end of its span, that sample among them.
    pub(super) fn span_left(&self, sample: i64) -> usize {
        (REST_SPAN - sample.rem_euclid(REST_SPAN)) as usize
    }

    /// Hear a part of a span that passed through the filter, up to a sample of the song, by the loudest sample in or out:
    /// anything given it sets it ringing, and the end of a span that held nothing above the floor clears it.
    pub(super) fn hear(&mut self, last: i64, loudest: f32) {
        self.loudest = self.loudest.max(loudest);
        self.rings |= loudest > 0.0;
        if last.rem_euclid(REST_SPAN) == REST_SPAN - 1 {
            if self.loudest <= REST_FLOOR {
                self.reset();
            }
            self.loudest = 0.0;
        }
    }

    /// Whether the filter still rings, and so must run though no voice sounds.
    pub(super) fn rings(&self) -> bool {
        self.rings
    }

    /// Back to rest: its state cleared, ringing no more.
    pub(super) fn reset(&mut self) {
        self.state.reset();
        self.loudest = 0.0;
        self.rings = false;
    }
}
