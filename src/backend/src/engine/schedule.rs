// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the engine takes what it is sent: instruments, the sampler, notes and MIDI events scheduled at their samples, and what is forgotten or silenced.

use std::collections::BinaryHeap;

use llamatron_synthesis::dsp::PlaySeed;

use super::fading::FadeGain;
use super::metering::OutputTap;
use super::plugin_slot::PluginSlot;
use super::recording::RecordingTap;
use super::{AudioEngine, EngineEvent, InstrumentChange, MidiEvent, MidiTarget, Trash};
use crate::constants::wire::event::NOTE_ON;
use crate::fluid::Fluid;
use crate::input::slot::{HeardTime, InputSlot};
use crate::instrument::patch::Patch;
use crate::mixers::Mixers;

impl AudioEngine {
    /// Take a new play's seed, which every instrument and the mixers put in place after it are seeded with.
    pub fn set_play_seed(&mut self, seed: PlaySeed) {
        self.play_seed = seed;
    }

    /// Make some instruments' changes together, before the next span, so that no two of them play one plugin.
    pub(crate) fn change_instruments(&mut self, mut changes: Vec<InstrumentChange>) {
        for change in &mut changes {
            match change.patch.take() {
                Some(patch) => self.set_instrument(change.number, patch),
                None => self.end_instrument(change.number),
            }
        }
        self.throw_away(Trash::InstrumentChanges(changes));
    }

    /// End an instrument that the song no longer plays: it is thrown away once it is silent.
    fn end_instrument(&mut self, number: usize) {
        if let Some(patch) = self.instruments.get_mut(number).and_then(Option::as_mut) {
            patch.end();
        }
    }

    /// Throw away each ended instrument that has come to silence, its number's fade back at full for the next there.
    pub(super) fn throw_away_ended(&mut self) {
        for number in 0..self.instruments.len() {
            let ended = self.instruments[number].take_if(|patch| patch.has_ended());
            if let Some(ended) = ended {
                self.instrument_gains[number] = FadeGain::new(self.rate);
                self.throw_away(Trash::Patch(ended));
            }
        }
    }

    /// Put an instrument in place, its old self thrown away; its sounding notes play on with the new one.
    pub fn set_instrument(&mut self, number: usize, mut patch: Box<Patch>) {
        let Some(slot) = self.instruments.get_mut(number) else {
            return;
        };
        patch.seed_unit(number, self.play_seed);
        patch.set_plugin_reserve(self.plugin_reserve);
        if let Some(old) = slot.as_mut() {
            patch.carry_memory(old);
            // The sounding notes play on with the new instrument, as many as it has room for, the audio thread making and
            // freeing nothing.
            let mut playing = std::mem::take(&mut patch.playing);
            let mut carried = std::mem::take(&mut old.playing);
            playing.take_over(&mut carried, &mut |voice| patch.carry(voice, old));
            patch.playing = playing;
            old.playing = carried;
        }
        if let Some(old) = slot.replace(patch) {
            self.throw_away(Trash::Patch(old));
        }
    }

    /// Put the song's mixers in place, the old ones thrown away, their effects going on from the old ones'.
    pub(crate) fn set_mixers(&mut self, mut mixers: Box<Mixers>) {
        mixers.seed(self.play_seed);
        mixers.set_plugin_reserve(self.plugin_reserve);
        mixers.carry(&mut self.mixers);
        let old = std::mem::replace(&mut self.mixers, mixers);
        self.throw_away(Trash::Mixers(old));
    }

    /// Put FluidSynth in place, its old self thrown away.
    pub(crate) fn set_fluid(&mut self, fluid: Box<Fluid>) {
        if let Some(old) = self.fluid.replace(fluid) {
            self.throw_away(Trash::Fluid(old));
        }
    }

    /// Copy the output a tap is on from now on, or none; the tap before it thrown away.
    pub(crate) fn set_tap(&mut self, tap: Option<Box<OutputTap>>) {
        if let Some(old) = std::mem::replace(&mut self.tap, tap) {
            self.throw_away(Trash::Tap(old));
        }
    }

    /// Hear every plugin, a synth's or an effect's, so many spans later than it is asked for its sound, live, from now
    /// on, with those put in place later.
    pub(crate) fn set_plugin_reserve(&mut self, spans: usize) {
        if spans == self.plugin_reserve {
            return;
        }
        self.plugin_reserve = spans;
        for patch in self.instruments.iter_mut().flatten() {
            patch.set_plugin_reserve(spans);
        }
        self.mixers.set_plugin_reserve(spans);
        for plugin in self.plugins.iter_mut().flatten() {
            plugin.set_reserve(spans);
        }
    }

    /// Put a plugin in a slot, or empty the slot; what was there before thrown away, its MIDI still to play with it.
    pub(crate) fn set_plugin(&mut self, slot: usize, mut plugin: Option<Box<PluginSlot>>) {
        let Some(place) = self.plugins.get_mut(slot) else {
            return;
        };
        if let Some(plugin) = plugin.as_mut() {
            plugin.set_reserve(self.plugin_reserve);
        }
        if let Some(old) = std::mem::replace(place, plugin) {
            self.throw_away(Trash::Plugin(old));
        }
        self.forget_midi(MidiTarget::Plugin(slot), i64::MIN);
    }

    /// Put a sound input in a slot, or empty the slot; what was there before thrown away.
    pub(crate) fn set_input(&mut self, slot: usize, input: Option<Box<InputSlot>>) {
        let Some(place) = self.inputs.get_mut(slot) else {
            return;
        };
        if let Some(old) = std::mem::replace(place, input) {
            self.throw_away(Trash::Input(old));
        }
    }

    /// Take the moment a sample is heard at, which the sound inputs are read by.
    pub(crate) fn set_heard_time(&mut self, heard: HeardTime) {
        self.heard = heard;
    }

    /// Record what a tap is on from now on, or nothing; the recording before it ended.
    pub(crate) fn set_recording(&mut self, tap: Option<Box<RecordingTap>>) {
        if let Some(old) = std::mem::replace(&mut self.recording, tap) {
            self.throw_away(Trash::Recording(old));
        }
    }

    /// Schedule a MIDI message for FluidSynth or a plugin at an exact sample.
    pub(crate) fn schedule_midi(&mut self, mut event: MidiEvent) {
        if !self.rendering.has_room_after(self.midi.len()) {
            self.counts.dropped_notes += 1;
            return;
        }
        self.order += 1;
        event.order = self.order;
        self.midi.push(event);
    }

    /// Take back every MIDI message for FluidSynth or a plugin still to play from a sample on, as a MIDI port's flush
    /// does.
    pub(crate) fn forget_midi(&mut self, target: MidiTarget, sample: i64) {
        self.midi.retain(|event| event.target != target || event.sample < sample);
    }

    /// How many samples before a note the hand that plays it lands, as its instrument says; none for any other event,
    /// and where the note's place has no instrument.
    fn lands_before(&self, event: &EngineEvent) -> u32 {
        let instrument = self.instruments.get(event.instrument).and_then(Option::as_ref);
        let instrument = instrument.filter(|_| event.kind == NOTE_ON);
        instrument.map_or(0, |patch| patch.lands_before(&event.details.marks.style))
    }

    /// Schedule an event at an exact sample.
    pub fn schedule(&mut self, mut event: EngineEvent) {
        if !self.rendering.has_room_after(self.events.len()) {
            self.counts.dropped_notes += 1;
            self.throw_away_hit(event.hit.take());
            return;
        }
        self.order += 1;
        event.order = self.order;
        event.lands_before = self.lands_before(&event);
        self.events.push(event);
    }

    /// Take back every event still to play from a sample on, of the instruments numbered first to last.
    pub(crate) fn forget(&mut self, first: usize, last: usize, sample: i64) {
        let mut kept = std::mem::take(&mut self.events).into_vec();
        let mut place = 0;
        while place < kept.len() {
            let event = &kept[place];
            if (first..=last).contains(&event.instrument) && event.sample >= sample {
                self.throw_away_hit(kept.swap_remove(place).hit);
            } else {
                place += 1;
            }
        }
        self.events = BinaryHeap::from(kept);
    }

    /// Forget every event, stop every voice at once, return every fade's gain to full, and clear the output's latch.
    pub(crate) fn silence(&mut self) {
        self.return_gains_to_full();
        let mut events = std::mem::take(&mut self.events).into_vec();
        for event in events.drain(..) {
            self.throw_away_hit(event.hit);
        }
        self.events = BinaryHeap::from(events);
        for number in 0..self.instruments.len() {
            self.drop_voices(number);
        }
        self.midi.clear();
        if let Some(fluid) = self.fluid.as_mut() {
            fluid.silence();
        }
        for plugin in self.plugins.iter_mut().flatten() {
            plugin.silence();
        }
        self.guard.clear();
    }
}
