// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the engine renders a block: the sampler's part and the built-in instruments, worked out on one thread or shared among the helpers, then mixed in their order.

use llamatron_names::wire::event::NOTE_ON;

use super::voices::is_busy;
use super::{Engine, Trash, FEWEST_SHARED, MOST_FRAMES, SHARED_FOR_SECONDS, SHARED_FROM_SHARE};
use crate::instrument::patch::Worked;

fn add_at(volume: f32, played: &[f32], mix: &mut [f32]) {
    for (sample, played) in mix.iter_mut().zip(played) {
        *sample += played * volume;
    }
}

impl Engine {
    /// The mix of the chunk starting at a sample into its two channels, every event due in it begun on its sample, each
    /// channel made safe.
    pub fn render(&mut self, start: i64, left: &mut [f32], right: &mut [f32]) {
        let frames = left.len().min(right.len()).min(MOST_FRAMES);
        self.render_built_in(start, &mut left[..frames], &mut right[..frames]);
        self.render_fluid(start, &mut left[..frames], &mut right[..frames]);
        self.guard.guard(&mut left[..frames]);
        self.right_guard.guard(&mut right[..frames]);
    }

    /// FluidSynth's part of the chunk, added to both channels: rendered up to each MIDI message's sample, the message played
    /// there, then on to the next, so that each lands on its sample to FluidSynth's own block of 64.
    pub(super) fn render_fluid(&mut self, start: i64, left: &mut [f32], right: &mut [f32]) {
        let frames = left.len();
        let end = start + frames as i64;
        let Some(fluid) = self.fluid.as_mut() else {
            self.midi.retain(|event| event.sample >= end);
            return;
        };
        let mut done = 0;
        while self.midi.peek().is_some_and(|event| event.sample < end) {
            let Some(event) = self.midi.pop() else { break };
            let place = ((event.sample - start).max(0) as usize).min(frames);
            if place > done {
                fluid.render(
                    &mut left[done..place],
                    &mut right[done..place],
                    &mut self.fluid_scratch,
                );
                done = place;
            }
            fluid.play(event.status, event.first, event.second);
        }
        if done < frames {
            fluid.render(
                &mut left[done..],
                &mut right[done..],
                &mut self.fluid_scratch,
            );
        }
    }

    /// The built-in instruments' mix of the chunk.
    pub(super) fn render_built_in(&mut self, start: i64, left: &mut [f32], right: &mut [f32]) {
        let frames = left.len();
        left.fill(0.0);
        right.fill(0.0);
        let end = start + frames as i64;
        while self.events.peek().is_some_and(|event| event.sample < end) {
            let Some(mut event) = self.events.pop() else {
                break;
            };
            if event.sample < start {
                if event.kind == NOTE_ON {
                    self.counts.late += 1;
                }
                event.sample = start;
            }
            self.begin(event);
        }
        let busy = self
            .instruments
            .iter()
            .flatten()
            .filter(|patch| is_busy(patch))
            .count();
        if self.shares && busy >= FEWEST_SHARED && self.workers.helpers() > 0 {
            self.work_out_shared(start, frames);
        } else {
            for patch in self.instruments.iter_mut().flatten() {
                patch.work_out(start, frames);
            }
        }
        let budget = frames as f64 / self.rate;
        let work: f64 = self
            .instruments
            .iter()
            .flatten()
            .map(|patch| patch.work_seconds)
            .sum();
        if work > budget * SHARED_FROM_SHARE {
            self.shares = true;
            self.light_seconds = 0.0;
        } else {
            self.light_seconds += budget;
            self.shares = self.shares && self.light_seconds < SHARED_FOR_SECONDS;
        }
        self.mix_instruments(left, right);
        self.counts.voices = self.voice_count() as u64;
    }

    /// Work out the block's instruments among the helper threads: each busy one handed out and taken back in its place,
    /// the rest, with nothing playing or ringing, worked out on the audio thread, which is quick.
    pub(super) fn work_out_shared(&mut self, start: i64, frames: usize) {
        let mut handed = std::mem::take(&mut self.handed);
        handed.clear();
        for number in 0..self.instruments.len() {
            let Some(mut patch) = self.instruments[number].take() else {
                continue;
            };
            if !is_busy(&patch) {
                patch.work_out(start, frames);
                self.instruments[number] = Some(patch);
                continue;
            }
            match self.workers.hand_out(patch) {
                Ok(()) => handed.push(number),
                Err(mut patch) => {
                    patch.work_out(start, frames);
                    self.instruments[number] = Some(patch);
                }
            }
        }
        self.workers.work_out(start, frames);
        for (at, number) in handed.iter().enumerate() {
            self.instruments[*number] = self.workers.take_back(at);
        }
        self.handed = handed;
    }

    /// Mix the instruments' worked-out blocks in their order, so that the mix is the same however they were worked
    /// out: a runaway recovered, a silent one passed over, and every spent hit thrown away.
    pub(super) fn mix_instruments(&mut self, left: &mut [f32], right: &mut [f32]) {
        for number in 0..self.instruments.len() {
            self.throw_away_spent(number);
            let Some(patch) = self.instruments[number].as_ref() else {
                continue;
            };
            match patch.worked {
                Worked::Silent => {}
                Worked::RanAway => self.recover(number),
                Worked::Sounded => {
                    let volume = patch.volume as f32;
                    add_at(volume, &patch.buffer, left);
                    add_at(volume, patch.right_buffer(), right);
                }
            }
        }
    }

    /// Throw away the hits of an instrument's drum voices that ended, off the audio thread.
    pub(super) fn throw_away_spent(&mut self, number: usize) {
        loop {
            let Some(hit) = self.instruments[number]
                .as_mut()
                .and_then(|patch| patch.spent.pop())
            else {
                return;
            };
            self.throw_away(Trash::Hit(hit));
        }
    }

    /// Silence a runaway instrument: its notes dropped and its filters and effects back at rest.
    pub(super) fn recover(&mut self, number: usize) {
        self.counts.runaways += 1;
        self.fault();
        self.drop_voices(number);
        if let Some(patch) = self.instruments[number].as_mut() {
            patch.reset();
        }
    }
}
