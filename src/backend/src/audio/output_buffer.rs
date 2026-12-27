// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How many samples the sound card asks for at once, the size chosen and what it asks for now, and how many spans that
//! makes a plugin's sound wait: the audio callback asks a plugin for every span of a chunk at one moment, so that the
//! plugin has the time of a whole chunk to work them out.

use std::sync::atomic::{AtomicUsize, Ordering};

use llamatron_plugin_host::shared_block::SLOTS;

use crate::engine::span::SPAN;

/// The most spans a plugin's sound waits: half of those its block has room for, the others left for the spans it is
/// asked for.
const MOST_RESERVE: usize = SLOTS / 2;

/// The buffer of the sound card a sender plays through, read and changed by the audio callback and by playback alike.
#[derive(Debug)]
pub struct OutputBuffer {
    size: usize,
    /// How many samples the sound card asked for last.
    chunk: AtomicUsize,
    /// How many spans later than it is asked for a plugin's sound is heard.
    reserve: AtomicUsize,
}

/// Two buffers are alike where they were chosen alike.
impl PartialEq for OutputBuffer {
    fn eq(&self, other: &OutputBuffer) -> bool {
        self.size == other.size
    }
}

impl OutputBuffer {
    /// The buffer of a size chosen, in samples.
    pub fn new(size: usize) -> OutputBuffer {
        let reserve = AtomicUsize::new(reserve_for(size));
        OutputBuffer { size, chunk: AtomicUsize::new(size), reserve }
    }

    /// The size chosen, in samples.
    pub(crate) fn size(&self) -> usize {
        self.size
    }

    /// How many samples the sound card asks for at once now.
    pub(crate) fn chunk(&self) -> usize {
        self.chunk.load(Ordering::Relaxed)
    }

    /// How many spans later than it is asked for a plugin's sound is heard.
    pub(crate) fn reserve(&self) -> usize {
        self.reserve.load(Ordering::Acquire)
    }

    /// How many samples later than it is asked for a plugin's sound is heard, beside the plugin's own delay.
    pub fn plugin_delay(&self) -> usize {
        self.reserve() * SPAN
    }

    /// Take the length of a chunk the sound card asks for: a longer one makes plugins wait longer from now on.
    pub fn take_chunk(&self, frames: usize) {
        self.chunk.store(frames, Ordering::Relaxed);
        self.reserve.fetch_max(reserve_for(frames), Ordering::AcqRel);
    }

    /// Make plugins wait no longer than the size chosen and the chunk asked for last need, as a new play starts.
    pub fn shorten_plugin_delay(&self) {
        self.reserve.store(reserve_for(self.size.max(self.chunk())), Ordering::Release);
    }
}

/// How many spans a plugin's sound waits where the sound card asks for so many samples at once.
fn reserve_for(frames: usize) -> usize {
    frames.div_ceil(SPAN).clamp(1, MOST_RESERVE)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A size chosen, the chunks asked for in a play, and how many samples a plugin's sound waits then and at the next.
    const WAITS: [(usize, &[usize], (usize, usize)); 7] = [
        (128, &[], (128, 128)),
        (256, &[256], (256, 256)),
        (256, &[128], (256, 256)),
        (128, &[512, 128], (512, 128)),
        (256, &[512, 512], (512, 512)),
        (1024, &[441], (1024, 1024)),
        (128, &[441], (512, 512)),
    ];

    /// A plugin's sound waits as long as the size chosen or the longest chunk asked for since the play started, in whole
    /// spans, and at the next play as long as the chunk asked for last.
    #[test]
    fn a_plugins_sound_waits_for_the_longest_chunk_until_the_next_play() {
        for (size, chunks, (in_the_play, at_the_next)) in WAITS {
            let buffer = OutputBuffer::new(size);
            for chunk in chunks {
                buffer.take_chunk(*chunk);
            }
            assert_eq!(buffer.plugin_delay(), in_the_play, "{size} chosen, {chunks:?} asked for");
            buffer.shorten_plugin_delay();
            assert_eq!(
                buffer.plugin_delay(),
                at_the_next,
                "{size} chosen, {chunks:?}, played again"
            );
        }
    }
}
