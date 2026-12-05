// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the engine renders a block: the sampler's part and the built-in instruments, worked out on one thread or shared among the helpers, then mixed in their order.

use llamatron_names::wire::event::NOTE_ON;

use super::voices::is_busy;
use super::{Engine, Trash, FEWEST_SHARED, MOST_FRAMES, SHARED_FOR_SECONDS, SHARED_FROM_SHARE};
use crate::fluid::FLUID_CHANNELS;
use crate::instrument::patch::Worked;

impl Engine {
    /// The mix of the chunk starting at a sample into its two channels, every event due in it begun on its sample, each
    /// channel made safe.
    pub fn render(&mut self, start: i64, left: &mut [f32], right: &mut [f32]) {
        let frames = left.len().min(right.len()).min(MOST_FRAMES);
        let (left, right) = (&mut left[..frames], &mut right[..frames]);
        self.work_out_built_in(start, frames);
        self.render_fluid(start, frames);
        self.mixers.clear(frames);
        self.mix_instruments(frames);
        self.mix_fluid();
        self.mixers.finish(left, right);
        self.fluid_block.add_effects(left, right);
        self.counts.voices = self.voice_count() as u64;
        self.guard.guard(left);
        self.right_guard.guard(right);
    }

    /// FluidSynth's part of the chunk, into its block: rendered up to each MIDI message's sample, the message played
    /// there, then on to the next, so that each lands on its sample to FluidSynth's own block of 64.
    pub(super) fn render_fluid(&mut self, start: i64, frames: usize) {
        let end = start + frames as i64;
        self.fluid_block.clear(frames);
        let Some(fluid) = self.fluid.as_mut() else {
            self.midi.retain(|event| event.sample >= end);
            return;
        };
        let mut done = 0;
        while self.midi.peek().is_some_and(|event| event.sample < end) {
            let Some(event) = self.midi.pop() else { break };
            let place = ((event.sample - start).max(0) as usize).min(frames);
            fluid.render(&mut self.fluid_block, done, place);
            done = done.max(place);
            fluid.play(event.status, event.first, event.second);
            self.mixers
                .follow_fluid(event.status, event.first, event.second);
        }
        fluid.render(&mut self.fluid_block, done, frames);
    }

    /// Each FluidSynth channel's two sides, into the submixer its instrument chose.
    fn mix_fluid(&mut self) {
        if self.fluid.is_none() {
            return;
        }
        for channel in 0..FLUID_CHANNELS {
            let (left, right) = self.fluid_block.channel_mut(channel);
            self.mixers.shape_fluid(channel, left, right);
            let placing = self.mixers.fluid_placing(channel);
            self.mixers.add(self.fluid_block.channel(channel), placing);
        }
    }

    /// The built-in instruments' work for the chunk, each event due in it begun on its sample, shared among the helper
    /// threads when the work is heavy.
    pub(super) fn work_out_built_in(&mut self, start: i64, frames: usize) {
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

    /// Mix the instruments' worked-out blocks into their submixers in their order, so that the mix is the same however
    /// they were worked out: a runaway recovered, a silent one passed over, and every spent hit thrown away.
    pub(super) fn mix_instruments(&mut self, frames: usize) {
        for number in 0..self.instruments.len() {
            self.throw_away_spent(number);
            let Some(patch) = self.instruments[number].as_ref() else {
                continue;
            };
            match patch.worked {
                Worked::Silent => {}
                Worked::RanAway => self.recover(number),
                Worked::Sounded => {
                    let sides = (&patch.buffer[..frames], &patch.right_buffer()[..frames]);
                    self.mixers.add(sides, patch.placing);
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
