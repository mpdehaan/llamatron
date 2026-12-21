// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A compiled instrument and its sounding notes.
//!
//! A voice of parts runs a sample at a time: its envelopes; the matrix, from the envelopes, the LFOs, its velocity, key and a
//! random value; the oscillator, its pitch moved by glide and the matrix; its filter, its cutoff
//! moved by Env2 through the Env amount, key tracking and the matrix; and the amp, Env1
//! times its velocity, moved by the matrix. A filter is each note's own, or the instrument's, shared by every note and moved
//! by the newest, as a paraphonic synth's is. A low-pass gate is always the note's own, lit by its Trigger, the note's own
//! trigger unless set: in the Filter's place it is the filter, Env2 sweeping none, and in the Amp's place it is the amp,
//! Env1 opening none.
//!
//! A drum instrument's notes replay hits rendered ahead on the reader thread (drums.rs), cutting the last hit unless they
//! overlap, and choking the others of their group.
//!
//! Everything here is compiled on the reader thread; the audio callback only plays, allocating nothing.

pub(crate) mod compile;
pub(crate) mod drum;
pub(crate) mod glide;
pub(crate) mod kit;
pub(crate) mod modular;
pub(crate) mod right;
pub mod voice;
pub(crate) mod voice_list;

use std::ops::Range;

use llamatron_synthesis::drums::HitSamples;
use llamatron_synthesis::dsp::{
    PlaySeed, Random, CENTS_A_SEMITONE, MAX_CC_VALUE, MIDDLE_C, MOST_FRAMES, SEMITONES_AN_OCTAVE,
};
use llamatron_synthesis::effects::chain::EffectChain;
use llamatron_synthesis::effects::knobs::UNMOVED;
use llamatron_synthesis::synth::amp::{AmpLevel, AmpState};
use llamatron_synthesis::synth::envelopes::{
    EnvelopeMemory, NoteTime, ENV1_PLACE, ENV2_PLACE, ENV3_PLACE, ENVELOPE_COUNT,
};
use llamatron_synthesis::synth::filters::{FilterModulation, ENVELOPE_OCTAVES};
use llamatron_synthesis::synth::low_pass_gate::GateStart;
use llamatron_synthesis::synth::matrix::{DestinationSums, KnobRoute, SourceValues};
use llamatron_synthesis::synth::modulators::snail::WEIGHTED_COUNT;
use llamatron_synthesis::synth::modulators::{self, LfoBank, LFO_COUNT};
use llamatron_synthesis::synth::oscillators::source::{SourceSpan, SOURCE_SPAN};
use llamatron_synthesis::synth::oscillators::{
    self, OscillatorModulation, SampledNote, OWN_OSCILLATORS,
};

use crate::engine::safety::is_runaway;
use crate::instrument::patch::glide::Glide;
use crate::instrument::patch::kit::{Drums, StereoGains};
use crate::instrument::patch::modular::PartsVoice;
use crate::instrument::patch::right::RightChannel;
use crate::instrument::patch::voice::{Voice, AMP_GATE, FILTER_GATE};
use crate::instrument::patch::voice_list::VoiceList;
use crate::mixers::MixerSend;

const MOST_AMP: f64 = 2.0;
const CUT_FADE_SECONDS: f64 = 0.003;
/// What the random numbers an instrument's notes draw start from, before the instrument's seed moves it.
const NOTES_SEED: u64 = 101;
/// How soon after a note's end the next must start to join it, where an instrument's notes that touch are one held
/// note.
const JOIN_SECONDS: f64 = 0.03;
pub(crate) const LONGEST_RING_SECONDS: f64 = 30.0;
pub(crate) const VELOCITY_STEP: i64 = 8;

/// What an instrument plays: a voice of parts, or drums whose hits stand in for its oscillators in a voice of parts.
pub(crate) enum CompiledSound {
    Modular(Box<PartsVoice>),
    Drums(Drums, Box<PartsVoice>),
}

impl CompiledSound {
    /// The voice of parts its notes or its hits play through.
    pub(crate) fn modular(&self) -> &PartsVoice {
        match self {
            CompiledSound::Modular(modular) | CompiledSound::Drums(_, modular) => modular,
        }
    }

    pub(crate) fn modular_mut(&mut self) -> &mut PartsVoice {
        match self {
            CompiledSound::Modular(modular) | CompiledSound::Drums(_, modular) => modular,
        }
    }
}

/// A compiled instrument.
pub struct Patch {
    pub(crate) sound: CompiledSound,
    /// Its volume, and the submixer and pan it plays into.
    pub placing: MixerSend,
    pub(crate) voices: usize,
    /// Whether a one-voice instrument slides into a note that overlaps the last, as a glided step does; when off, every
    /// note is struck afresh.
    pub(crate) glides: bool,
    glide: Glide,
    pub(crate) effects: EffectChain,
    pub(crate) knob_routes: Vec<KnobRoute>,
    pub lfos: LfoBank,
    pub buffer: Vec<f32>,
    /// What the other voices have added, while a fading voice is worked out alone.
    set_aside: Vec<f32>,
    pub(crate) right: Option<Box<RightChannel>>,
    pub(crate) used: bool,
    /// How many more samples the effects keep sounding after the last voice ended, so that a delay's echoes ring out.
    pub(crate) tail_left: usize,
    /// Each MIDI CC's last value, from 0 to 1, which the Mod Matrix's CC sources read.
    pub(crate) controls: [f64; CONTROL_COUNT],
    /// The coarse part of a tempo being sent, waiting for its fine part (engine/mod.rs, TEMPO_COARSE).
    pub(crate) tempo_coarse: f64,
    /// The song's tempo as last sent, in quarter notes a minute, none until one is.
    tempo: Option<f64>,
    /// The instrument's sounding voices, in the order they began, with room made when the patch is built so that the
    /// audio thread never makes more: an instrument is worked out whole, its voices with it.
    pub(crate) playing: VoiceList,
    /// The hits of drum voices that ended this block, kept for the engine to throw away off the audio thread, since the
    /// instrument may be worked out on another thread.
    pub(crate) spent: Vec<HitSamples>,
    /// What the instrument's last block came to, and how long it took, in seconds.
    pub(crate) worked: BlockOutcome,
    pub(crate) work_seconds: f64,
    rate: f64,
}

/// What an instrument's block came to: nothing sounded and nothing rang, it ran away and must be recovered, or it
/// sounded and is mixed in.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum BlockOutcome {
    #[default]
    Silent,
    RanAway,
    Sounded,
}

/// How many voices an instrument has room for at once, its held notes, their releases and a drum's ringing hits; a
/// note past them is dropped, as a note past the engine's own limit is.
pub(crate) const MOST_VOICES_AN_INSTRUMENT: usize = 64;

/// How many MIDI CCs there are, and a CC's highest value.
pub(crate) const CONTROL_COUNT: usize = 128;

impl Patch {
    /// Seed what makes the instrument a unit of its own by its number and the play's seed: its filter's parts' spread,
    /// its oscillators' drift and stray, the paths its Snails wander and its LFOs' random steps, its effects' motion and
    /// noise; and the random numbers its notes draw, each note's start phases among them, so that two instruments'
    /// notes starting together start apart.
    pub(crate) fn seed_unit(&mut self, number: usize, play: PlaySeed) {
        let seed = play.mixed(number as u64 + 1);
        self.lfos.seed(seed);
        self.effects.seed(seed);
        let modular = self.sound.modular_mut();
        modular.random = Random::new(NOTES_SEED.wrapping_add(seed));
        if let Some(filter) = modular.filter.as_mut() {
            filter.seed_unit(seed);
        }
        modular.oscillator.seed_unit(seed);
    }

    /// Go on from the memory of the sound an edit replaces, which is thrown away after, as its voices go on from
    /// theirs (carry): its effects' motion and how long they still ring, so that a tail or a held sound goes on after
    /// an edit made once the last note has ended; its LFOs and Snails where they stood, at the song's tempo; each CC's
    /// last value; and the memory of its parts (modular's carry). Only the settings are the edit's.
    pub(crate) fn carry_memory(&mut self, from: &mut Patch) {
        self.effects.carry(&mut from.effects);
        self.tail_left = from.tail_left;
        self.lfos.carry(&from.lfos);
        if let Some(tempo) = from.tempo {
            self.set_tempo(tempo);
        }
        self.controls = from.controls;
        self.tempo_coarse = from.tempo_coarse;
        self.sound.modular_mut().carry(from.sound.modular());
        if let (Some(channel), Some(old)) = (self.right.as_deref_mut(), from.right.as_deref()) {
            channel.carry(old);
        }
    }

    /// Take a MIDI CC's new value, 0 to 127, for the Mod Matrix's CC sources.
    pub fn set_control(&mut self, number: usize, value: f64) {
        if let Some(held) = self.controls.get_mut(number) {
            *held = (value / MAX_CC_VALUE).clamp(0.0, 1.0);
        }
    }

    /// Back to rest after a runaway: filters and effects cleared, so that its next note plays clean.
    pub(crate) fn reset(&mut self) {
        self.effects.reset();
        let modular = self.sound.modular_mut();
        modular.shared.reset();
        modular.whole_amp = AmpState::default();
        modular.right_whole_amp = AmpState::default();
        modular.last_octaves = 0.0;
        modular.last_resonance = 0.0;
        if let Some(channel) = self.right.as_deref_mut() {
            channel.reset();
        }
    }

    /// Whether its notes that touch are one held note, a note starting within JOIN_SECONDS of the last's end taking
    /// its voice on at the new pitch.
    pub fn joins_notes(&self) -> bool {
        self.sound.modular().oscillator.joins_notes()
    }

    /// How many samples a note's release waits for the next note to join it: JOIN_SECONDS where its notes join, else
    /// none.
    pub(crate) fn join_wait(&self) -> i64 {
        if self.joins_notes() {
            (JOIN_SECONDS * self.rate).round() as i64
        } else {
            0
        }
    }

    /// Whether a note rings past its end, by an envelope of its oscillator's own.
    pub(crate) fn rings_out(&self) -> bool {
        match &self.sound {
            CompiledSound::Modular(modular) => modular.rings_out(),
            CompiledSound::Drums(..) => false,
        }
    }

    pub(crate) fn drums(&self) -> Option<&Drums> {
        match &self.sound {
            CompiledSound::Drums(drums, _) => Some(drums),
            CompiledSound::Modular(_) => None,
        }
    }

    /// Ready the patch for a chunk: its LFOs moved on and its shared filter's movement held where the newest note left it.
    pub fn ready(&mut self, frames: usize) {
        if self.lfos.is_on() {
            let noted = self.sound.modular().noted_weights;
            self.lfos.advance(frames, &self.controls, &noted);
        }
        let modular = self.sound.modular_mut();
        let frames = frames.min(MOST_FRAMES);
        modular.shared_octaves[..frames].fill(modular.last_octaves);
        modular.shared_resonance[..frames].fill(modular.last_resonance);
    }

    /// Start a note on a voice made for it.
    pub fn begin(&mut self, voice: &mut Voice) {
        let rate = self.rate;
        self.lfos.note_on();
        let modular = self.sound.modular_mut();
        modular.last_pitch = Some(voice.pitch);
        voice.random = modular.random.between(-1.0, 1.0);
        voice.filter.seed(voice.random);
        voice.right_filter.seed(voice.random);
        let seconds = voice.start as f64 / rate;
        for place in 0..ENVELOPE_COUNT {
            voice.envelopes[place] =
                modular.envelopes[place].start(&mut modular.memory[place], voice.level, seconds);
        }
        for (place, gate) in modular.gates.iter().enumerate() {
            if let Some(gate) = gate {
                let start = GateStart { velocity: voice.level, seconds };
                gate.start(&mut voice.gates[place], &mut modular.gate_memory[place], start);
            }
        }
        modular.oscillator.begin(&mut voice.oscillator, voice.pitch);
        modular.oscillator.free_run(&mut voice.oscillator, voice.random, voice.start as f64 / rate);
        modular.oscillator.begin_among(&mut voice.oscillator, voice.keys_down);
        modular.newest = voice.id;
    }

    /// Ready a voice carried into this sound from another while it sounds, as a live edit swaps an instrument's sound:
    /// each part of a kind the old sound's was not, its oscillators or an envelope, starts afresh for this one, an
    /// envelope rising from where the old one had reached; a part of the same kind goes on as it was, keeping nothing it
    /// worked out from the old sound's settings (the oscillators' carry). Its LFOs, its
    /// randomness and the instrument's memory are left as they are, since no new note is struck.
    pub(crate) fn carry(&self, voice: &mut Voice, from: &Patch) {
        let (new, old) = (self.sound.modular(), from.sound.modular());
        new.oscillator.carry(&mut voice.oscillator);
        if std::mem::discriminant(&new.oscillator) != std::mem::discriminant(&old.oscillator) {
            new.oscillator.begin(&mut voice.oscillator, voice.pitch);
            let began = voice.start as f64 / self.rate;
            new.oscillator.free_run(&mut voice.oscillator, voice.random, began);
        }
        let seconds = voice.start as f64 / self.rate;
        for place in 0..ENVELOPE_COUNT {
            let (part, was) = (&new.envelopes[place], &old.envelopes[place]);
            if std::mem::discriminant(part) == std::mem::discriminant(was) {
                continue;
            }
            // Started without the instrument's memory, so that carrying a note changes nothing another note hears.
            let mut memory = EnvelopeMemory::default();
            let reached = voice.envelopes[place].last;
            let mut state = part.start(&mut memory, voice.level, seconds);
            state.start_level = reached;
            voice.envelopes[place] = state;
        }
    }

    /// Tune a restruck voice's oscillators to the note it now plays, where its type holds the pitch (Pocket's period),
    /// strike them again by whether the other keys were up, and start again the LFOs that each note restarts, since the
    /// restrike carried on from the old note's state.
    pub(crate) fn retune(&self, voice: &mut Voice) {
        self.lfos.restart_in(&mut voice.lfo_cycles);
        let oscillator = &self.sound.modular().oscillator;
        oscillator.retune(&mut voice.oscillator, voice.pitch, oscillators::Sweep::Restarts);
        oscillator.begin_among(&mut voice.oscillator, voice.keys_down);
    }

    /// Slide a held note to a new pitch from a sample, legato, its envelopes going on, and the release it was waiting
    /// for, where it joins the next note, called off.
    pub(crate) fn slide_to(&mut self, voice: &mut Voice, pitch: f64, sample: i64) {
        voice.release_due = None;
        let glided = self.glided(voice, sample as f64);
        voice.glide_from = voice.pitch + glided;
        voice.pitch = pitch;
        voice.glide_at = sample;
        let modular = self.sound.modular_mut();
        let goes_on = oscillators::Sweep::GoesOn;
        modular.oscillator.retune(&mut voice.oscillator, pitch, goes_on);
        modular.last_pitch = Some(pitch);
        modular.newest = voice.id;
    }

    fn glided(&self, voice: &Voice, place: f64) -> f64 {
        if !self.glide.takes_time() {
            return 0.0;
        }
        let distance = voice.glide_from - voice.pitch;
        self.glide.remaining(distance, place - voice.glide_at as f64)
    }

    /// Add a voice's part of the chunk starting at a sample to the patch's buffer, the voice alone, and return whether
    /// it still sounds.
    #[cfg(any(test, feature = "testing"))]
    pub fn play(&mut self, voice: &mut Voice, start: i64, frames: usize) -> bool {
        for within in self.spans(frames) {
            self.run_source(std::iter::once(voice.pitch), start, &within);
            if !self.play_within(voice, start, within) {
                return false;
            }
        }
        true
    }

    /// The spans of a chunk its voices play through together: the whole chunk, or, where the oscillators' type has a
    /// shared source, a span of it at a time, the source worked out before each.
    fn spans(&self, frames: usize) -> impl Iterator<Item = Range<usize>> {
        let span = if self.sound.modular().oscillator.has_shared_source() {
            SOURCE_SPAN
        } else {
            frames.max(1)
        };
        (0..frames.max(1)).step_by(span).map(move |at| at..(at + span).min(frames))
    }

    /// Work out the oscillators' shared source through a span of the chunk starting at a sample, for the keys of the
    /// pitches given, bent by the newest note's pitch modulation.
    fn run_source(&mut self, keys: impl Iterator<Item = f64>, start: i64, within: &Range<usize>) {
        let modular = self.sound.modular_mut();
        let span = SourceSpan {
            at: within.start,
            first: start + within.start as i64,
            count: within.len(),
            bend: modular.newest_bend,
        };
        modular.oscillator.run_source(span, keys);
    }

    /// Add a voice's part of a span of the chunk starting at a sample to the patch's buffer, and return whether it still
    /// sounds.
    fn play_within(&mut self, voice: &mut Voice, start: i64, within: Range<usize>) -> bool {
        let offset = voice.start - start;
        if offset >= within.end as i64 {
            return true;
        }
        let offset = offset.max(within.start as i64) as usize;
        let chunk = BlockSpan { first: start + offset as i64, offset, count: within.end - offset };
        voice.release_when_due(chunk.first + chunk.count as i64);
        self.follow_release(voice, start);
        self.used = true;
        let sounds = match voice.cut_at {
            Some(cut) => self.add_faded(voice, chunk, cut),
            None => self.add_voice(voice, chunk),
        };
        sounds && !voice.silent
    }

    /// Tell the sound of a voice's release once, and cut a voice that has rung too long after it.
    fn follow_release(&mut self, voice: &mut Voice, start: i64) {
        let Some(released) = voice.release_at else {
            return;
        };
        let rate = self.rate;
        if !voice.release_told {
            voice.release_told = true;
            let (began, ended) = (voice.start as f64 / rate, released as f64 / rate);
            tell_release(&mut self.sound, began, ended);
        }
        if voice.cut_at.is_none() && (start - released) as f64 > LONGEST_RING_SECONDS * rate {
            voice.cut_at = Some(start);
        }
    }

    /// Add a voice's part of a chunk to the buffer, a drum's hit played through the voice's parts as an oscillator's
    /// wave is, and return whether it goes on; a hit that has played to its end leaves its voice silent.
    fn add_voice(&mut self, voice: &mut Voice, chunk: BlockSpan) -> bool {
        self.sound_voice(voice, chunk);
        voice.age += chunk.count;
        true
    }

    /// How loud a note's hit is on each side of a kit, or none for any other sound.
    fn sides(&self, pitch: f64) -> Option<StereoGains> {
        self.drums()?.sides(pitch)
    }

    /// Add a voice's part of a chunk as it fades out from the sample it was cut at, and return whether it still sounds.
    /// It is worked out apart from the other voices, so that only it fades.
    fn add_faded(&mut self, voice: &mut Voice, chunk: BlockSpan, cut: i64) -> bool {
        let began = voice.age;
        self.swap_buffers();
        let goes_on = self.add_voice(voice, chunk);
        let fade = (CUT_FADE_SECONDS * self.rate) as i64;
        let first = chunk.first - cut;
        for place in 0..chunk.count {
            let gain = (1.0 - (first + place as i64) as f64 / fade as f64).clamp(0.0, 1.0);
            self.buffer[chunk.offset + place] *= gain as f32;
            if let Some(channel) = self.right.as_deref_mut() {
                channel.buffer[chunk.offset + place] *= gain as f32;
            }
        }
        self.add_set_aside(chunk);
        let played = (voice.age - began) as i64;
        goes_on && first + played - 1 < fade
    }

    /// Set aside what the voices before have added, leaving silent buffers for one voice alone.
    fn swap_buffers(&mut self) {
        self.set_aside.fill(0.0);
        std::mem::swap(&mut self.buffer, &mut self.set_aside);
        if let Some(channel) = self.right.as_deref_mut() {
            channel.set_aside.fill(0.0);
            std::mem::swap(&mut channel.buffer, &mut channel.set_aside);
        }
    }

    /// Take back what was set aside, with the one voice's chunk added to it.
    fn add_set_aside(&mut self, chunk: BlockSpan) {
        std::mem::swap(&mut self.buffer, &mut self.set_aside);
        add_chunk(&mut self.buffer, &self.set_aside, chunk);
        if let Some(channel) = self.right.as_deref_mut() {
            std::mem::swap(&mut channel.buffer, &mut channel.set_aside);
            add_chunk(&mut channel.buffer, &channel.set_aside, chunk);
        }
    }

    // Written the plain way, what a chunk keeps the same as one value and a function for each stage of a sample
    // (the modulators, the oscillator's moves, the filter, the amp), a voice with no filter measured 4.9 µs where it
    // takes 4.6 µs, and the acid engine's 26.7 µs where it takes 26.0 µs, whether or not the stages were forced
    // inline; a voice whose filter or oscillator is costly measured the same.
    #[expect(
        clippy::too_many_lines,
        clippy::cognitive_complexity,
        reason = "the audio thread's per-sample loop, whose state stays in locals across the voice's chunk for speed"
    )]
    fn sound_voice(&mut self, voice: &mut Voice, chunk: BlockSpan) {
        let BlockSpan { first, offset, count } = chunk;
        let rate = self.rate;
        let glide = self.glide;
        // A drum's hit stands in for the oscillators, on each side of a kit as loud as its drum's place there.
        let hit_sides = self.sides(voice.pitch).unwrap_or(StereoGains { left: 1.0, right: 1.0 });
        let hit = voice.hit.clone();
        let modular = self.sound.modular_mut();
        // A hit rings out on its own past its note's end, as an oscillator with an envelope of its own does.
        let rings_out = modular.rings_out() || hit.is_some();
        let lfos = &self.lfos.now;
        let bank = &self.lfos;
        // An LFO that follows the key, or that each note restarts, runs at a phase of the voice's own.
        let frequency = oscillators::frequency_of(voice.pitch);
        let voice_steps: [Option<f64>; LFO_COUNT] =
            std::array::from_fn(|place| bank.voice_step(place, frequency));
        // An LFO+ fading in rises by the voice's own age, so that each note's vibrato eases in from its start.
        let fades = bank.fades();
        let fading = fades.iter().any(|fade| *fade > 0.0);
        let buffer = &mut self.buffer;
        let mut right_channel = self.right.as_deref_mut().filter(|channel| channel.carries_notes());
        let is_newest = voice.id == modular.newest;
        let wants_env2 =
            modular.reads_env2 && (modular.own_filter || is_newest || modular.matrix_reads_env2);
        // What each envelope's level is scaled by to light an amp or a gate: the note's velocity, unless the envelope
        // takes velocity itself.
        let velocity_of: [f64; ENVELOPE_COUNT] = std::array::from_fn(|place| {
            if modular.envelopes[place].takes_velocity() {
                1.0
            } else {
                voice.level
            }
        });
        // The oscillator is needed unless the first gate the sound meets is fed a ping alone.
        let first_gate = modular.gates[FILTER_GATE].as_ref().or(modular.gates[AMP_GATE].as_ref());
        let wants_oscillator = first_gate.is_none_or(|gate| gate.feeds_oscillator);
        // The envelopes' levels with velocity, which light a gate, worked out only where a gate stands, so that the
        // many voices with none pay nothing for it.
        let lit_of = |levels: &[f64; ENVELOPE_COUNT]| -> [f64; ENVELOPE_COUNT] {
            std::array::from_fn(|place| levels[place] * velocity_of[place])
        };
        let mut sources =
            SourceValues { velocity: voice.level, random: voice.random, ..SourceValues::default() };
        // The CCs the matrix reads, as their last messages left them, for the chunk ahead.
        for (place, number) in modular.matrix.controls.iter().enumerate() {
            sources.controls[place] = self.controls[*number as usize];
        }
        let gliding = glide.takes_time() && voice.glide_from != voice.pitch;
        modular.oscillator.choose_band(&mut voice.oscillator, voice.pitch, voice.reach);
        let mut reach: f64 = 0.0;
        let mut last_weights = [[0.0; WEIGHTED_COUNT]; LFO_COUNT];
        let mut last_knobs = UNMOVED;
        let mut last_bend = 0.0;
        for place in 0..count {
            let sample = first + place as i64;
            let note = NoteTime {
                age: (sample - voice.start) as f64 / rate,
                released: voice.release_at.map(|released| (released - voice.start) as f64 / rate),
            };
            let read = EnvelopeQuery { note, wants_env2 };
            envelope_levels(modular, voice, read, &mut sources.envelopes);
            sources.oscillator = voice.last_wave;
            sources.oscs = voice.oscillator.sides;
            for (number, (lfo, values)) in
                sources.lfos.iter_mut().zip(lfos.iter()).take(LFO_COUNT).enumerate()
            {
                *lfo = match voice_steps[number] {
                    Some(step) => {
                        let step = bank.moved_step(number, offset + place).unwrap_or(step);
                        bank.voice_value(number, &mut voice.lfo_cycles[number], step)
                    }
                    None => values[offset + place],
                };
            }
            // Read by place, so that no borrow of the sound is held across the filter's stage, which changes it.
            for read in 0..modular.snail_reads.len() {
                let (slot, output) = modular.snail_reads[read];
                sources.snails[slot][output] =
                    bank.snail_now[slot].get(offset + place).map_or(0.0, |outputs| outputs[output]);
            }
            if fading {
                for (lfo, fade) in sources.lfos.iter_mut().zip(fades.iter()) {
                    *lfo *= modulators::faded_in(note.age, *fade);
                }
            }
            let moved = if modular.matrix.routes.is_empty() {
                DestinationSums::default()
            } else {
                modular.matrix.moved(&sources)
            };
            last_weights = moved.weights;
            last_knobs = moved.knobs;
            // The Mod Matrix's Detune and Fine and the oscillators' own tuning move the pitch, in cents.
            let mut bend =
                moved.pitch + (moved.detune + moved.fine + modular.tuning_cents) / CENTS_A_SEMITONE;
            voice.gliding_pitch = voice.pitch;
            if gliding {
                let distance = voice.glide_from - voice.pitch;
                let slid = glide.remaining(distance, (sample - voice.glide_at) as f64);
                bend += slid;
                voice.gliding_pitch += slid;
            }
            // Each of Asheville's oscillators alone, its Detune and Fine in cents with its pitch.
            let osc_pitch: [f64; OWN_OSCILLATORS] = std::array::from_fn(|place| {
                moved.osc_pitch[place] + moved.osc_cents[place] / CENTS_A_SEMITONE
            });
            reach = reach.max(bend + osc_pitch.iter().fold(0.0, |most: f64, each| most.max(*each)));
            last_bend = bend;
            let moves = OscillatorModulation {
                pitch: bend,
                width: moved.pulse_width,
                interval: moved.interval,
                osc_pitch,
                osc_width: moved.osc_width,
                osc_mix: moved.osc_mix,
                level: moved.level,
                of_type: moved.of_type,
            };
            let mut wave = 0.0;
            let mut right_wave = 0.0;
            if let Some(hit) = &hit {
                match hit.get((sample - voice.start) as usize) {
                    Some(level) => {
                        wave = f64::from(*level * hit_sides.left);
                        right_wave = f64::from(*level * hit_sides.right);
                    }
                    None => voice.silent = true,
                }
            } else if wants_oscillator {
                let sampled = SampledNote {
                    pitch: voice.pitch,
                    seconds: note.age,
                    released: note.released,
                    moves,
                    rate,
                    at: offset + place,
                };
                let out = modular.oscillator.sample(&mut voice.oscillator, sampled);
                wave = out.left;
                right_wave = out.right;
                voice.last_wave = wave.clamp(-1.0, 1.0);
                if out.is_over {
                    voice.silent = true;
                }
            }
            if let Some(gate) = &modular.gates[FILTER_GATE] {
                let light =
                    gate.light(&mut voice.gates[FILTER_GATE], note, &lit_of(&sources.envelopes));
                let gate_note = voice.gate_note(sample, moved.cutoff, light);
                wave = gate.process(&mut voice.gates[FILTER_GATE], wave, gate_note);
            } else if modular.filter.is_some() {
                let env2 = sources.envelopes[ENV2_PLACE];
                let unfiltered =
                    PreFilterSample { wave, moved: &moved, env2, at: offset + place, is_newest };
                wave = filter_stage(modular, voice, unfiltered);
            }
            let moved_amp =
                if moved.amp == 0.0 { 1.0 } else { (1.0 + moved.amp).clamp(0.0, MOST_AMP) };
            // Env 1 opens the Amp while To Amp is on, after a low-pass gate in the Amp's place where one stands, so
            // that a shorter envelope can ride it; off, a gate in the Amp's place is the amp alone, and with none the
            // note's gate opens the Amp, as a gate patched into an amp would, its edges rounded so that it never
            // clicks.
            let env1_opening = sources.envelopes[0] * velocity_of[0];
            let opening = if modular.env1_to_amp {
                env1_opening
            } else if rings_out {
                voice.level
            } else {
                rounded_gate(note) * voice.level
            };
            let out = match &modular.gates[AMP_GATE] {
                Some(gate) => {
                    let light =
                        gate.light(&mut voice.gates[AMP_GATE], note, &lit_of(&sources.envelopes));
                    let gate_note = voice.gate_note(sample, moved.cutoff, light);
                    let gated = gate.process(&mut voice.gates[AMP_GATE], wave, gate_note);
                    if modular.env1_to_amp {
                        let opening = AmpLevel { level: env1_opening, moved: moved_amp };
                        modular.amp.process(&mut voice.amp, gated, opening)
                    } else {
                        gated * moved_amp
                    }
                }
                None => {
                    let opening = AmpLevel { level: opening, moved: moved_amp };
                    modular.voice_amp(&mut voice.amp, wave, opening)
                }
            };
            buffer[offset + place] += out as f32;
            if let Some(channel) = right_channel.as_deref_mut() {
                let side = RightSample {
                    wave: right_wave,
                    moved: &moved,
                    lit: lit_of(&sources.envelopes),
                    env2: sources.envelopes[ENV2_PLACE],
                    note,
                    sample,
                    opening: AmpLevel { level: opening, moved: moved_amp },
                };
                channel.buffer[offset + place] += right_stage(modular, voice, &side) as f32;
            }
        }
        voice.reach = reach;
        // The note ends once anything in its path has closed for good, since nothing passes it: a low-pass gate in
        // either place, Env 1 where it opens the Amp, or the note's gate where it opens the Amp in Env 1's place.
        let envelopes_done: [bool; ENVELOPE_COUNT] =
            std::array::from_fn(|place| voice.envelopes[place].done);
        let gate_done = |place: usize| {
            modular.gates[place]
                .as_ref()
                .is_some_and(|gate| gate.is_done(&voice.gates[place], &envelopes_done))
        };
        let chunk_end = NoteTime {
            age: (first + count as i64 - voice.start) as f64 / rate,
            released: voice.release_at.map(|released| (released - voice.start) as f64 / rate),
        };
        let amp_closed = if modular.env1_to_amp {
            envelopes_done[ENV1_PLACE]
        } else {
            modular.gates[AMP_GATE].is_none() && !rings_out && rounded_gate_closed(chunk_end)
        };
        let closed = gate_done(AMP_GATE) || gate_done(FILTER_GATE) || amp_closed;
        if closed {
            voice.silent = true;
        }
        if is_newest && modular.matrix.moves_weights() {
            modular.noted_weights = last_weights;
        }
        if is_newest && modular.matrix.moves_knobs() {
            modular.noted_knobs = last_knobs;
        }
        if is_newest && count > 0 {
            modular.newest_bend = last_bend;
        }
        if is_newest && !modular.own_filter && count > 0 {
            modular.last_octaves = modular.shared_octaves[offset + count - 1];
            modular.last_resonance = modular.shared_resonance[offset + count - 1];
        }
    }

    /// The song's tempo now, in quarter notes a minute, which its LFOs and its effects that follow the tempo take.
    pub(crate) fn set_tempo(&mut self, tempo: f64) {
        self.tempo = Some(tempo);
        self.lfos.set_tempo(tempo);
        self.effects.set_tempo(tempo);
    }

    /// Move the knobs of the effects that offer the Mod Matrix some, by the newest note's routes and by the whole
    /// instrument's.
    fn move_knobs(&mut self) {
        let modular = self.sound.modular();
        let moves = !self.knob_routes.is_empty() || modular.matrix.moves_knobs();
        let mut knobs = modular.noted_knobs;
        if !moves {
            return;
        }
        for knob in &self.knob_routes {
            knobs[knob.block()][knob.knob().index()] +=
                self.lfos.moved_by(knob.route(), &self.controls);
        }
        self.effects.move_knobs(&knobs);
    }

    /// Finish the chunk's buffer: the shared filter, then the effects in order.
    pub fn finish(&mut self, frames: usize) {
        self.move_knobs();
        let modular = self.sound.modular_mut();
        let stereo_notes = self.right.as_deref_mut().filter(|channel| channel.carries_notes());
        if let Some(channel) = stereo_notes {
            channel.finish(modular, &mut self.buffer[..frames]);
            let mut right_amp = modular.right_whole_amp;
            modular.amp_whole(&mut right_amp, &mut channel.buffer[..frames]);
            modular.right_whole_amp = right_amp;
        }
        let mut shared = modular.shared;
        modular.filter_shared(&mut shared, &mut self.buffer[..frames]);
        modular.shared = shared;
        let mut whole_amp = modular.whole_amp;
        modular.amp_whole(&mut whole_amp, &mut self.buffer[..frames]);
        modular.whole_amp = whole_amp;
        let left = &mut self.buffer[..frames];
        match self.right.as_deref_mut() {
            Some(channel) => {
                let right = &mut channel.buffer[..frames];
                self.effects.apply_stereo(left, right, channel.input);
            }
            None => self.effects.apply_mono(left),
        }
        // A chunk a voice played, or one an effect holds its sound through, starts the effects' tail afresh; a chunk of
        // their tail alone counts it down.
        if self.used || self.effects.is_holding() {
            let chorus_tail = self.right.as_ref().map_or(0, |right| right.tail_samples());
            self.tail_left = self.effects.tail_samples() + chorus_tail;
        } else {
            self.tail_left = self.tail_left.saturating_sub(frames);
        }
    }

    /// Whether the effects are still sounding after the last voice ended, and so must still run.
    pub(crate) fn rings(&self) -> bool {
        self.tail_left > 0
    }

    /// Work out the instrument's whole block from a sample: its voices, the shared filter and its effects, each
    /// voice that ended taken out, a drum's spent hit kept for the engine; what the block came to is kept in worked.
    /// It touches nothing but the instrument, so that each instrument can be worked out on a thread of its own.
    pub(crate) fn work_out(&mut self, start: i64, frames: usize) {
        let began = std::time::Instant::now();
        self.work_out_untimed(start, frames);
        self.work_seconds = began.elapsed().as_secs_f64();
    }

    /// Work out the instrument's whole block, as work_out does, untimed.
    fn work_out_untimed(&mut self, start: i64, frames: usize) {
        self.used = false;
        self.buffer[..frames].fill(0.0);
        if let Some(channel) = self.right.as_deref_mut() {
            channel.buffer[..frames].fill(0.0);
        }
        self.ready(frames);
        self.play_voices(start, frames);
        // An instrument with no voice playing still runs while its effects ring, so that a delay's echoes are heard.
        self.worked = if !self.used && !self.rings() {
            BlockOutcome::Silent
        } else if self.is_runaway(frames) {
            BlockOutcome::RanAway
        } else {
            self.finish(frames);
            if self.is_runaway(frames) {
                BlockOutcome::RanAway
            } else {
                BlockOutcome::Sounded
            }
        };
    }

    fn is_runaway(&self, frames: usize) -> bool {
        let right = self.right_buffer();
        is_runaway(&self.buffer[..frames]) || is_runaway(&right[..frames])
    }

    /// The right channel, which is the left one again for a mono instrument.
    pub(crate) fn right_buffer(&self) -> &[f32] {
        match &self.right {
            Some(channel) => &channel.buffer,
            None => &self.buffer,
        }
    }

    /// A block's sides to change in place: the left, and the right where the instrument has one of its own.
    pub(crate) fn sides_mut(&mut self, frames: usize) -> (&mut [f32], Option<&mut [f32]>) {
        let right = self.right.as_mut().map(|channel| &mut channel.buffer[..frames]);
        (&mut self.buffer[..frames], right)
    }

    /// Play each voice through the block a span at a time, in the order they began, taking out each that ended.
    fn play_voices(&mut self, start: i64, frames: usize) {
        let mut playing = std::mem::take(&mut self.playing);
        for within in self.spans(frames) {
            self.run_source(playing.iter().map(|voice| voice.pitch), start, &within);
            let mut place = 0;
            while place < playing.len() {
                if self.play_within(&mut playing[place], start, within.clone()) {
                    place += 1;
                    continue;
                }
                // Order matters for taking the oldest, so the voices after it move up.
                let hit = playing.remove(place);
                // The room for spent hits is as large as the room for voices, so a hit always fits.
                if let (Some(hit), true) = (hit, self.spent.len() < self.spent.capacity()) {
                    self.spent.push(hit);
                }
            }
        }
        self.playing = playing;
    }
}

/// How long the note's gate takes to open the Amp, and to shut it after the release, where it opens the Amp in Env 1's
/// place: a few milliseconds, rounded as a raised cosine, quick enough to sound square and slow enough never to click.
const ROUNDED_EDGE_SECONDS: f64 = 0.003;

/// A raised cosine's middle and its swing about it, by which it runs from 0 to 1.
const RAISED_MIDDLE: f64 = 0.5;
const RAISED_SWING: f64 = 0.5;

/// The note's gate as it opens the Amp: rising over a rounded edge as the note starts, held while the key is, and
/// falling over a rounded edge after its release.
fn rounded_gate(note: NoteTime) -> f64 {
    let edge = |seconds: f64| {
        let along = (seconds / ROUNDED_EDGE_SECONDS).clamp(0.0, 1.0);
        RAISED_MIDDLE - RAISED_SWING * (std::f64::consts::PI * along).cos()
    };
    let falling = note.released.map_or(1.0, |released| 1.0 - edge(note.age - released));
    edge(note.age) * falling
}

/// Whether the note's gate has shut the Amp for good: its rounded edge after the release has ended.
fn rounded_gate_closed(note: NoteTime) -> bool {
    note.released.is_some_and(|released| note.age - released >= ROUNDED_EDGE_SECONDS)
}

/// The part of a block a voice sounds: the song's sample its first sample is, where in the instrument's buffer it
/// starts, and how many samples it lasts.
#[derive(Clone, Copy)]
struct BlockSpan {
    first: i64,
    offset: usize,
    count: usize,
}

fn add_chunk(to: &mut [f32], from: &[f32], chunk: BlockSpan) {
    let span = chunk.offset..chunk.offset + chunk.count;
    for (out, sample) in to[span.clone()].iter_mut().zip(&from[span]) {
        *out += sample;
    }
}

/// What a sample asks of a voice's envelopes: the note's time, and whether anything reads Env 2.
#[derive(Clone, Copy)]
struct EnvelopeQuery {
    note: NoteTime,
    wants_env2: bool,
}

/// A sample on its way into the filter: the wave, what the Mod Matrix moves, Env 2's level, the sample's place in the
/// instrument's buffer, and whether the voice is the instrument's newest, which a shared filter follows.
#[derive(Clone, Copy)]
struct PreFilterSample<'m> {
    wave: f64,
    moved: &'m DestinationSums,
    env2: f64,
    at: usize,
    is_newest: bool,
}

/// The envelopes' levels a sample: Env 1 always, Env 2 where something reads it, and Env 3 where the matrix reads it.
/// Inlined into the voice's per-sample loop.
#[inline]
fn envelope_levels(
    modular: &PartsVoice,
    voice: &mut Voice,
    read: EnvelopeQuery,
    levels: &mut [f64; ENVELOPE_COUNT],
) {
    let EnvelopeQuery { note, wants_env2 } = read;
    levels[ENV1_PLACE] =
        modular.envelopes[ENV1_PLACE].level(&mut voice.envelopes[ENV1_PLACE], note);
    if wants_env2 {
        levels[ENV2_PLACE] =
            modular.envelopes[ENV2_PLACE].level(&mut voice.envelopes[ENV2_PLACE], note);
    }
    if modular.reads_env3 {
        levels[ENV3_PLACE] =
            modular.envelopes[ENV3_PLACE].level(&mut voice.envelopes[ENV3_PLACE], note);
    }
}

/// A sample through the filter: its cutoff, in octaves, moved by the matrix, Env 2 through the filter's amount, and key
/// tracking; filtered by the voice's own filter, or, for a filter the voices share, its cutoff
/// and resonance kept by the newest voice for the shared filter to read. Inlined into the voice's per-sample loop.
#[inline]
fn filter_stage(
    modular: &mut PartsVoice,
    voice: &mut Voice,
    unfiltered: PreFilterSample<'_>,
) -> f64 {
    let PreFilterSample { wave, moved, env2, at, is_newest } = unfiltered;
    let Some(filter) = &modular.filter else {
        return wave;
    };
    let octaves = moved.cutoff + cutoff_octaves(modular, voice, env2);
    if modular.own_filter {
        let moves = FilterModulation { octaves, resonance: moved.resonance };
        return filter.process(&mut voice.filter, wave, moves);
    }
    if is_newest {
        modular.shared_octaves[at] = octaves;
        modular.shared_resonance[at] = moved.resonance;
    }
    wave
}

/// How far Env 2 and the note's key move a filter's cutoff, in octaves.
#[inline]
fn cutoff_octaves(modular: &PartsVoice, voice: &Voice, env2: f64) -> f64 {
    let Some(filter) = &modular.filter else {
        return 0.0;
    };
    let mut octaves = 0.0;
    if modular.env2_to_filter {
        octaves += env2 * filter.amount * ENVELOPE_OCTAVES;
    }
    if filter.key_track != 0.0 {
        octaves += filter.key_track * (voice.gliding_pitch - MIDDLE_C) / SEMITONES_AN_OCTAVE;
    }
    octaves
}

/// A sample of a stereo instrument's right channel, and what the left one worked out that it shares.
struct RightSample<'m> {
    wave: f64,
    moved: &'m DestinationSums,
    lit: [f64; ENVELOPE_COUNT],
    env2: f64,
    note: NoteTime,
    sample: i64,
    opening: AmpLevel,
}

/// The right channel through a filter, a gate and an amp like the left's, with memories of their own.
fn right_stage(modular: &PartsVoice, voice: &mut Voice, side: &RightSample<'_>) -> f64 {
    let mut wave = side.wave;
    if let Some(gate) = &modular.gates[FILTER_GATE] {
        let light = gate.light(&mut voice.right_gates[FILTER_GATE], side.note, &side.lit);
        let gate_note = voice.gate_note(side.sample, side.moved.cutoff, light);
        wave = gate.process(&mut voice.right_gates[FILTER_GATE], wave, gate_note);
    } else if let (Some(filter), true) = (&modular.filter, modular.own_filter) {
        let octaves = side.moved.cutoff + cutoff_octaves(modular, voice, side.env2);
        let moves = FilterModulation { octaves, resonance: side.moved.resonance };
        wave = filter.process(&mut voice.right_filter, wave, moves);
    }
    let Some(gate) = &modular.gates[AMP_GATE] else {
        return modular.voice_amp(&mut voice.right_amp, wave, side.opening);
    };
    let light = gate.light(&mut voice.right_gates[AMP_GATE], side.note, &side.lit);
    let gate_note = voice.gate_note(side.sample, side.moved.cutoff, light);
    let gated = gate.process(&mut voice.right_gates[AMP_GATE], wave, gate_note);
    if modular.env1_to_amp {
        modular.amp.process(&mut voice.right_amp, gated, side.opening)
    } else {
        gated * side.opening.moved
    }
}

/// Tell a sound's modulators that keep a memory of the notes when a note began and was released, in seconds.
fn tell_release(sound: &mut CompiledSound, began: f64, ended: f64) {
    let modular = sound.modular_mut();
    let memories = modular.memory.iter_mut().chain(modular.gate_memory.iter_mut());
    for memory in memories {
        memory.note_released(began, ended);
    }
}
