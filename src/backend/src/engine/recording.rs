// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The recording of what an engine plays: from an exact sample on, every sample copied into a queue made before, which
//! a thread outside the audio callback empties into the recording that playback reads.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use crate::constants::audio::STEREO;

/// How many frames the queue takes: over a second at 48 kHz, many times what comes between two looks of the thread
/// that empties it; and how often it looks.
const QUEUED_FRAMES: usize = 1 << 16;
const EMPTY_EVERY: Duration = Duration::from_millis(20);

/// What is recorded: the whole mix as it is heard, or what a sound input plays, by its slot, before its effects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordedSource {
    Mix,
    Input(usize),
}

/// The frames recorded so far, and whether any was lost, shared by the thread that adds them and playback.
#[derive(Clone, Debug, Default)]
pub struct Recording {
    recorded: Arc<Mutex<RecordedFrames>>,
}

/// The frames of a recording, left and right, and whether any found no room.
#[derive(Debug, Default)]
struct RecordedFrames {
    frames: Vec<[f32; STEREO]>,
    has_lost: bool,
}

impl PartialEq for Recording {
    /// Whether both are the same recording.
    fn eq(&self, other: &Recording) -> bool {
        Arc::ptr_eq(&self.recorded, &other.recorded)
    }
}

impl Recording {
    /// How many frames are recorded.
    pub fn len(&self) -> usize {
        self.recorded.lock().unwrap_or_else(PoisonError::into_inner).frames.len()
    }

    /// Whether nothing is recorded yet.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Whether some of the sound is missing from it.
    pub fn has_lost(&self) -> bool {
        self.recorded.lock().unwrap_or_else(PoisonError::into_inner).has_lost
    }

    /// The loudest sample from a frame on.
    pub fn peak_from(&self, frame: usize) -> f32 {
        let recorded = self.recorded.lock().unwrap_or_else(PoisonError::into_inner);
        let late = recorded.frames.iter().skip(frame);
        late.flatten().fold(0.0, |peak, sample| peak.max(sample.abs()))
    }

    /// The frames recorded, taken out of it.
    pub fn take(&self) -> Vec<[f32; STEREO]> {
        std::mem::take(&mut self.recorded.lock().unwrap_or_else(PoisonError::into_inner).frames)
    }
}

/// The callback's end of a recording: what it copies, the sample it starts at, and where it puts it.
pub struct RecordingTap {
    source: RecordedSource,
    start: i64,
    frames: rtrb::Producer<[f32; STEREO]>,
    lost: rtrb::Producer<()>,
}

impl RecordingTap {
    /// A tap on a source, and the thread that empties it into a recording until the tap is dropped.
    pub(crate) fn start(source: RecordedSource, recording: Recording) -> Box<RecordingTap> {
        let (frames, mut waiting) = rtrb::RingBuffer::new(QUEUED_FRAMES);
        let (lost, lost_told) = rtrb::RingBuffer::new(1);
        std::thread::spawn(move || loop {
            let is_over = waiting.is_abandoned();
            {
                let mut recorded =
                    recording.recorded.lock().unwrap_or_else(PoisonError::into_inner);
                recorded.frames.extend(std::iter::from_fn(|| waiting.pop().ok()));
                recorded.has_lost |= !lost_told.is_empty();
            }
            if is_over {
                return;
            }
            std::thread::sleep(EMPTY_EVERY);
        });
        Box::new(RecordingTap { source, start: 0, frames, lost })
    }

    /// Start at a sample of the engine's.
    pub(crate) fn start_at(&mut self, sample: i64) {
        self.start = sample;
    }

    /// Copy the two sides of a source's span starting at a sample, from the recording's start on.
    pub(crate) fn copy(
        &mut self,
        source: RecordedSource,
        start: i64,
        (left, right): (&[f32], &[f32]),
    ) {
        if source != self.source {
            return;
        }
        let skipped = usize::try_from(self.start - start).unwrap_or(0).min(left.len());
        for (left, right) in left.iter().zip(right).skip(skipped) {
            if self.frames.push([*left, *right]).is_err() {
                // One word that sound was lost is enough.
                let _ = self.lost.push(());
            }
        }
    }
}
