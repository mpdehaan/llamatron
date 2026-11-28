// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The engine: notes scheduled at exact samples, played by the instruments' voices, mixed a chunk at a time and made safe.
//!
//! Everything here counts samples from the start of the stream, so that a note's place is a whole number and never
//! drifts; a note begins on its exact sample within its chunk, so a song's timing is as exact as the clock it was
//! scheduled by, whatever the chunk size. The engine is owned by the audio callback (or by the offline render, which plays
//! it the same way into a file) and allocates nothing while it plays: everything it holds is made ahead, and what it lets
//! go of is handed to the housekeeper to free, never freed in the callback.

pub mod safety;

use std::cmp::Ordering;
use std::collections::BinaryHeap;

#[cfg(test)]
use llamatron_names::spec;
use safety::OutputGuard;

use crate::drums::Hit;
use crate::fluid::Fluid;
use crate::instrument::patch::{Patch, Voice};

/// The channels FluidSynth renders into, left and right, interleaved; and a velocity's top, by which a note's velocity
/// becomes a share.
const STEREO: usize = 2;
const VELOCITY_TOP: f64 = 127.0;

/// The most frames a chunk of audio holds, which every buffer that a chunk fills is made for.
pub const MOST_FRAMES: usize = 8192;
/// The tempo a song is taken to play at until it says, in quarter notes a minute, and a minute's seconds, which turn a
/// tempo into a beat's length.
pub const FIRST_TEMPO: f64 = 120.0;
pub const SECONDS_A_MINUTE: f64 = 60.0;

pub const NOTE_ON: i64 = 0;
pub const NOTE_OFF: i64 = 1;
/// How far after a note's start its last note's end may fall and still count as ending first, not overlapping.
const OVERLAP_TOLERANCE_SECONDS: f64 = 0.003;
pub const ALL_OFF: i64 = 2;
pub const FORGET: i64 = 3;
pub const SCENE_STARTED: i64 = 4;
/// A MIDI CC for an instrument: its number in the pitch's place, its value, 0 to 127, in the velocity's.
pub const CONTROL: i64 = 5;
/// The song's tempo for an instrument's LFOs that follow it, sent in two parts as two MIDI values can carry it: its tenths
/// of a quarter note a minute, the coarse part (the tenths over 128) first, then the fine (the rest), each in the
/// velocity's place.
pub const TEMPO_COARSE: i64 = 6;
pub const TEMPO_FINE: i64 = 7;
/// Playback of an instrument starting from silence, and stopping: its LFOs run only between, and On play ones start
/// from zero.
pub const PLAY_STARTED: i64 = 8;
pub const PLAY_STOPPED: i64 = 9;
/// What a tempo's two parts are counted in: 128 fine steps to a coarse one, and tenths of a quarter note a minute.
const TEMPO_PART: f64 = 128.0;
const TEMPO_TENTHS: f64 = 10.0;
pub const MOST_INSTRUMENTS: usize = 1024;
pub const MOST_VOICES: usize = 512;
pub const MOST_EVENTS: usize = 1 << 16;

/// What the engine lets go of, for the housekeeper to free off the audio thread; nothing reads it, it is only dropped.
pub enum Trash {
    Hit(Hit),
    Patch(Box<Patch>),
    Fluid(Box<Fluid>),
}

/// A MIDI message for FluidSynth at its sample.
pub struct MidiEvent {
    pub sample: i64,
    pub order: u64,
    pub status: u8,
    pub first: u8,
    pub second: u8,
}

impl PartialEq for MidiEvent {
    fn eq(&self, other: &Self) -> bool {
        (self.sample, self.order) == (other.sample, other.order)
    }
}

impl Eq for MidiEvent {}

impl PartialOrd for MidiEvent {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for MidiEvent {
    // Reversed, so that the heap's top is the earliest message, those of one sample in the order they came.
    fn cmp(&self, other: &Self) -> Ordering {
        (other.sample, other.order).cmp(&(self.sample, self.order))
    }
}

/// Where the engine puts what it lets go of: the housekeeper's queue, or nowhere (offline, where freeing is harmless).
pub type Bin = Option<rtrb::Producer<Trash>>;

/// One event at its sample.
pub struct Event {
    pub sample: i64,
    pub order: u64,
    pub kind: i64,
    pub instrument: usize,
    pub pitch: f64,
    pub velocity: f64,
    pub hit: Option<Hit>,
}

impl Event {
    /// A note's end comes before a note's start on one sample, then the order they arrived in.
    fn key(&self) -> (i64, bool, u64) {
        (self.sample, self.kind != NOTE_OFF, self.order)
    }
}

impl PartialEq for Event {
    fn eq(&self, other: &Self) -> bool {
        self.key() == other.key()
    }
}

impl Eq for Event {}

impl PartialOrd for Event {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Event {
    // Reversed, so that the heap's top is the earliest event.
    fn cmp(&self, other: &Self) -> Ordering {
        other.key().cmp(&self.key())
    }
}

/// What the engine counts for the tracker's timing statistics.
#[derive(Clone, Copy, Default)]
pub struct Counts {
    pub late: u64,
    pub runaways: u64,
    pub dropped_notes: u64,
    pub voices: u64,
}

pub struct Engine {
    pub rate: f64,
    instruments: Vec<Option<Box<Patch>>>,
    events: BinaryHeap<Event>,
    fluid: Option<Box<Fluid>>,
    midi: BinaryHeap<MidiEvent>,
    fluid_scratch: Vec<f32>,
    pub right_guard: OutputGuard,
    voices: Vec<Voice>,
    order: u64,
    next_voice: u64,
    pub guard: OutputGuard,
    pub counts: Counts,
    bin: Bin,
}

impl Engine {
    pub fn new(rate: f64, bin: Bin) -> Engine {
        Engine {
            rate,
            instruments: (0..MOST_INSTRUMENTS).map(|_| None).collect(),
            events: BinaryHeap::with_capacity(MOST_EVENTS),
            fluid: None,
            midi: BinaryHeap::with_capacity(MOST_EVENTS),
            fluid_scratch: vec![0.0; STEREO * MOST_FRAMES],
            right_guard: OutputGuard::new(rate),
            voices: Vec::with_capacity(MOST_VOICES),
            order: 0,
            next_voice: 0,
            guard: OutputGuard::new(rate),
            counts: Counts::default(),
            bin,
        }
    }

    fn throw_away(&mut self, trash: Trash) {
        if let Some(bin) = &mut self.bin {
            // A full bin frees here, which only a flood of edits could cause.
            let _ = bin.push(trash);
        }
    }

    /// Put an instrument in place, its old self thrown away; its sounding notes play on with the new one.
    pub fn set_instrument(&mut self, number: usize, mut patch: Box<Patch>) {
        let Some(slot) = self.instruments.get_mut(number) else {
            return;
        };
        patch.seed_unit(number);
        if let Some(old) = slot.replace(patch) {
            self.throw_away(Trash::Patch(old));
        }
    }

    /// Put FluidSynth in place, its old self thrown away.
    pub fn set_fluid(&mut self, fluid: Box<Fluid>) {
        if let Some(old) = self.fluid.replace(fluid) {
            self.throw_away(Trash::Fluid(old));
        }
    }

    /// Schedule a MIDI message for FluidSynth at an exact sample.
    pub fn schedule_midi(&mut self, mut event: MidiEvent) {
        if self.midi.len() >= MOST_EVENTS {
            self.counts.dropped_notes += 1;
            return;
        }
        self.order += 1;
        event.order = self.order;
        self.midi.push(event);
    }

    /// Take back every MIDI message for FluidSynth still to play from a sample on, as a MIDI port's flush does.
    pub fn forget_midi(&mut self, sample: i64) {
        self.midi.retain(|event| event.sample < sample);
    }

    /// Count a fault on both channels' guards, so that the latch holds the whole output.
    fn fault(&mut self) {
        self.guard.fault();
        self.right_guard.fault();
    }

    /// Schedule an event at an exact sample.
    pub fn schedule(&mut self, mut event: Event) {
        if self.events.len() >= MOST_EVENTS {
            self.counts.dropped_notes += 1;
            if let Some(hit) = event.hit.take() {
                self.throw_away(Trash::Hit(hit));
            }
            return;
        }
        self.order += 1;
        event.order = self.order;
        self.events.push(event);
    }

    /// Take back every event still to play from a sample on, of the instruments numbered first to last.
    pub fn forget(&mut self, first: usize, last: usize, sample: i64) {
        let mut kept = std::mem::take(&mut self.events).into_vec();
        let mut place = 0;
        while place < kept.len() {
            let event = &kept[place];
            if (first..=last).contains(&event.instrument) && event.sample >= sample {
                let mut gone = kept.swap_remove(place);
                if let Some(hit) = gone.hit.take() {
                    self.throw_away(Trash::Hit(hit));
                }
            } else {
                place += 1;
            }
        }
        self.events = BinaryHeap::from(kept);
    }

    /// Forget every event, stop every voice at once, and clear the output's latch.
    pub fn silence(&mut self) {
        let mut events = std::mem::take(&mut self.events).into_vec();
        for mut event in events.drain(..) {
            if let Some(hit) = event.hit.take() {
                self.throw_away(Trash::Hit(hit));
            }
        }
        self.events = BinaryHeap::from(events);
        while let Some(mut voice) = self.voices.pop() {
            if let Some(hit) = voice.hit.take() {
                self.throw_away(Trash::Hit(hit));
            }
        }
        self.midi.clear();
        if let Some(fluid) = self.fluid.as_mut() {
            fluid.silence();
        }
        self.guard.clear();
        self.right_guard.clear();
    }

    /// The mix of the chunk starting at a sample into its two channels, every event due in it begun on its sample: the
    /// built-in instruments in the middle, FluidSynth's sounds where its General MIDI pans them, each channel made safe.
    pub fn render(&mut self, start: i64, left: &mut [f32], right: &mut [f32]) {
        let frames = left.len().min(right.len()).min(MOST_FRAMES);
        self.render_built_in(start, &mut left[..frames]);
        right[..frames].copy_from_slice(&left[..frames]);
        self.render_fluid(start, &mut left[..frames], &mut right[..frames]);
        self.guard.guard(&mut left[..frames]);
        self.right_guard.guard(&mut right[..frames]);
    }

    /// FluidSynth's part of the chunk, added to both channels: rendered up to each MIDI message's sample, the message played
    /// there, then on to the next, so that each lands on its sample to FluidSynth's own block of 64.
    fn render_fluid(&mut self, start: i64, left: &mut [f32], right: &mut [f32]) {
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

    /// The built-in instruments' mono mix of the chunk.
    fn render_built_in(&mut self, start: i64, mix: &mut [f32]) {
        let frames = mix.len();
        mix.fill(0.0);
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
        for patch in self.instruments.iter_mut().flatten() {
            patch.used = false;
            patch.buffer[..frames].fill(0.0);
            patch.ready(frames);
        }
        self.play_voices(start, frames);
        self.mix_instruments(&mut mix[..frames]);
        self.counts.voices = self.voices.len() as u64;
    }

    fn play_voices(&mut self, start: i64, frames: usize) {
        let mut place = 0;
        while place < self.voices.len() {
            let instrument = self.voices[place].instrument;
            let alive = match self.instruments[instrument].as_mut() {
                Some(patch) => patch.play(&mut self.voices[place], start, frames),
                None => false,
            };
            if alive {
                place += 1;
            } else {
                // Order matters for stealing the oldest, so the voices after it move up.
                let mut voice = self.voices.remove(place);
                if let Some(hit) = voice.hit.take() {
                    self.throw_away(Trash::Hit(hit));
                }
            }
        }
    }

    fn mix_instruments(&mut self, mix: &mut [f32]) {
        let frames = mix.len();
        for number in 0..self.instruments.len() {
            let Some(patch) = self.instruments[number].as_mut() else {
                continue;
            };
            // An instrument with no voice playing still runs while its effects ring, so that a delay's echoes are heard.
            if !patch.used && !patch.rings() {
                continue;
            }
            if safety::is_runaway(&patch.buffer[..frames]) {
                self.recover(number);
                continue;
            }
            patch.finish(frames);
            if safety::is_runaway(&patch.buffer[..frames]) {
                self.recover(number);
                continue;
            }
            let volume = patch.volume as f32;
            for (sample, played) in mix.iter_mut().zip(patch.buffer.iter()) {
                *sample += played * volume;
            }
        }
    }

    /// Silence a runaway instrument: its notes dropped and its filters and effects back at rest.
    fn recover(&mut self, number: usize) {
        self.counts.runaways += 1;
        self.fault();
        let mut place = 0;
        while place < self.voices.len() {
            if self.voices[place].instrument == number {
                let mut voice = self.voices.remove(place);
                if let Some(hit) = voice.hit.take() {
                    self.throw_away(Trash::Hit(hit));
                }
            } else {
                place += 1;
            }
        }
        if let Some(patch) = self.instruments[number].as_mut() {
            patch.reset();
        }
    }

    fn begin(&mut self, mut event: Event) {
        let instrument = event.instrument;
        if self.instruments.get(instrument).is_none_or(Option::is_none) {
            if let Some(hit) = event.hit.take() {
                self.throw_away(Trash::Hit(hit));
            }
            return;
        }
        match event.kind {
            NOTE_ON => self.note_on(event),
            NOTE_OFF => {
                for voice in self.voices.iter_mut() {
                    if voice.instrument == instrument
                        && voice.pitch == event.pitch
                        && voice.release_at.is_none()
                        && voice.hit.is_none()
                    {
                        voice.release_at = Some(event.sample);
                    }
                }
            }
            ALL_OFF => {
                for voice in self
                    .voices
                    .iter_mut()
                    .filter(|voice| voice.instrument == instrument)
                {
                    if voice.hit.is_some() && voice.cut_at.is_none() {
                        voice.cut_at = Some(event.sample);
                    } else if voice.hit.is_none() && voice.release_at.is_none() {
                        voice.release_at = Some(event.sample);
                    }
                }
            }
            SCENE_STARTED => {
                if let Some(patch) = self.instruments[instrument].as_mut() {
                    patch.lfos.scene_started();
                }
            }
            CONTROL => {
                if let Some(patch) = self.instruments[instrument].as_mut() {
                    patch.set_control(event.pitch as usize, event.velocity);
                }
            }
            PLAY_STARTED => {
                if let Some(patch) = self.instruments[instrument].as_mut() {
                    patch.lfos.play_started();
                }
            }
            PLAY_STOPPED => {
                if let Some(patch) = self.instruments[instrument].as_mut() {
                    patch.lfos.play_stopped();
                }
            }
            TEMPO_COARSE => {
                if let Some(patch) = self.instruments[instrument].as_mut() {
                    patch.tempo_coarse = event.velocity;
                }
            }
            TEMPO_FINE => {
                if let Some(patch) = self.instruments[instrument].as_mut() {
                    let tenths = patch.tempo_coarse * TEMPO_PART + event.velocity;
                    patch.set_tempo(tenths / TEMPO_TENTHS);
                }
            }
            _ => {}
        }
    }

    fn note_on(&mut self, mut event: Event) {
        let instrument = event.instrument;
        let Some(mut patch) = self.instruments[instrument].take() else {
            return;
        };
        // A one-voice instrument with Glide on slides to a note that starts while its last is still held, at its Glide
        // time, its envelopes going on, as a monosynth plays legato; a note that starts as the last ends is struck afresh.
        // A one-voice instrument given a chord, its notes starting together, plays its lowest, as a monosynth's low-note
        // priority does: a higher note starting with a lower one is let go, a lower one takes the voice.
        if patch.voices == 1 && patch.drum().is_none() {
            let together = self.voices.iter().any(|voice| {
                voice.instrument == instrument
                    && voice.start == event.sample
                    && voice.pitch <= event.pitch
                    && voice.cut_at.is_none()
            });
            if together {
                if let Some(hit) = event.hit.take() {
                    self.throw_away(Trash::Hit(hit));
                }
                self.instruments[instrument] = Some(patch);
                return;
            }
        }
        if patch.glides && patch.voices == 1 && patch.drum().is_none() {
            let held = self.voices.iter().position(|voice| {
                voice.instrument == instrument
                    && voice.release_at.is_none()
                    && voice.cut_at.is_none()
            });
            if let Some(place) = held {
                let pitch = self.voices[place].pitch;
                if self.end_due_with(instrument, pitch, event.sample) {
                    self.voices[place].release_at = Some(event.sample);
                } else {
                    patch.slide_to(&mut self.voices[place], event.pitch, event.sample);
                    self.instruments[instrument] = Some(patch);
                    return;
                }
            }
        }
        if self.voices.len() >= MOST_VOICES {
            self.counts.dropped_notes += 1;
            if let Some(hit) = event.hit.take() {
                self.throw_away(Trash::Hit(hit));
            }
            self.instruments[instrument] = Some(patch);
            return;
        }
        self.next_voice += 1;
        let mut voice = Voice::new(
            self.next_voice,
            instrument,
            event.pitch,
            event.sample,
            event.velocity / VELOCITY_TOP,
            event.hit.take(),
        );
        // A one-voice instrument struck again while its last note still sounds restrikes in place, from where it was.
        if voice.hit.is_none() && patch.voices == 1 {
            let sounding = self.voices.iter().position(|old| {
                old.instrument == instrument && old.cut_at.is_none() && old.hit.is_none()
            });
            if let Some(place) = sounding {
                patch.begin(&mut voice);
                voice.restrike_from(&self.voices[place]);
                self.voices[place] = voice;
                self.instruments[instrument] = Some(patch);
                return;
            }
        }
        // An instrument whose every voice is busy takes its oldest and restarts it in place for the new note, as an
        // analog polysynth reassigns a voice: its oscillators and filter carry on and its envelopes rise from where
        // they are, with no second voice fading beside it. The voice moves to the end, the newest, so that the next
        // note takes the next oldest.
        if voice.hit.is_none() {
            if let Some(place) = self.oldest_busy_voice(patch.voices, instrument) {
                patch.begin(&mut voice);
                voice.restrike_from(&self.voices[place]);
                self.voices.remove(place);
                self.voices.push(voice);
                self.instruments[instrument] = Some(patch);
                return;
            }
        }
        if voice.hit.is_some() {
            self.cut_drums(&patch, instrument, event.sample);
            patch.lfos.note_on();
        } else {
            patch.begin(&mut voice);
        }
        self.voices.push(voice);
        self.instruments[instrument] = Some(patch);
    }

    /// The voices still sounding, each its number and pitch, in the order they began: what a test of sliding reads.
    pub fn sounding(&self) -> Vec<(u64, f64)> {
        self.voices
            .iter()
            .filter(|voice| voice.cut_at.is_none())
            .map(|voice| (voice.id, voice.pitch))
            .collect()
    }

    /// Whether a held note's end is due with a new note's start, within OVERLAP_TOLERANCE_SECONDS after it, and so taken
    /// out of the queue as having come first. Live, each message's moment becomes a sample by the clock of the audio
    /// callback that takes it, so an end and the next start written for one instant can land a few samples apart, the
    /// end after the start; a note gliding into the next overlaps it by far more, a 128th note.
    fn end_due_with(&mut self, instrument: usize, pitch: f64, sample: i64) -> bool {
        let latest = sample + (OVERLAP_TOLERANCE_SECONDS * self.rate).round() as i64;
        let is_end = |event: &Event| {
            event.kind == NOTE_OFF
                && event.instrument == instrument
                && event.pitch == pitch
                && event.sample <= latest
        };
        if !self.events.iter().any(is_end) {
            return false;
        }
        let mut events = std::mem::take(&mut self.events).into_vec();
        if let Some(place) = events.iter().position(is_end) {
            events.swap_remove(place);
        }
        self.events = BinaryHeap::from(events);
        true
    }

    /// Cut the drum's own last hit, unless its hits overlap, and every hit of its choke group, each fading out.
    fn cut_drums(&mut self, patch: &Patch, instrument: usize, sample: i64) {
        let Some(drum) = patch.drum() else { return };
        for voice in self.voices.iter_mut() {
            if voice.cut_at.is_some() || voice.hit.is_none() {
                continue;
            }
            let same = voice.instrument == instrument && !drum.overlap;
            let other_choke = self
                .instruments
                .get(voice.instrument)
                .and_then(|slot| slot.as_ref())
                .and_then(|other| other.drum())
                .and_then(|other| other.choke);
            let choked =
                drum.choke.is_some() && other_choke == drum.choke && voice.instrument != instrument;
            if same || choked {
                voice.cut_at = Some(sample);
            }
        }
    }

    /// The place of an instrument's oldest sounding voice, where it already sounds as many voices as it may, or None
    /// where it has a voice to spare.
    fn oldest_busy_voice(&self, most: usize, instrument: usize) -> Option<usize> {
        let mine = |voice: &Voice| voice.instrument == instrument && voice.cut_at.is_none();
        let sounding = self.voices.iter().filter(|voice| mine(voice)).count();
        if sounding < most {
            return None;
        }
        self.voices.iter().position(mine)
    }
}

#[cfg(test)]
mod tests {
    use rmpv::Value;

    use super::*;
    use crate::dsp::testing::{RATE, TENTH_SECOND};

    /// The voices a basic test instrument has; its envelopes' quick attack and short release, and its glide, in seconds;
    /// the velocity its notes play at; the notes the tests play, middle C and the C under it; and the chunk the engine
    /// renders.
    const FOUR_VOICES: i64 = 4;
    const QUICK_ATTACK: f64 = 0.001;
    const SHORT_RELEASE: f64 = 0.05;
    const GLIDE_SECONDS: f64 = 0.06;
    const VELOCITY: f64 = 100.0;
    const MIDDLE_C: f64 = 60.0;
    const LOW_C: f64 = 48.0;
    const CHUNK: usize = 128;
    /// Forty chunks, long enough for a note to sound and be released.
    const FORTY_CHUNKS: usize = 40;

    fn basic() -> Box<Patch> {
        basic_with_voices(FOUR_VOICES)
    }

    fn basic_with_voices(voices: i64) -> Box<Patch> {
        let oscillators = Value::Map(vec![
            (spec::TYPE.into(), spec::BASIC.into()),
            (
                spec::OSCILLATORS.into(),
                Value::Array(vec![Value::Array(vec![
                    spec::SAW.into(),
                    0.into(),
                    1.0.into(),
                ])]),
            ),
        ]);
        let envelope = Value::Map(vec![
            (spec::TYPE.into(), spec::ADSR.into()),
            (spec::ATTACK.into(), QUICK_ATTACK.into()),
            (spec::RELEASE.into(), SHORT_RELEASE.into()),
        ]);
        let spec = Value::Map(vec![
            (spec::OSCILLATORS.into(), oscillators),
            (
                spec::ENVELOPES.into(),
                Value::Array(vec![envelope.clone(), envelope.clone(), envelope]),
            ),
            (spec::VOICES.into(), voices.into()),
            (spec::GLIDE.into(), GLIDE_SECONDS.into()),
        ]);
        Box::new(Patch::compiled(&spec, RATE))
    }

    fn note(sample: i64, kind: i64, pitch: f64) -> Event {
        Event {
            sample,
            order: 0,
            kind,
            instrument: 0,
            pitch,
            velocity: VELOCITY,
            hit: None,
        }
    }

    /// A ladder-filtered saw whose Env 2 sweeps a low cutoff through an Env amount, with Disconnect filter on or off.
    fn swept(env_amount: f64, disconnected: bool) -> Vec<f32> {
        swept_with(env_amount, disconnected, Vec::new())
    }

    /// The same, with Mod Matrix routes.
    fn swept_with(env_amount: f64, disconnected: bool, routes: Vec<Value>) -> Vec<f32> {
        let oscillators = Value::Map(vec![
            (spec::TYPE.into(), spec::BASIC.into()),
            (
                spec::OSCILLATORS.into(),
                Value::Array(vec![Value::Array(vec![
                    spec::SAW.into(),
                    0.into(),
                    1.0.into(),
                ])]),
            ),
        ]);
        let envelope = Value::Map(vec![
            (spec::TYPE.into(), spec::ADSR.into()),
            (spec::ATTACK.into(), QUICK_ATTACK.into()),
            (spec::RELEASE.into(), SHORT_RELEASE.into()),
        ]);
        let low_cutoff = 200.0;
        let filter = Value::Map(vec![
            (spec::TYPE.into(), spec::LADDER.into()),
            (spec::CUTOFF.into(), low_cutoff.into()),
            (spec::ENV_AMOUNT.into(), env_amount.into()),
        ]);
        let spec = Value::Map(vec![
            (spec::OSCILLATORS.into(), oscillators),
            (
                spec::ENVELOPES.into(),
                Value::Array(vec![envelope.clone(), envelope.clone(), envelope]),
            ),
            (spec::FILTER.into(), filter),
            (spec::DISCONNECT_FILTER.into(), disconnected.into()),
            (spec::MATRIX.into(), Value::Array(routes)),
        ]);
        let mut engine = Engine::new(RATE, None);
        engine.set_instrument(0, Box::new(Patch::compiled(&spec, RATE)));
        engine.schedule(note(0, NOTE_ON, LOW_C));
        let chunk = 512;
        let (mut left, mut right) = (vec![0.0; chunk], vec![0.0; chunk]);
        engine.render(0, &mut left, &mut right);
        left
    }

    /// With no Env amount, Env2's level is never worked out, and the note sounds exactly as when something else makes it
    /// work Env2 out, here a Mod Matrix route of nothing: the skipped path and the worked one are the same.
    #[test]
    fn an_env2_nothing_hears_is_skipped_without_changing_the_sound() {
        let skipped = swept_with(0.0, false, Vec::new());
        let route = Value::Map(vec![
            (spec::SOURCE.into(), spec::ENV2.into()),
            (spec::VIA.into(), spec::NONE.into()),
            (spec::DESTINATION.into(), spec::PITCH.into()),
            (spec::AMOUNT.into(), 0.0.into()),
        ]);
        let worked = swept_with(0.0, false, vec![route]);
        assert_eq!(skipped, worked);
    }

    /// Disconnect filter unhooks Env 2 from the cutoff: the note sounds as if the Env amount were nothing, and unlike the
    /// same note with Env 2 sweeping the filter open.
    #[test]
    fn disconnect_filter_leaves_the_cutoff_where_the_filter_sets_it() {
        let full_amount = 1.0;
        let disconnected = swept(full_amount, true);
        assert_eq!(disconnected, swept(0.0, false));
        assert_ne!(disconnected, swept(full_amount, false));
    }

    /// A delay's echoes ring out after the last note ends: a short note through a half-second echo is heard again half a
    /// second later, when no voice plays any more.
    #[test]
    fn a_delays_echoes_ring_out_after_the_last_note() {
        let mut spec = Value::Map(Vec::new());
        let oscillators = Value::Map(vec![
            (spec::TYPE.into(), spec::BASIC.into()),
            (
                spec::OSCILLATORS.into(),
                Value::Array(vec![Value::Array(vec![
                    spec::SAW.into(),
                    0.into(),
                    1.0.into(),
                ])]),
            ),
        ]);
        let (quickest_release, echo_seconds, feedback, note_seconds, echo_ends, heard) =
            (0.01, 0.5, 0.5, 0.1, 0.6, 0.01);
        let envelope = Value::Map(vec![
            (spec::TYPE.into(), spec::ADSR.into()),
            (spec::ATTACK.into(), QUICK_ATTACK.into()),
            (spec::RELEASE.into(), quickest_release.into()),
        ]);
        let half_second_tap = Value::Map(vec![
            (spec::SECONDS.into(), echo_seconds.into()),
            (spec::LEVEL.into(), 1.0.into()),
            (spec::ON.into(), true.into()),
        ]);
        let silent_tap = Value::Map(vec![(spec::ON.into(), false.into())]);
        let delay = Value::Map(vec![
            (spec::EFFECT.into(), spec::MULTITAP.into()),
            (spec::SYNC.into(), false.into()),
            (
                spec::TAPS.into(),
                Value::Array(vec![
                    half_second_tap,
                    silent_tap.clone(),
                    silent_tap.clone(),
                    silent_tap,
                ]),
            ),
            (spec::FEEDBACK.into(), feedback.into()),
            (spec::MIX.into(), 1.0.into()),
        ]);
        if let Value::Map(pairs) = &mut spec {
            pairs.push((spec::OSCILLATORS.into(), oscillators));
            pairs.push((
                spec::ENVELOPES.into(),
                Value::Array(vec![envelope.clone(), envelope.clone(), envelope]),
            ));
            pairs.push((spec::EFFECTS.into(), Value::Array(vec![delay])));
        }
        let rate = 48000.0;
        let mut engine = Engine::new(rate, None);
        engine.set_instrument(0, Box::new(Patch::compiled(&spec, rate)));
        let note_ends = (note_seconds * rate) as i64;
        engine.schedule(note(0, NOTE_ON, MIDDLE_C));
        engine.schedule(note(note_ends, NOTE_OFF, MIDDLE_C));
        let chunk = 512;
        let (mut left, mut right) = (vec![0.0; chunk], vec![0.0; chunk]);
        let mut loudest_echo = 0.0f32;
        let echo_from = (echo_seconds * rate) as i64;
        let echo_to = (echo_ends * rate) as i64;
        let mut start = 0;
        while start < (1.0 * rate) as i64 {
            engine.render(start, &mut left, &mut right);
            if start >= echo_from && start < echo_to {
                loudest_echo = left
                    .iter()
                    .fold(loudest_echo, |most, sample| most.max(sample.abs()));
            }
            start += chunk as i64;
        }
        assert!(loudest_echo > heard, "the echo is heard: {loudest_echo}");
    }

    #[test]
    fn a_note_begins_on_its_exact_sample() {
        let mut engine = Engine::new(RATE, None);
        engine.set_instrument(0, basic());
        let (begins, settled) = (70, 72);
        engine.schedule(note(begins, NOTE_ON, MIDDLE_C));
        let mut mix = vec![0.0; CHUNK];
        let mut right = vec![0.0; CHUNK];
        engine.render(0, &mut mix, &mut right);
        // The guard's high pass lets nothing through before the note, and the note sounds from its sample.
        assert!(mix[..begins as usize].iter().all(|sample| *sample == 0.0));
        assert!(mix[settled as usize..].iter().any(|sample| *sample != 0.0));
    }

    #[test]
    fn a_released_note_falls_silent_and_its_voice_is_freed() {
        let mut engine = Engine::new(RATE, None);
        engine.set_instrument(0, basic());
        engine.schedule(note(0, NOTE_ON, MIDDLE_C));
        engine.schedule(note(TENTH_SECOND as i64, NOTE_OFF, MIDDLE_C));
        let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
        let chunks: usize = 200;
        for chunk in 0..chunks {
            engine.render((chunk * CHUNK) as i64, &mut left, &mut right);
        }
        assert_eq!(engine.voices.len(), 0);
    }

    /// A one-voice instrument slides only into a note that overlaps the last: an end that lands a few samples after the
    /// next start, as the live clocks can put it, still strikes the next note afresh, while a gliding note's overlap slides.
    #[test]
    fn a_one_voice_instrument_slides_only_into_a_real_overlap() {
        let (start, next, low, high) = (0, 4800, 48.0, 55.0);
        let sounding_voice = |late: i64| {
            let mut engine = Engine::new(RATE, None);
            engine.set_instrument(0, basic_with_voices(1));
            engine.schedule(note(start, NOTE_ON, low));
            engine.schedule(note(next, NOTE_ON, high));
            engine.schedule(note(next + late, NOTE_OFF, low));
            let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
            for chunk in 0..FORTY_CHUNKS {
                engine.render((chunk * CHUNK) as i64, &mut left, &mut right);
            }
            engine
                .voices
                .iter()
                .filter(|voice| voice.cut_at.is_none())
                .map(|voice| voice.id)
                .max()
        };
        let (jitter, overlap) = (20, 1000);
        let first_voice = Some(1);
        assert_ne!(
            sounding_voice(jitter),
            first_voice,
            "struck afresh on a voice of its own"
        );
        assert_eq!(
            sounding_voice(overlap),
            first_voice,
            "slid on the first note's voice"
        );
    }

    /// A one-voice instrument given a chord plays its lowest note, whichever order the chord's notes arrive in.
    #[test]
    fn a_one_voice_instrument_plays_a_chords_lowest_note() {
        let (low, middle, high) = (48.0, 52.0, 55.0);
        for order in [
            [high, low, middle],
            [low, high, middle],
            [middle, high, low],
        ] {
            let mut engine = Engine::new(RATE, None);
            engine.set_instrument(0, basic_with_voices(1));
            for pitch in order {
                engine.schedule(note(0, NOTE_ON, pitch));
            }
            let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
            engine.render(0, &mut left, &mut right);
            let sounding: Vec<f64> = engine
                .sounding()
                .into_iter()
                .map(|(_, pitch)| pitch)
                .collect();
            assert_eq!(sounding, vec![low], "{order:?}");
        }
    }

    /// A one-voice instrument struck again during its last note's release restrikes in place, its envelope rising from
    /// where it had fallen rather than from silence beside a cut voice, so that it does not click.
    #[test]
    fn a_one_voice_instrument_restruck_rises_from_where_it_was() {
        let mut engine = Engine::new(RATE, None);
        let mut patch = basic_with_voices(1);
        patch.glides = false;
        engine.set_instrument(0, patch);
        let (pitch, released, again) = (60.0, 4800, 4900);
        engine.schedule(note(0, NOTE_ON, pitch));
        engine.schedule(note(released, NOTE_OFF, pitch));
        let a_tone = 2.0;
        engine.schedule(note(again, NOTE_ON, pitch + a_tone));
        let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
        for chunk in 0..FORTY_CHUNKS {
            engine.render((chunk * CHUNK) as i64, &mut left, &mut right);
        }
        assert_eq!(
            engine.voices.len(),
            1,
            "one voice, not a cut one fading beside a new one"
        );
        assert!(
            engine.voices[0].envelope_starts()[0] > 0.0,
            "Env1 rose from where it was"
        );
    }

    /// An instrument whose every voice is busy takes its oldest for a new note and restarts it in place, as an analog
    /// polysynth reassigns a voice: it never sounds more voices than it may, none fades beside the new note, the new
    /// note rises from where the taken voice was, and the next note takes the next oldest.
    #[test]
    fn a_busy_instrument_restarts_its_oldest_voice_in_place() {
        let most = 2;
        let mut engine = Engine::new(RATE, None);
        engine.set_instrument(0, basic_with_voices(most));
        let (first, second, third, fourth) = (60.0, 64.0, 67.0, 71.0);
        let later = 2400;
        engine.schedule(note(0, NOTE_ON, first));
        engine.schedule(note(0, NOTE_ON, second));
        engine.schedule(note(later, NOTE_ON, third));
        engine.schedule(note(later + later, NOTE_ON, fourth));
        let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
        for chunk in 0..FORTY_CHUNKS {
            engine.render((chunk * CHUNK) as i64, &mut left, &mut right);
        }
        let pitches: Vec<f64> = engine.voices.iter().map(|voice| voice.pitch).collect();
        assert_eq!(
            pitches,
            vec![third, fourth],
            "the oldest taken each time, no voice beside"
        );
        assert!(
            engine
                .voices
                .iter()
                .all(|voice| voice.envelope_starts()[0] > 0.0),
            "each new note rose from where its voice was"
        );
    }
}
