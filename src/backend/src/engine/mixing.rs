// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the engine renders a block: the sampler's part and the built-in instruments, worked out on one thread or shared among the helpers, then each turned by its fade's gain and mixed in their order.

use llamatron_midi::{control, CONTROL_CHANGE, KIND_MASK};

use super::fading::FadeGain;
use super::metering::{MeteredOutput, OutputTap};
use super::plugin_slot::SpanRequest;
use super::recording::RecordedSource;
use super::{
    AudioEngine, MidiEvent, MidiTarget, Rendering, Trash, FEWEST_SHARED, SHARED_FOR_SECONDS,
    SHARED_FROM_SHARE,
};
use crate::constants::audio::STEREO;
use crate::constants::wire::event::NOTE_ON;
use crate::fluid::fluid_channel;
use crate::instrument::patch::{BlockOutcome, Chunk};
use crate::mixers::{Mixers, OutsideSound};

/// The gains an outside sound's sides and a mixer's are copied at, their levels being set already.
const UNTURNED: (f32, f32) = (1.0, 1.0);

impl AudioEngine {
    /// The mix of the chunk starting at a sample into its two channels, as long as the shorter: each span it reaches into
    /// worked out once, whole, the samples past the chunk's end waiting for the next.
    pub fn render(&mut self, start: i64, left: &mut [f32], right: &mut [f32]) {
        let frames = left.len().min(right.len());
        let mut done = 0;
        while done < frames {
            let sample = start + done as i64;
            let span_start = self.worked.start_of(sample);
            if self.worked.start != Some(span_start) {
                self.work_out_span(span_start);
                self.worked.start = Some(span_start);
            }
            done += self.worked.write(sample, &mut left[done..frames], &mut right[done..frames]);
        }
    }

    /// Work out the mix of the span starting at a sample, every event due in it begun on its sample, its two channels
    /// made safe together.
    fn work_out_span(&mut self, start: i64) {
        let frames = self.worked.left.len();
        self.work_out_built_in(start, frames);
        self.render_outside(start, frames);
        self.mixers.clear(frames);
        self.mix_instruments(frames);
        self.throw_away_ended();
        self.mix_fluid();
        self.mix_plugins(frames);
        self.mix_inputs(start, frames);
        self.mixers.finish(&mut self.worked.left, &mut self.worked.right);
        self.tap_mixer(frames);
        self.counts.voices = self.voice_count() as u64;
        self.counts.failures = self.workers.failures();
        self.guard.guard(&mut self.worked.left, &mut self.worked.right);
        if let Some(recording) = self.recording.as_mut() {
            recording.copy(RecordedSource::Mix, start, (&self.worked.left, &self.worked.right));
        }
    }

    /// Copy what a mixer sent out in the chunk just finished, while the meter is on a mixer.
    fn tap_mixer(&mut self, frames: usize) {
        let Some(tap) = self.tap.as_mut() else { return };
        if let Some(mixer) = tap.mixer() {
            tap.copy(self.mixers.sides(mixer, frames), UNTURNED);
        }
    }

    /// The outside sounds' part of the chunk: each MIDI message due in it handed to what plays it at its sample.
    /// FluidSynth renders into its block up to each of its messages' samples, the message played there, then on to the
    /// next, so that each lands on its sample to FluidSynth's own block of 64; a plugin gathers its messages at their
    /// samples, then works the span out. A fade's gain is taken by its channel's, its plugin's or its sound input's gain
    /// and never reaches FluidSynth or the plugin; a sound input is sent nothing else that plays.
    pub(super) fn render_outside(&mut self, start: i64, frames: usize) {
        let end = start + frames as i64;
        self.fluid_block.clear(frames);
        let mut done = 0;
        while self.midi.peek().is_some_and(|event| event.sample < end) {
            let Some(event) = self.midi.pop() else { break };
            if self.take_fade(&event) {
                continue;
            }
            let place = ((event.sample - start).max(0) as usize).min(frames);
            let bytes = [event.status, event.first, event.second];
            match event.target {
                MidiTarget::FluidSynth(port) => {
                    let Some(fluid) = self.fluid.as_mut() else { continue };
                    fluid.render(&mut self.fluid_block, done, place);
                    done = done.max(place);
                    fluid.play(fluid_channel(port, event.channel()), bytes);
                }
                MidiTarget::Plugin(slot) => {
                    if let Some(plugin) = self.plugins.get_mut(slot).and_then(Option::as_mut) {
                        plugin.take_event(place, bytes);
                    }
                }
                MidiTarget::Input(_) => {}
            }
        }
        if let Some(fluid) = self.fluid.as_mut() {
            fluid.render(&mut self.fluid_block, done, frames);
        }
        let (tempo, rate, rendering) = (self.tempo, self.rate, self.rendering);
        for plugin in self.plugins.iter_mut().flatten() {
            plugin.work_out(SpanRequest { start, frames, tempo, rate, rendering });
        }
    }

    /// Each FluidSynth channel's two sides into the mix.
    fn mix_fluid(&mut self) {
        if self.fluid.is_none() {
            return;
        }
        let mut mix = OutsideMix { mixers: &mut self.mixers, tap: self.tap.as_deref_mut() };
        for (channel, gain) in self.fluid_gains.iter_mut().enumerate() {
            let sides = self.fluid_block.channel_mut(channel);
            mix.add(OutsideSound::FluidChannel(channel), gain, sides);
        }
    }

    /// Each plugin's two sides into the mix.
    fn mix_plugins(&mut self, frames: usize) {
        let mut mix = OutsideMix { mixers: &mut self.mixers, tap: self.tap.as_deref_mut() };
        for (slot, plugin) in self.plugins.iter_mut().enumerate() {
            let Some(plugin) = plugin.as_mut() else { continue };
            let sides = plugin.sides_mut(frames);
            mix.add(OutsideSound::Plugin(slot), &mut self.plugin_gains[slot], sides);
        }
    }

    /// Each sound input's two sides, worked out for the span starting at a sample, into the mix; what is recorded of one
    /// copied before its effects.
    fn mix_inputs(&mut self, start: i64, frames: usize) {
        let mut mix = OutsideMix { mixers: &mut self.mixers, tap: self.tap.as_deref_mut() };
        for (slot, input) in self.inputs.iter_mut().enumerate() {
            let Some(input) = input.as_mut() else { continue };
            input.work_out(start, frames, self.heard);
            mix.tell_input_peaks(slot, input.peaks(frames));
            let (left, right) = input.sides_mut(frames);
            if let Some(recording) = self.recording.as_mut() {
                recording.copy(RecordedSource::Input(slot), start, (left, right));
            }
            mix.add(OutsideSound::Input(slot), &mut self.input_gains[slot], (left, right));
        }
    }

    /// The built-in instruments' work for the chunk, each event due in it begun on its sample, a note whose hand lands
    /// before it taken twice, at the landing and at its own sample; shared among the helper threads when the work is
    /// heavy.
    pub(super) fn work_out_built_in(&mut self, start: i64, frames: usize) {
        let end = start + frames as i64;
        self.chunk = Chunk { start, frames };
        while self.events.peek().is_some_and(|event| event.due() < end) {
            let Some(mut event) = self.events.pop() else {
                break;
            };
            if event.lands_before > 0 {
                self.land(&mut event, start);
                self.events.push(event);
                continue;
            }
            if event.sample < start {
                if event.kind == NOTE_ON {
                    self.counts.late += 1;
                }
                event.sample = start;
            }
            self.begin(event);
        }
        self.choose_told_instrument();
        let busy = self.instruments.iter().flatten().filter(|patch| patch.is_busy()).count();
        let shares = self.shares || self.rendering == Rendering::Offline;
        if shares && busy >= FEWEST_SHARED && self.workers.helpers() > 0 {
            self.work_out_shared(start, frames);
        } else {
            for patch in self.instruments.iter_mut().flatten() {
                self.workers.work_out_one(patch, start, frames);
            }
        }
        let budget = frames as f64 / self.rate;
        let work: f64 = self.instruments.iter().flatten().map(|patch| patch.work_seconds).sum();
        if work > budget * SHARED_FROM_SHARE {
            self.shares = true;
            self.light_seconds = 0.0;
        } else {
            self.light_seconds += budget;
            self.shares = self.shares && self.light_seconds < SHARED_FOR_SECONDS;
        }
    }

    /// Have the instrument whose output is shown tell its newest note, and no other.
    fn choose_told_instrument(&mut self) {
        let tap = self.tap.as_ref();
        for (number, patch) in self.instruments.iter_mut().enumerate() {
            let is_shown = tap.is_some_and(|tap| tap.is_on(MeteredOutput::Instrument(number)));
            if let Some(patch) = patch {
                patch.set_tells_note(is_shown);
            }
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
            if !patch.is_busy() {
                self.workers.work_out_one(&mut patch, start, frames);
                self.instruments[number] = Some(patch);
                continue;
            }
            match self.workers.hand_out(patch) {
                Ok(()) => handed.push(number),
                Err(mut patch) => {
                    self.workers.work_out_one(&mut patch, start, frames);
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

    /// Mix the instruments' worked-out blocks, each turned by its fade's gain, into their submixers in their order, so
    /// that the mix is the same however they were worked out: a runaway recovered, a silent one passed over, its gain
    /// standing at its level, and every spent hit thrown away.
    pub(super) fn mix_instruments(&mut self, frames: usize) {
        for number in 0..self.instruments.len() {
            self.throw_away_spent(number);
            let Some(patch) = self.instruments[number].as_mut() else {
                continue;
            };
            let output = MeteredOutput::Instrument(number);
            if let Some(tap) = self.tap.as_mut().filter(|tap| tap.is_on(output)) {
                tap.tell_note(patch.sounding_note());
            }
            match patch.worked {
                BlockOutcome::Silent => {
                    self.instrument_gains[number].rest();
                    patch.rest_levels();
                }
                BlockOutcome::RanAway => self.recover(number),
                BlockOutcome::Sounded => {
                    let (left, right) = patch.sides_mut(frames);
                    self.instrument_gains[number].apply(left, right);
                    patch.mix_into(&mut self.mixers, frames);
                    if let Some(tap) = self.tap.as_mut().filter(|tap| tap.is_on(output)) {
                        patch.copy_to(tap, frames);
                    }
                }
            }
        }
    }

    /// Every fade's gain heading back to full, as stopping everything and silence do.
    pub(crate) fn return_gains_to_full(&mut self) {
        let gains = self.instrument_gains.iter_mut().chain(self.fluid_gains.iter_mut());
        for gain in gains.chain(self.plugin_gains.iter_mut()).chain(self.input_gains.iter_mut()) {
            gain.return_to_full();
        }
    }

    /// Throw away the hits of an instrument's drum voices that ended, off the audio thread.
    pub(super) fn throw_away_spent(&mut self, number: usize) {
        loop {
            let Some(hit) = self.instruments[number].as_mut().and_then(|patch| patch.spent.pop())
            else {
                return;
            };
            self.throw_away(Trash::Hit(hit));
        }
    }

    /// Silence a runaway instrument: its notes dropped and its filters and effects back at rest.
    pub(super) fn recover(&mut self, number: usize) {
        self.counts.runaways += 1;
        self.guard.fault();
        self.drop_voices(number);
        if let Some(patch) = self.instruments[number].as_mut() {
            patch.reset();
        }
    }
}

impl AudioEngine {
    /// Whether a MIDI message is a part of a fade's gain, which the gain of its FluidSynth channel, its plugin or its
    /// sound input then takes.
    fn take_fade(&mut self, event: &MidiEvent) -> bool {
        if event.status & KIND_MASK != CONTROL_CHANGE {
            return false;
        }
        let gain = match event.target {
            MidiTarget::FluidSynth(port) => {
                self.fluid_gains.get_mut(fluid_channel(port, event.channel()))
            }
            MidiTarget::Plugin(slot) => self.plugin_gains.get_mut(slot),
            MidiTarget::Input(slot) => self.input_gains.get_mut(slot),
        };
        gain.is_some_and(|gain| set_fade(gain, event))
    }
}

/// What an outside sound is mixed into: the song's mixers, and the meter's copy of one output while something shows it.
struct OutsideMix<'a> {
    mixers: &'a mut Mixers,
    tap: Option<&'a mut OutputTap>,
}

impl OutsideMix<'_> {
    /// A sound's two sides, turned by its fade's gain, through its instrument's effects into the submixer its instrument
    /// chose.
    fn add(
        &mut self,
        sound: OutsideSound,
        gain: &mut FadeGain,
        (left, right): (&mut [f32], &mut [f32]),
    ) {
        gain.apply(left, Some(&mut *right));
        self.mixers.shape_outside(sound, left, right);
        self.mixers.add_outside(sound, (left, right));
        if let Some(tap) = self.tap_on(sound) {
            tap.copy((left, right), UNTURNED);
        }
    }

    /// The loudest samples of an audio input told to the meter, while it shows what comes in on that input.
    fn tell_input_peaks(&mut self, slot: usize, peaks: [f32; STEREO]) {
        if let Some(tap) = self.tap_on(OutsideSound::Input(slot)) {
            tap.tell_input_peaks(peaks);
        }
    }

    /// The meter's tap, where it is on a sound.
    fn tap_on(&mut self, sound: OutsideSound) -> Option<&mut OutputTap> {
        self.tap.as_deref_mut().filter(|tap| tap.is_on(MeteredOutput::Outside(sound)))
    }
}

/// Whether a control change is a part of a fade's gain, set on the gain where it is.
fn set_fade(gain: &mut FadeGain, event: &MidiEvent) -> bool {
    match event.first {
        control::FADE_COARSE => gain.set_coarse(f64::from(event.second)),
        control::FADE_FINE => gain.set_fine(f64::from(event.second)),
        _ => return false,
    }
    true
}
