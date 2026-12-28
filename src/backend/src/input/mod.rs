// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of a hardware synth coming in: what a sound input's callback captures crosses to the engine through queues
//! made before, neither side waiting for the other or asking for memory, each chunk with the moment it was captured, so
//! that the engine plays it a fixed time later whatever either callback's timing.

pub(crate) mod microphone_app;
pub(crate) mod resampler;
pub(crate) mod slot;
pub(crate) mod stream;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
#[cfg(test)]
mod tests;

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;

use self::resampler::Frame;
use crate::constants::audio::STEREO;

/// How many sound inputs the engine plays at once, each in a slot of its own.
pub const MOST_INPUTS: usize = 32;
/// How many frames wait for the engine at most, over half a second at the highest common rate, 96 kHz.
const WAITING_FRAMES: usize = 1 << 16;
/// How many chunks' moments wait at most, more than the frames that wait come in.
const WAITING_CHUNKS: usize = 1 << 12;

/// The moment a chunk was captured at, on the shared clock, by the place of its first frame among all captured.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ChunkTime {
    pub(crate) first_frame: u64,
    pub(crate) captured: f64,
}

/// What an input's callback, the engine and the rest of the daemon tell each other: the frames that never reached the
/// engine, the frames the engine wanted and did not have, whether the input has gone, whether any sound but complete
/// silence has come, how long the input takes, in seconds, and the level each side is played at.
pub(crate) struct InputState {
    dropouts: AtomicU64,
    has_ended: AtomicBool,
    has_sounded: AtomicBool,
    latency_bits: AtomicU64,
    side_bits: [AtomicU32; STEREO],
}

impl InputState {
    fn new(sides: [f32; STEREO]) -> InputState {
        InputState {
            dropouts: AtomicU64::new(0),
            has_ended: AtomicBool::new(false),
            has_sounded: AtomicBool::new(false),
            latency_bits: AtomicU64::new(0),
            side_bits: sides.map(|side| AtomicU32::new(side.to_bits())),
        }
    }

    /// How many times captured sound was lost.
    pub(crate) fn dropouts(&self) -> u64 {
        self.dropouts.load(Ordering::Relaxed)
    }

    /// Count a time captured sound was lost.
    pub(crate) fn count_dropout(&self) {
        self.dropouts.fetch_add(1, Ordering::Relaxed);
    }

    /// Whether the input has gone, as an interface unplugged goes.
    pub(crate) fn has_ended(&self) -> bool {
        self.has_ended.load(Ordering::Relaxed)
    }

    /// Note that the input has gone.
    pub(crate) fn end(&self) {
        self.has_ended.store(true, Ordering::Relaxed);
    }

    /// Whether any sample but nothing has come in, which every connected interface's own noise is; a system that refuses
    /// a program its inputs gives it complete silence.
    pub(crate) fn has_sounded(&self) -> bool {
        self.has_sounded.load(Ordering::Relaxed)
    }

    /// How long after it is captured a chunk's first frame reaches the queue, in seconds.
    pub(crate) fn latency(&self) -> f64 {
        f64::from_bits(self.latency_bits.load(Ordering::Relaxed))
    }

    /// The level the left and the right are played at.
    pub(crate) fn sides(&self) -> [f32; STEREO] {
        [0, 1].map(|side| f32::from_bits(self.side_bits[side].load(Ordering::Relaxed)))
    }

    /// Play the left and the right at other levels.
    pub(crate) fn set_sides(&self, sides: [f32; STEREO]) {
        for (stored, side) in self.side_bits.iter().zip(sides) {
            stored.store(side.to_bits(), Ordering::Relaxed);
        }
    }
}

/// The callback's end: where it puts each chunk it captures.
pub(crate) struct CapturedWriter {
    frames: rtrb::Producer<Frame>,
    times: rtrb::Producer<ChunkTime>,
    written: u64,
    state: Arc<InputState>,
}

/// The engine's end: the frames captured and the moments their chunks were captured at.
pub(crate) struct CapturedReader {
    pub(crate) frames: rtrb::Consumer<Frame>,
    pub(crate) times: rtrb::Consumer<ChunkTime>,
    pub(crate) state: Arc<InputState>,
}

/// The two ends of an input's queues, its sound played at a level on each side.
pub(crate) fn captured_queue(sides: [f32; STEREO]) -> (CapturedWriter, CapturedReader) {
    let (frames, waiting_frames) = rtrb::RingBuffer::new(WAITING_FRAMES);
    let (times, waiting_times) = rtrb::RingBuffer::new(WAITING_CHUNKS);
    let state = Arc::new(InputState::new(sides));
    let writer = CapturedWriter { frames, times, written: 0, state: state.clone() };
    (writer, CapturedReader { frames: waiting_frames, times: waiting_times, state })
}

impl CapturedWriter {
    /// Put a chunk in the queue, captured at a moment and arriving a latency later, in seconds; a frame there is no room
    /// for is lost, and counted.
    pub(crate) fn write(
        &mut self,
        chunk: impl ExactSizeIterator<Item = Frame>,
        captured: f64,
        latency: f64,
    ) {
        self.state.latency_bits.store(latency.to_bits(), Ordering::Relaxed);
        let is_full = self.frames.slots() < chunk.len();
        if is_full || self.times.push(ChunkTime { first_frame: self.written, captured }).is_err() {
            self.state.count_dropout();
            return;
        }
        let mut has_sound = false;
        for frame in chunk {
            has_sound |= frame.iter().any(|side| *side != 0.0);
            // There is room, as was seen above, since only this side fills the queue.
            let _ = self.frames.push(frame);
            self.written += 1;
        }
        if has_sound {
            self.state.has_sounded.store(true, Ordering::Relaxed);
        }
    }

    pub(crate) fn state(&self) -> &Arc<InputState> {
        &self.state
    }
}
