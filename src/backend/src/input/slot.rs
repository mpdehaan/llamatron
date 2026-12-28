// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sound input's place in the engine: each span, the sound captured a fixed time before the span is heard, so that a
//! hardware synth's notes line up with the built-in ones by the same amount every time.
//!
//! An input on the interface that also plays runs on the same clock and is read frame by frame. An input on another
//! interface runs on a clock of its own, whose rate is never quite the one it names: the place read from is steered
//! after the moments its chunks were captured at, by a loop that learns how much faster or slower the interface runs,
//! and the sound is resampled there without a break. That is how Ardour plays a second sound card beside its first
//! (`libs/backends/alsa/alsa_slave.cc` by Paul Davis and Robin Gareus, GPL-2.0-or-later): the delay-locked loop, its
//! two coefficients and its tenth of a hertz are from there.

use std::f64::consts::TAU;

use llamatron_synthesis::dsp::MOST_FRAMES;

use super::resampler::{Frame, InputResampler, REACH};
use super::{CapturedReader, ChunkTime};
use crate::constants::audio::STEREO;
use crate::engine::span::SPAN;
use crate::mixers::level::SoundLevel;

/// How fast the loop follows another interface's clock, in hertz.
const LOOP_HERTZ: f64 = 0.1;
/// The most the loop speeds the reading up or slows it down: ten times more than two sound cards' clocks are apart.
const MOST_CORRECTION: f64 = 0.002;
/// How much of a second the loop's error is smoothed over, so that a callback coming early or late moves no pitch.
const SMOOTHED_SECONDS: f64 = 0.25;
/// How far from its place the reading may be, smoothed, before it goes there at once, in seconds: sound was lost, since
/// that is less than one chunk.
const LOST_SECONDS: f64 = 0.002;
/// How many spans captured sound waits for beside what the callbacks take, for a callback that comes late.
const SPARE_SPANS: usize = 2;
/// How many frames the frames around the place read from are taken from the queue into.
const TAKEN_FRAMES: usize = 1 << 13;

/// Whether an input runs on the clock of the interface that plays, or on one of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InputClock {
    OfOutput,
    Own,
}

/// The moment a sample of the engine's is heard at, on the shared clock, and how long before it the callback asks for
/// it at the most, in seconds.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct HeardTime {
    pub(crate) sample: i64,
    pub(crate) at: f64,
    pub(crate) ahead: f64,
}

/// One sound input as the engine plays it.
pub struct InputSlot {
    captured: CapturedReader,
    clock: InputClock,
    captured_rate: f64,
    played_rate: f64,
    resampler: InputResampler,
    /// The frames taken from the queue, the first of them by its place among all captured, and how many.
    taken: Vec<Frame>,
    first_taken: u64,
    count: usize,
    latest: Option<ChunkTime>,
    /// The frame read next, by its place among all captured; none before the input's sound has come, and after some was
    /// lost.
    place: Option<f64>,
    /// The loop: its error smoothed, in seconds, and how much faster than it says the interface runs.
    error: f64,
    drift: f64,
    /// How long after it is captured the sound is heard, in seconds, fixed when the first comes.
    delay: Option<f64>,
    levels: [SoundLevel; STEREO],
    left: Vec<f32>,
    right: Vec<f32>,
}

/// The rates sound is captured and played at, and whose clock the input runs on.
#[derive(Clone, Copy, Debug)]
pub(crate) struct InputRates {
    pub(crate) captured: f64,
    pub(crate) played: f64,
    pub(crate) clock: InputClock,
}

impl InputSlot {
    /// A slot that plays what a queue brings, made away from the audio thread.
    pub(crate) fn new(captured: CapturedReader, rates: InputRates) -> InputSlot {
        let levels = captured.state.sides().map(|side| SoundLevel::new(side, rates.played));
        InputSlot {
            captured,
            clock: rates.clock,
            captured_rate: rates.captured,
            played_rate: rates.played,
            resampler: InputResampler::new(rates.captured, rates.played),
            taken: vec![[0.0; STEREO]; TAKEN_FRAMES],
            first_taken: 0,
            count: 0,
            latest: None,
            place: None,
            error: 0.0,
            drift: 0.0,
            delay: None,
            levels,
            left: vec![0.0; MOST_FRAMES],
            right: vec![0.0; MOST_FRAMES],
        }
    }

    /// Work out the span starting at a sample: the sound captured the slot's delay before the span is heard, silence
    /// where it has not come, which is counted once the input has been heard.
    pub(crate) fn work_out(&mut self, start: i64, frames: usize, heard: HeardTime) {
        self.left[..frames].fill(0.0);
        self.right[..frames].fill(0.0);
        while let Ok(time) = self.captured.times.pop() {
            self.latest = Some(time);
        }
        let Some(latest) = self.latest else { return };
        let delay = *self.delay.get_or_insert_with(|| {
            let spare = (SPARE_SPANS * SPAN) as f64 / self.played_rate;
            let reach = REACH as f64 / self.captured_rate;
            heard.ahead + self.captured.state.latency() + spare + reach
        });
        let heard_at = heard.at + (start - heard.sample) as f64 / self.played_rate;
        let captured_at = heard_at - delay;
        let due = latest.first_frame as f64 + (captured_at - latest.captured) * self.captured_rate;
        let was_heard = self.place.is_some();
        let Some(place) = self.steer(due, frames) else { return };
        if !self.take_until(place, frames) {
            if was_heard {
                self.captured.state.count_dropout();
            }
            self.place = None;
            return;
        }
        self.read(place, frames);
    }

    /// The loudest sample of each side of the span as it was captured.
    pub(crate) fn peaks(&self, frames: usize) -> [f32; STEREO] {
        [&self.left, &self.right].map(|side| {
            side[..frames].iter().fold(0.0_f32, |loudest, sample| loudest.max(sample.abs()))
        })
    }

    /// The span's two sides, to be turned and mixed.
    pub(crate) fn sides_mut(&mut self, frames: usize) -> (&mut [f32], &mut [f32]) {
        let sides = self.captured.state.sides();
        for (level, side) in self.levels.iter_mut().zip(sides) {
            level.aim(side);
        }
        let (left, right) = (&mut self.left[..frames], &mut self.right[..frames]);
        self.levels[0].turn(left, None);
        self.levels[1].turn(right, None);
        (left, right)
    }

    /// How many frames are read for each sample played.
    fn step(&self) -> f64 {
        let nominal = self.captured_rate / self.played_rate;
        match self.clock {
            InputClock::OfOutput => nominal,
            InputClock::Own => {
                let turned = TAU * LOOP_HERTZ;
                let correction = std::f64::consts::SQRT_2 * turned * self.error + self.drift;
                nominal * (1.0 + correction.clamp(-MOST_CORRECTION, MOST_CORRECTION))
            }
        }
    }

    /// The place to read the span from, the loop steered toward the frame due now: the place reached, or the frame due
    /// itself where the input's sound starts or some was lost; none while the frame due comes before the first captured.
    fn steer(&mut self, due: f64, frames: usize) -> Option<f64> {
        let error = self.place.map(|place| (due - place) / self.captured_rate);
        let seconds = frames as f64 / self.played_rate;
        if let Some(error) = error {
            self.error += (error - self.error) * (seconds / SMOOTHED_SECONDS).min(1.0);
            if self.clock == InputClock::Own {
                let turned = TAU * LOOP_HERTZ;
                let learned = self.drift + turned * turned * self.error * seconds;
                self.drift = learned.clamp(-MOST_CORRECTION, MOST_CORRECTION);
            }
        }
        if let Some(place) = self.place.filter(|_| self.error.abs() < LOST_SECONDS) {
            return Some(place);
        }
        if self.place.is_some() {
            self.captured.state.count_dropout();
        }
        self.error = 0.0;
        let first = due.round();
        self.place = (first >= REACH as f64).then_some(first);
        self.place
    }

    /// Take the frames that reading a span from a place needs out of the queue; whether they have all come.
    fn take_until(&mut self, place: f64, frames: usize) -> bool {
        let first_needed = (place as u64).saturating_sub(REACH as u64);
        let last_needed = (place + frames as f64 * self.step()) as u64 + REACH as u64 + 1;
        // What was read already makes room, in one move each time the room runs out.
        if last_needed.saturating_sub(self.first_taken) > self.taken.len() as u64 {
            let read = first_needed.saturating_sub(self.first_taken);
            let gone = (read as usize).min(self.count);
            self.taken.copy_within(gone..self.count, 0);
            self.first_taken += gone as u64;
            self.count -= gone;
        }
        while self.first_taken + (self.count as u64) < last_needed {
            let Ok(frame) = self.captured.frames.pop() else { return false };
            if self.count == 0 && self.first_taken < first_needed {
                self.first_taken += 1;
                continue;
            }
            self.taken[self.count] = frame;
            self.count += 1;
        }
        self.first_taken <= first_needed
    }

    /// Read a span from a place into the two sides, and go on to the place after it.
    fn read(&mut self, place: f64, frames: usize) {
        let step = self.step();
        let is_whole = step == 1.0 && place.fract() == 0.0;
        for sample in 0..frames {
            let at = place + sample as f64 * step;
            let middle = (at as u64 - self.first_taken) as usize;
            let [left, right] = match is_whole {
                true => self.taken[middle],
                false => {
                    let around = &self.taken[middle + 1 - REACH..=middle + REACH];
                    self.resampler.read(around, at.fract())
                }
            };
            (self.left[sample], self.right[sample]) = (left, right);
        }
        self.place = Some(place + frames as f64 * step);
    }
}
