// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A compiled instrument and its sounding notes.
//!
//! A voice of parts runs a sample at a time: its envelopes; the matrix, from the envelopes, the LFOs, its velocity, key and a
//! random value; the oscillator, its pitch moved by glide and the matrix; its filter, its cutoff
//! moved by Env2 through the Env amount (and an acid accent's extra depth), key tracking and the matrix; and the amp, Env1
//! times its velocity, moved by the matrix. A filter is each note's own, or the instrument's, shared by every note and moved
//! by the newest, as a paraphonic synth's is. A low-pass gate is always the note's own, lit by its Trigger, the note's own
//! trigger unless set: in the Filter's place it is the filter, Env2 sweeping none, and in the Amp's place it is the amp,
//! Env1 opening none.
//!
//! A drum instrument's notes replay hits rendered ahead on the reader thread (drums.rs), cutting the last hit unless they
//! overlap, and choking the others of their group.
//!
//! Everything here is compiled on the reader thread; the audio callback only plays, allocating nothing.

use llamatron_names::spec;
use rmpv::Value;

use crate::drums::Hit;
use crate::dsp::{Random, MAX_CC_VALUE, MIDDLE_C, SEMITONES_AN_OCTAVE, TENTHS_A_CENT};
use crate::engine::MOST_FRAMES;
use crate::parts::effects::{self, Effect};
use crate::parts::synth::amp::{self, AmpPart};
use crate::parts::synth::envelopes::{
    self, EnvelopeMemory, EnvelopePart, EnvelopeState, NoteTime, ENV1_PLACE, ENV2_PLACE,
    ENV3_PLACE, ENVELOPE_COUNT,
};
use crate::parts::synth::filters::{FilterPart, FilterState, ENVELOPE_OCTAVES};
use crate::parts::synth::low_pass_gate::{GateNote, GatePart, GateState};
use crate::parts::synth::matrix::{self, Destination, ModMatrix, Moved, Source, Sources};
use crate::parts::synth::modulators::snail::WEIGHTED_COUNT;
use crate::parts::synth::modulators::{self, LfoBank, LFO_COUNT};
use crate::parts::synth::oscillators::{
    self, Moves, OscillatorPart, OscillatorState, OWN_OSCILLATORS,
};
use crate::protocol::values::{field, list, number, truth, word};

/// The level an instrument plays at where its spec names none.
const DEFAULT_VOLUME: f64 = 0.9;

/// The two places a low-pass gate can stand in a voice: the Filter's, which the Amp follows, and the Amp's own.
const FILTER_GATE: usize = 0;
const AMP_GATE: usize = 1;
const GATE_COUNT: usize = 2;
/// The rate from which an LFO is heard as a tone, and moves a cutoff at audio rate.
const AUDIO_RATE_HERTZ: f64 = 20.0;
/// The most of a cycle a Key LFO moves a sample: just under half, the highest frequency a sample rate can hold.
const MOST_KEY_STEP: f64 = 0.45;
const MOST_AMP: f64 = 2.0;
const RANDOM_SEED: u64 = 101;
const CUT_FADE_SECONDS: f64 = 0.003;
pub const LONGEST_RING_SECONDS: f64 = 30.0;
const RECIPES_TUNED_AT: f64 = 60.0;
pub const VELOCITY_STEP: i64 = 8;

/// A note struck, which a voice is made for: the voice's number, its instrument's place, the note's pitch, the sample
/// it starts at, its level from 0 to 1, and a drum's hit where it plays one.
pub struct Struck {
    pub id: u64,
    pub instrument: usize,
    pub pitch: f64,
    pub start: i64,
    pub level: f64,
    pub hit: Option<Hit>,
}

/// A sounding note.
pub struct Voice {
    pub id: u64,
    pub instrument: usize,
    pub pitch: f64,
    pub start: i64,
    pub age: usize,
    pub release_at: Option<i64>,
    pub cut_at: Option<i64>,
    pub level: f64,
    pub silent: bool,
    pub hit: Option<Hit>,
    oscillator: OscillatorState,
    /// Where each Key LFO is in its cycles on this voice, since each follows the voice's own note.
    lfo_cycles: [f64; LFO_COUNT],
    /// The oscillator's last sample, which the Mod Matrix's Osc source reads a sample later.
    last_wave: f64,
    /// The most the modulation bent the pitch up over the last chunk, in half steps, from which the next chooses its table.
    reach: f64,
    envelopes: [EnvelopeState; ENVELOPE_COUNT],
    filter: FilterState,
    /// The voice's low-pass gates, in the Filter's place and the Amp's.
    gates: [GateState; GATE_COUNT],
    glide_from: f64,
    glide_at: i64,
    random: f64,
    accent_depth: f64,
    short_decay: Option<f64>,
    /// Whether the voice's release has been told to its instrument's envelope memories.
    release_told: bool,
}

impl Voice {
    /// Where each of its three envelopes started from: 0 for a fresh note, or where a restruck voice's had reached.
    pub fn envelope_starts(&self) -> [f64; ENVELOPE_COUNT] {
        std::array::from_fn(|place| self.envelopes[place].start_level)
    }

    /// Carry on from a voice of the same instrument struck again before it fell silent: its oscillators' phases, its
    /// filter, its Key LFOs and where each envelope had reached, which this voice's envelopes now rise from, so that a
    /// restruck one-voice instrument neither clicks nor restarts its waves.
    pub fn restrike_from(&mut self, old: &Voice) {
        self.oscillator = old.oscillator;
        self.filter = old.filter;
        self.gates = old.gates;
        self.lfo_cycles = old.lfo_cycles;
        self.last_wave = old.last_wave;
        self.reach = old.reach;
        for (envelope, earlier) in self.envelopes.iter_mut().zip(old.envelopes.iter()) {
            envelope.start_level = earlier.last;
        }
    }

    /// What a gate reads of this voice's note at a sample: how far into the note, its pitch and level, and the cutoff
    /// moved in octaves.
    #[inline]
    fn gate_note(&self, sample: i64, octaves: f64) -> GateNote {
        GateNote {
            place: (sample - self.start) as f64,
            pitch: self.pitch,
            level: self.level,
            octaves,
        }
    }

    pub fn new(struck: Struck) -> Voice {
        let Struck {
            id,
            instrument,
            pitch,
            start,
            level,
            hit,
        } = struck;
        Voice {
            id,
            instrument,
            pitch,
            start,
            age: 0,
            release_at: None,
            cut_at: None,
            level,
            silent: false,
            hit,
            oscillator: OscillatorState::default(),
            lfo_cycles: [0.0; LFO_COUNT],
            reach: 0.0,
            last_wave: 0.0,
            envelopes: [EnvelopeState::default(); ENVELOPE_COUNT],
            filter: FilterState::default(),
            gates: [GateState::default(); GATE_COUNT],
            glide_from: pitch,
            glide_at: start,
            random: 0.0,
            accent_depth: 0.0,
            short_decay: None,
            release_told: false,
        }
    }
}

/// A voice of parts.
pub struct Modular {
    oscillator: OscillatorPart,
    envelopes: [EnvelopePart; ENVELOPE_COUNT],
    memory: [EnvelopeMemory; ENVELOPE_COUNT],
    filter: Option<FilterPart>,
    /// A low-pass gate in the Filter's place, followed by the Amp, and one in the Amp's place, the voice's last stage.
    gates: [Option<GatePart>; GATE_COUNT],
    /// What each gate's own cell remembers of the notes before, as the envelopes' memories do.
    gate_memory: [EnvelopeMemory; GATE_COUNT],
    /// The Amp the voice ends in, which Env 1 opens (amp.rs), unless a low-pass gate stands in its place.
    amp: AmpPart,
    own_filter: bool,
    shared: FilterState,
    shared_octaves: Vec<f64>,
    shared_resonance: Vec<f64>,
    last_octaves: f64,
    last_resonance: f64,
    matrix: ModMatrix,
    /// Whether Env 2 sweeps the cutoff through the Env amount, as it does unless To Filter is off.
    env2_to_filter: bool,
    /// Whether Env 1 opens the Amp, as it does unless To Amp is off; off, the note's gate opens it, its edges rounded.
    env1_to_amp: bool,
    reads_env2: bool,
    matrix_reads_env2: bool,
    /// The Snail outputs the matrix reads, by slot and place, which each voice copies a sample at a time.
    snail_reads: Vec<(usize, usize)>,
    /// What the newest note's routes moved each Snail's weightings by at the end of its last chunk, which the Snails
    /// take for the chunk ahead, a Snail belonging to the whole instrument.
    noted_weights: [[f64; WEIGHTED_COUNT]; LFO_COUNT],
    /// The oscillators' own tuning in cents, an engine of one oscillator's Detune and Fine together.
    tuning_cents: f64,
    reads_env3: bool,
    last_pitch: Option<f64>,
    newest: u64,
    random: Random,
}

#[derive(Clone)]
/// A drum: its choke group and whether its hits overlap, and the note its recipes play at their own pitch on.
pub struct Drum {
    pub machine: String,
    pub knobs: Vec<f64>,
    pub choke: Option<i64>,
    pub overlap: bool,
    tuned_from: f64,
}

impl Drum {
    /// The note a recipe renders for a note played.
    pub fn recipe_pitch(&self, pitch: f64) -> f64 {
        pitch - self.tuned_from + RECIPES_TUNED_AT
    }
}

pub enum Sound {
    Modular(Box<Modular>),
    Drum(Drum),
}

/// A compiled instrument.
pub struct Patch {
    pub sound: Sound,
    pub volume: f64,
    pub voices: usize,
    /// Whether a one-voice instrument slides into a note that overlaps the last, as a glided step does; when off, every
    /// note is struck afresh.
    pub glides: bool,
    glide: f64,
    pub effects: Vec<Effect>,
    pub lfos: LfoBank,
    pub buffer: Vec<f32>,
    pub used: bool,
    /// How many more samples the effects keep sounding after the last voice ended, so that a delay's echoes ring out.
    pub tail_left: usize,
    /// Each MIDI CC's last value, from 0 to 1, which the Mod Matrix's CC sources read.
    pub controls: [f64; CONTROL_COUNT],
    /// The coarse part of a tempo being sent, waiting for its fine part (engine/mod.rs, TEMPO_COARSE).
    pub tempo_coarse: f64,
    /// The instrument's sounding voices, in the order they began, with room made when the patch is built so that the
    /// audio thread never makes more: an instrument is worked out whole, its voices with it.
    pub playing: Vec<Voice>,
    /// The hits of drum voices that ended this block, kept for the engine to throw away off the audio thread, since the
    /// instrument may be worked out on another thread.
    pub spent: Vec<Hit>,
    /// What the instrument's last block came to, and how long it took, in seconds.
    pub worked: Worked,
    pub work_seconds: f64,
    rate: f64,
}

/// What an instrument's block came to: nothing sounded and nothing rang, it ran away and must be recovered, or it
/// sounded and is mixed in.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Worked {
    #[default]
    Silent,
    RanAway,
    Sounded,
}

/// How many voices an instrument has room for at once, its held notes, their releases and a drum's ringing hits; a
/// note past them is dropped, as a note past the engine's own limit is.
pub const MOST_VOICES_AN_INSTRUMENT: usize = 64;

/// How many MIDI CCs there are, and a CC's highest value.
pub const CONTROL_COUNT: usize = 128;

impl Patch {
    /// Seed what makes the instrument a unit of its own by its number: its filter's parts' spread, its oscillators'
    /// drift, and the paths its Snails wander.
    pub fn seed_unit(&mut self, number: usize) {
        self.lfos.seed(number as u64 + 1);
        if let Sound::Modular(modular) = &mut self.sound {
            if let Some(filter) = modular.filter.as_mut() {
                filter.ladder.unit =
                    crate::parts::synth::filters::ladder::LadderUnit::seeded(number as u64 + 1);
            }
            if let OscillatorPart::Asheville(asheville) = &mut modular.oscillator {
                asheville.seed(number as u64 + 1);
            }
        }
    }

    /// The instrument a spec describes, as the tracker writes it (src/tracker/src/playback/sound_spec.rs).
    pub fn compiled(spec: &Value, rate: f64) -> Patch {
        // A drum's hits cut each other off, and notes glide, where the spec says nothing.
        let overlaps_by_default = false;
        let glides_by_default = true;
        let empty = Value::Nil;
        let oscillators = field(spec, spec::OSCILLATORS).unwrap_or(&empty);
        // A drum plays its hits in place of the oscillators, from a sound of its own (drums/).
        let sound = if oscillators::plays_of(oscillators) == oscillators::Plays::Hits {
            // A Choke of 0 chokes nothing; any other group is choked by the drums of its own number.
            let choke = field(oscillators, spec::CHOKE)
                .and_then(crate::protocol::values::as_number)
                .map(|group| group as i64)
                .filter(|group| *group != 0);
            Sound::Drum(Drum {
                machine: word(oscillators, spec::MACHINE, spec::KICK).to_string(),
                knobs: crate::protocol::values::numbers(oscillators, spec::KNOBS),
                choke,
                overlap: truth(oscillators, spec::OVERLAP, overlaps_by_default),
                tuned_from: number(spec, spec::TUNED_FROM, MIDDLE_C),
            })
        } else {
            Sound::Modular(Box::new(modular(spec, oscillators, rate)))
        };
        // Only the Snail outputs a voice's routes read, besides those the bank's own routes read, are worked out.
        let voices_read = match &sound {
            Sound::Modular(modular) => modular.snail_reads.clone(),
            Sound::Drum(_) => Vec::new(),
        };
        Patch {
            sound,
            volume: number(spec, spec::VOLUME, DEFAULT_VOLUME),
            voices: (number(spec, spec::VOICES, 1.0) as usize).max(1),
            glides: truth(spec, spec::GLIDES, glides_by_default),
            glide: number(spec, spec::GLIDE, 0.0),
            effects: effects::compiled(list(spec, spec::EFFECTS), rate),
            lfos: LfoBank::compiled(list(spec, spec::LFOS), rate)
                .with_rate_routes(matrix::rate_routes(list(spec, spec::MATRIX)))
                .with_weight_routes(matrix::weight_routes(list(spec, spec::MATRIX)))
                .hearing_only(&voices_read),
            buffer: vec![0.0; MOST_FRAMES],
            used: false,
            tail_left: 0,
            controls: [0.0; CONTROL_COUNT],
            tempo_coarse: 0.0,
            playing: Vec::with_capacity(MOST_VOICES_AN_INSTRUMENT),
            spent: Vec::with_capacity(MOST_VOICES_AN_INSTRUMENT),
            worked: Worked::Silent,
            work_seconds: 0.0,
            rate,
        }
    }

    /// Take a MIDI CC's new value, 0 to 127, for the Mod Matrix's CC sources.
    pub fn set_control(&mut self, number: usize, value: f64) {
        if let Some(held) = self.controls.get_mut(number) {
            *held = (value / MAX_CC_VALUE).clamp(0.0, 1.0);
        }
    }

    /// Back to rest after a runaway: filters and effects cleared, so that its next note plays clean.
    pub fn reset(&mut self) {
        for effect in self.effects.iter_mut() {
            effect.reset();
        }
        if let Sound::Modular(modular) = &mut self.sound {
            modular.shared.reset();
            modular.last_octaves = 0.0;
            modular.last_resonance = 0.0;
        }
    }

    pub fn drum(&self) -> Option<&Drum> {
        match &self.sound {
            Sound::Drum(drum) => Some(drum),
            Sound::Modular(_) => None,
        }
    }

    /// Ready the patch for a chunk: its LFOs moved on and its shared filter's movement held where the newest note left it.
    pub fn ready(&mut self, frames: usize) {
        if self.lfos.is_on() {
            let noted = match &self.sound {
                Sound::Modular(modular) => modular.noted_weights,
                Sound::Drum(_) => [[0.0; WEIGHTED_COUNT]; LFO_COUNT],
            };
            self.lfos.advance(frames, &self.controls, &noted);
        }
        if let Sound::Modular(modular) = &mut self.sound {
            let frames = frames.min(MOST_FRAMES);
            modular.shared_octaves[..frames].fill(modular.last_octaves);
            modular.shared_resonance[..frames].fill(modular.last_resonance);
        }
    }

    /// Start a note on a voice made for it.
    pub fn begin(&mut self, voice: &mut Voice) {
        let rate = self.rate;
        self.lfos.note_on();
        let Sound::Modular(modular) = &mut self.sound else {
            return;
        };
        modular.last_pitch = Some(voice.pitch);
        voice.random = modular.random.between(-1.0, 1.0);
        voice.filter.seed(voice.random);
        let seconds = voice.start as f64 / rate;
        // An accent's extra filter sweep and short decay come from whichever slot holds an envelope that accents, such as
        // the acid gate, so that it accents in any slot, not only Env1's.
        voice.accent_depth = 0.0;
        voice.short_decay = None;
        for place in 0..ENVELOPE_COUNT {
            let (state, depth, short) =
                modular.envelopes[place].start(&mut modular.memory[place], voice.level, seconds);
            voice.envelopes[place] = state;
            voice.accent_depth = voice.accent_depth.max(depth);
            voice.short_decay = voice.short_decay.or(short);
        }
        for (place, gate) in modular.gates.iter().enumerate() {
            if let Some(gate) = gate {
                gate.start(
                    &mut voice.gates[place],
                    &mut modular.gate_memory[place],
                    voice.level,
                    seconds,
                );
            }
        }
        modular.oscillator.begin(&mut voice.oscillator, voice.pitch);
        modular.oscillator.free_run(
            &mut voice.oscillator,
            voice.random,
            voice.start as f64 / rate,
        );
        modular.newest = voice.id;
    }

    /// Ready a voice carried into this sound from another while it sounds, as a live edit swaps an instrument's sound:
    /// each part of a kind the old sound's was not, its oscillators or an envelope, starts afresh for this one, an
    /// envelope rising from where the old one had reached; a part of the same kind goes on as it was. Its LFOs, its
    /// randomness and the instrument's memory are left as they are, since no new note is struck.
    pub fn carry(&self, voice: &mut Voice, from: &Patch) {
        let (Sound::Modular(new), Sound::Modular(old)) = (&self.sound, &from.sound) else {
            return;
        };
        if std::mem::discriminant(&new.oscillator) != std::mem::discriminant(&old.oscillator) {
            new.oscillator.begin(&mut voice.oscillator, voice.pitch);
            let began = voice.start as f64 / self.rate;
            new.oscillator
                .free_run(&mut voice.oscillator, voice.random, began);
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
            let (mut state, ..) = part.start(&mut memory, voice.level, seconds);
            state.start_level = reached;
            voice.envelopes[place] = state;
        }
    }

    /// Tune a restruck voice's oscillators to the note it now plays, where its type holds the pitch (Pocket's period),
    /// since the restrike carried on from the old note's state.
    pub fn retune(&self, voice: &mut Voice) {
        if let Sound::Modular(modular) = &self.sound {
            modular.oscillator.retune(
                &mut voice.oscillator,
                voice.pitch,
                oscillators::Sweep::Restarts,
            );
        }
    }

    /// Slide a held note to a new pitch from a sample, legato, its envelopes going on.
    pub fn slide_to(&mut self, voice: &mut Voice, pitch: f64, sample: i64) {
        let glided = self.glided(voice, sample as f64);
        voice.glide_from = voice.pitch + glided;
        voice.pitch = pitch;
        voice.glide_at = sample;
        if let Sound::Modular(modular) = &mut self.sound {
            let goes_on = oscillators::Sweep::GoesOn;
            modular
                .oscillator
                .retune(&mut voice.oscillator, pitch, goes_on);
            modular.last_pitch = Some(pitch);
            modular.newest = voice.id;
        }
    }

    fn glided(&self, voice: &Voice, place: f64) -> f64 {
        if self.glide <= 0.0 {
            return 0.0;
        }
        (voice.glide_from - voice.pitch)
            * (-(place - voice.glide_at as f64).max(0.0) / (self.glide * self.rate)).exp()
    }

    /// Add a voice's part of the chunk starting at a sample to the patch's buffer, and return whether it still sounds.
    pub fn play(&mut self, voice: &mut Voice, start: i64, frames: usize) -> bool {
        let offset = voice.start - start;
        if offset >= frames as i64 {
            return true;
        }
        let offset = offset.max(0) as usize;
        let count = frames - offset;
        let rate = self.rate;
        if let Some(released) = voice.release_at {
            if !voice.release_told {
                voice.release_told = true;
                let (began, ended) = (voice.start as f64 / rate, released as f64 / rate);
                tell_release(&mut self.sound, began, ended);
            }
            if voice.cut_at.is_none() && (start - released) as f64 > LONGEST_RING_SECONDS * rate {
                voice.cut_at = Some(start);
            }
        }
        self.used = true;
        let fade = (CUT_FADE_SECONDS * rate) as i64;
        let mut ended = false;
        let played = if let Some(hit) = &voice.hit {
            let left = hit.len().saturating_sub(voice.age);
            let take = left.min(count);
            for place in 0..take {
                self.buffer[offset + place] += hit[voice.age + place] * voice.level as f32;
            }
            ended = voice.age + take >= hit.len();
            take
        } else {
            self.sound_voice(voice, start + offset as i64, offset, count);
            count
        };
        let mut alive = true;
        if let Some(cut) = voice.cut_at {
            let first = start + offset as i64 - cut;
            for place in 0..played {
                let gain = (1.0 - (first + place as i64) as f64 / fade as f64).clamp(0.0, 1.0);
                self.buffer[offset + place] *= gain as f32;
            }
            alive = first + (played as i64) - 1 < fade;
        }
        voice.age += played;
        alive && !ended && !voice.silent
    }

    #[expect(
        clippy::too_many_lines,
        reason = "the audio thread's per-sample loop, whose state stays in locals across the voice's chunk for speed"
    )]
    fn sound_voice(&mut self, voice: &mut Voice, first: i64, offset: usize, count: usize) {
        let rate = self.rate;
        let glide = self.glide;
        let Sound::Modular(modular) = &mut self.sound else {
            return;
        };
        let lfos = &self.lfos.now;
        let bank = &self.lfos;
        // A Key LFO's step a sample, its ratio times the note's frequency over the rate, the same through the chunk.
        // Held under half the sample rate, MOST_KEY_STEP of a cycle a sample, so that no ratio runs a modulator past hearing.
        let frequency = oscillators::frequency_of(voice.pitch);
        let key_steps: [Option<f64>; LFO_COUNT] = std::array::from_fn(|place| {
            bank.ratio(place)
                .map(|ratio| (ratio * frequency / rate).min(MOST_KEY_STEP))
        });
        // An LFO+ fading in rises by the voice's own age, so that each note's vibrato eases in from its start.
        let fades = bank.fades();
        let fading = fades.iter().any(|fade| *fade > 0.0);
        let buffer = &mut self.buffer;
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
        let first_gate = modular.gates[FILTER_GATE]
            .as_ref()
            .or(modular.gates[AMP_GATE].as_ref());
        let wants_oscillator = first_gate.is_none_or(|gate| gate.feeds_oscillator);
        // The envelopes' levels with velocity, which light a gate, worked out only where a gate stands, so that the
        // many voices with none pay nothing for it.
        let lit_of = |levels: &[f64; ENVELOPE_COUNT]| -> [f64; ENVELOPE_COUNT] {
            std::array::from_fn(|place| levels[place] * velocity_of[place])
        };
        let mut sources = Sources {
            velocity: voice.level,
            random: voice.random,
            ..Sources::default()
        };
        // The CCs the matrix reads, as their last messages left them, for the chunk ahead.
        for (place, number) in modular.matrix.controls.iter().enumerate() {
            sources.controls[place] = self.controls[*number as usize];
        }
        let gliding = glide > 0.0 && voice.glide_from != voice.pitch;
        modular
            .oscillator
            .choose_band(&mut voice.oscillator, voice.pitch, voice.reach);
        let mut reach: f64 = 0.0;
        let mut last_weights = [[0.0; WEIGHTED_COUNT]; LFO_COUNT];
        for place in 0..count {
            let sample = first + place as i64;
            let note = NoteTime {
                age: (sample - voice.start) as f64 / rate,
                released: voice
                    .release_at
                    .map(|released| (released - voice.start) as f64 / rate),
            };
            envelope_levels(modular, voice, note, wants_env2, &mut sources.envelopes);
            sources.oscillator = voice.last_wave;
            sources.oscs = voice.oscillator.sides;
            for (number, (lfo, values)) in sources
                .lfos
                .iter_mut()
                .zip(lfos.iter())
                .take(LFO_COUNT)
                .enumerate()
            {
                *lfo = match key_steps[number] {
                    Some(step) => bank.key_lfo_value(number, &mut voice.lfo_cycles[number], step),
                    None => values[offset + place],
                };
            }
            // Read by place, so that no borrow of the sound is held across the filter's stage, which changes it.
            for read in 0..modular.snail_reads.len() {
                let (slot, output) = modular.snail_reads[read];
                sources.snails[slot][output] = bank.snail_now[slot]
                    .get(offset + place)
                    .map_or(0.0, |outputs| outputs[output]);
            }
            if fading {
                for (lfo, fade) in sources.lfos.iter_mut().zip(fades.iter()) {
                    *lfo *= modulators::faded_in(note.age, *fade);
                }
            }
            let moved = if modular.matrix.routes.is_empty() {
                Moved::default()
            } else {
                modular.matrix.moved(&sources)
            };
            last_weights = moved.weights;
            // The Mod Matrix's Detune and Fine and the oscillators' own tuning move the pitch, in cents.
            let mut bend =
                moved.pitch + (moved.detune + moved.fine + modular.tuning_cents) / CENTS_A_SEMITONE;
            if gliding {
                bend += (voice.glide_from - voice.pitch)
                    * (-((sample - voice.glide_at) as f64).max(0.0) / (glide * rate)).exp();
            }
            // Each of Asheville's oscillators alone, its Detune and Fine in cents with its pitch.
            let osc_pitch: [f64; OWN_OSCILLATORS] = std::array::from_fn(|place| {
                moved.osc_pitch[place] + moved.osc_cents[place] / CENTS_A_SEMITONE
            });
            reach = reach.max(
                bend + osc_pitch
                    .iter()
                    .fold(0.0, |most: f64, each| most.max(*each)),
            );
            let moves = Moves {
                pitch: bend,
                width: moved.pulse_width,
                interval: moved.interval,
                osc_pitch,
                osc_width: moved.osc_width,
                osc_mix: moved.osc_mix,
                level: moved.level,
            };
            let seconds = note.age;
            let mut wave = 0.0;
            if wants_oscillator {
                let (out, silenced) = modular.oscillator.sample(
                    &mut voice.oscillator,
                    voice.pitch,
                    seconds,
                    moves,
                    rate,
                );
                wave = out;
                voice.last_wave = out.clamp(-1.0, 1.0);
                if silenced {
                    voice.silent = true;
                }
            }
            if let Some(gate) = &modular.gates[FILTER_GATE] {
                let gate_note = voice.gate_note(sample, moved.cutoff);
                let light = gate.light(
                    &mut voice.gates[FILTER_GATE],
                    note,
                    &lit_of(&sources.envelopes),
                );
                wave = gate.process(&mut voice.gates[FILTER_GATE], wave, light, gate_note);
            } else if modular.filter.is_some() {
                let env2 = sources.envelopes[ENV2_PLACE];
                wave = filter_stage(
                    modular,
                    voice,
                    wave,
                    (&moved, env2),
                    (offset + place, is_newest),
                );
            }
            let moved_amp = if moved.amp == 0.0 {
                1.0
            } else {
                (1.0 + moved.amp).clamp(0.0, MOST_AMP)
            };
            // Env 1 opens the Amp while To Amp is on, after a low-pass gate in the Amp's place where one stands, so
            // that a shorter envelope can ride it; off, a gate in the Amp's place is the amp alone, and with none the
            // note's gate opens the Amp, as a gate patched into an amp would, its edges rounded so that it never
            // clicks.
            let env1_opening = sources.envelopes[0] * velocity_of[0];
            let out = match &modular.gates[AMP_GATE] {
                Some(gate) => {
                    let gate_note = voice.gate_note(sample, moved.cutoff);
                    let light = gate.light(
                        &mut voice.gates[AMP_GATE],
                        note,
                        &lit_of(&sources.envelopes),
                    );
                    let gated = gate.process(&mut voice.gates[AMP_GATE], wave, light, gate_note);
                    if modular.env1_to_amp {
                        modular.amp.process(gated, env1_opening, moved_amp)
                    } else {
                        gated * moved_amp
                    }
                }
                None => {
                    let opening = if modular.env1_to_amp {
                        env1_opening
                    } else {
                        rounded_gate(note) * voice.level
                    };
                    modular.amp.process(wave, opening, moved_amp)
                }
            };
            buffer[offset + place] += out as f32;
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
            released: voice
                .release_at
                .map(|released| (released - voice.start) as f64 / rate),
        };
        let amp_closed = if modular.env1_to_amp {
            envelopes_done[ENV1_PLACE]
        } else {
            modular.gates[AMP_GATE].is_none() && rounded_gate_closed(chunk_end)
        };
        let closed = gate_done(AMP_GATE) || gate_done(FILTER_GATE) || amp_closed;
        if closed {
            voice.silent = true;
        }
        if is_newest && modular.matrix.moves_weights() {
            modular.noted_weights = last_weights;
        }
        if is_newest && !modular.own_filter && count > 0 {
            modular.last_octaves = modular.shared_octaves[offset + count - 1];
            modular.last_resonance = modular.shared_resonance[offset + count - 1];
        }
    }

    /// The song's tempo now, in quarter notes a minute, which its LFOs and its effects that follow the tempo take.
    pub fn set_tempo(&mut self, tempo: f64) {
        self.lfos.set_tempo(tempo);
        for effect in self.effects.iter_mut() {
            effect.set_tempo(tempo);
        }
    }

    /// Finish the chunk's buffer: the shared filter, then the effects in order.
    pub fn finish(&mut self, frames: usize) {
        if let Sound::Modular(modular) = &mut self.sound {
            if let (Some(filter), false) = (&modular.filter, modular.own_filter) {
                for place in 0..frames {
                    let out = filter.process(
                        &mut modular.shared,
                        self.buffer[place] as f64,
                        modular.shared_octaves[place],
                        modular.shared_resonance[place],
                    );
                    self.buffer[place] = out as f32;
                }
            }
        }
        for effect in self.effects.iter_mut() {
            effect.apply(&mut self.buffer[..frames]);
        }
        // A chunk a voice played starts the effects' tail afresh; a chunk of their tail alone counts it down.
        if self.used {
            self.tail_left = self
                .effects
                .iter()
                .map(Effect::tail_samples)
                .max()
                .unwrap_or(0);
        } else {
            self.tail_left = self.tail_left.saturating_sub(frames);
        }
    }

    /// Whether the effects are still sounding after the last voice ended, and so must still run.
    pub fn rings(&self) -> bool {
        self.tail_left > 0
    }

    /// Work out the instrument's whole block from a sample: its voices, the shared filter and its effects, each
    /// voice that ended taken out, a drum's spent hit kept for the engine; what the block came to is kept in worked.
    /// It touches nothing but the instrument, so that each instrument can be worked out on a thread of its own.
    pub fn work_out(&mut self, start: i64, frames: usize) {
        let began = std::time::Instant::now();
        self.work_out_untimed(start, frames);
        self.work_seconds = began.elapsed().as_secs_f64();
    }

    /// Work out the instrument's whole block, as work_out does, untimed.
    fn work_out_untimed(&mut self, start: i64, frames: usize) {
        self.used = false;
        self.buffer[..frames].fill(0.0);
        self.ready(frames);
        self.play_voices(start, frames);
        // An instrument with no voice playing still runs while its effects ring, so that a delay's echoes are heard.
        self.worked = if !self.used && !self.rings() {
            Worked::Silent
        } else if crate::engine::safety::is_runaway(&self.buffer[..frames]) {
            Worked::RanAway
        } else {
            self.finish(frames);
            if crate::engine::safety::is_runaway(&self.buffer[..frames]) {
                Worked::RanAway
            } else {
                Worked::Sounded
            }
        };
    }

    /// Play each voice through the block, in the order they began, taking out each that ended.
    fn play_voices(&mut self, start: i64, frames: usize) {
        let mut playing = std::mem::take(&mut self.playing);
        let mut place = 0;
        while place < playing.len() {
            if self.play(&mut playing[place], start, frames) {
                place += 1;
                continue;
            }
            // Order matters for taking the oldest, so the voices after it move up.
            let mut voice = playing.remove(place);
            // The room for spent hits is as large as the room for voices, so a hit always fits.
            if let (Some(hit), true) = (voice.hit.take(), self.spent.len() < self.spent.capacity())
            {
                self.spent.push(hit);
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
    let falling = note
        .released
        .map_or(1.0, |released| 1.0 - edge(note.age - released));
    edge(note.age) * falling
}

/// Whether the note's gate has shut the Amp for good: its rounded edge after the release has ended.
fn rounded_gate_closed(note: NoteTime) -> bool {
    note.released
        .is_some_and(|released| note.age - released >= ROUNDED_EDGE_SECONDS)
}

/// Cents to a semitone.
const CENTS_A_SEMITONE: f64 = 100.0;

fn modular(spec: &Value, oscillators: &Value, rate: f64) -> Modular {
    let empty = Value::Nil;
    let oscillator = oscillators::compiled(oscillators, rate);
    // An engine of one oscillator, such as the SID's, is tuned by its Detune in cents and its Fine in tenths of one;
    // the engines of several tune each oscillator their own way and have neither.
    let tuning_cents = number(oscillators, spec::DETUNE, 0.0)
        + number(oscillators, spec::FINE, 0.0) / TENTHS_A_CENT;
    let filter_spec = field(spec, spec::FILTER).unwrap_or(&empty);
    let resonance = number(filter_spec, spec::RESONANCE, 0.0);
    let envelope_specs = list(spec, spec::ENVELOPES);
    let envelope =
        |place: usize| envelopes::compiled(envelope_specs.get(place).unwrap_or(&empty), resonance);
    let mut filter = FilterPart::compiled(filter_spec, rate);
    let amp_spec = field(spec, spec::AMP).unwrap_or(&empty);
    let gates = [
        GatePart::compiled(filter_spec, rate),
        GatePart::compiled(amp_spec, rate),
    ];
    let gates_read = |place: usize| {
        gates
            .iter()
            .flatten()
            .any(|gate| gate.reads_envelope(place))
    };
    let matrix = ModMatrix::compiled(list(spec, spec::MATRIX));
    // A cutoff moved at audio rate, by an oscillator or an LFO past hearing's bottom, is worked out every sample, so that
    // filter FM is smooth rather than stepped.
    let lfo_rates: Vec<f64> = list(spec, spec::LFOS)
        .iter()
        .map(modulators::hertz_of)
        .collect();
    let audio_rate = |source: Source| match source {
        Source::Oscillator | Source::Osc(_) => true,
        Source::Lfo(place) => lfo_rates
            .get(place)
            .is_some_and(|hertz| *hertz >= AUDIO_RATE_HERTZ),
        _ => false,
    };
    if let Some(filter) = filter.as_mut() {
        filter.every_sample = matrix.routes.iter().any(|route| {
            route.destination == Destination::Cutoff
                && (audio_rate(route.source) || route.via.is_some_and(audio_rate))
        });
    }
    let matrix_reads_env2 = matrix.uses(Source::Env2);
    let snail_reads = matrix.snail_outputs_read();
    let (connected, per_note) = (false, true);
    let env2_to_filter = !truth(spec, spec::DISCONNECT_FILTER, connected);
    let env1_to_amp = !truth(spec, spec::DISCONNECT_AMP, connected);
    // Env2 sweeps the cutoff only through an Env amount or an accent's extra sweep; with neither, nothing hears it, and
    // its level is never worked out.
    let envelopes = [
        envelope(ENV1_PLACE),
        envelope(ENV2_PLACE),
        envelope(ENV3_PLACE),
    ];
    let can_accent = envelopes.iter().any(EnvelopePart::accents);
    let env2_sweeps = env2_to_filter
        && filter
            .as_ref()
            .is_some_and(|filter| filter.amount != 0.0 || can_accent);
    Modular {
        oscillator,
        envelopes,
        memory: [EnvelopeMemory::default(); ENVELOPE_COUNT],
        own_filter: gates[FILTER_GATE].is_some() || truth(spec, spec::FILTER_PER_NOTE, per_note),
        reads_env2: env2_sweeps || matrix_reads_env2 || gates_read(ENV2_PLACE),
        env2_to_filter,
        env1_to_amp,
        matrix_reads_env2,
        snail_reads,
        noted_weights: [[0.0; WEIGHTED_COUNT]; LFO_COUNT],
        reads_env3: matrix.uses(Source::Env3) || gates_read(ENV3_PLACE),
        tuning_cents,
        filter,
        gates,
        gate_memory: [EnvelopeMemory::default(); GATE_COUNT],
        amp: amp::compiled(amp_spec),
        shared: FilterState::default(),
        shared_octaves: vec![0.0; MOST_FRAMES],
        shared_resonance: vec![0.0; MOST_FRAMES],
        last_octaves: 0.0,
        last_resonance: 0.0,
        matrix,
        last_pitch: None,
        newest: u64::MAX,
        random: Random::new(RANDOM_SEED),
    }
}

/// The envelopes' levels a sample: Env 1 always, Env 2 where something reads it, its decay short where the note asks,
/// and Env 3 where the matrix reads it. Inlined into the voice's per-sample loop.
#[inline]
fn envelope_levels(
    modular: &Modular,
    voice: &mut Voice,
    note: NoteTime,
    wants_env2: bool,
    levels: &mut [f64; ENVELOPE_COUNT],
) {
    levels[ENV1_PLACE] =
        modular.envelopes[ENV1_PLACE].level(&mut voice.envelopes[ENV1_PLACE], note, None);
    if wants_env2 {
        levels[ENV2_PLACE] = modular.envelopes[ENV2_PLACE].level(
            &mut voice.envelopes[ENV2_PLACE],
            note,
            voice.short_decay,
        );
    }
    if modular.reads_env3 {
        levels[ENV3_PLACE] =
            modular.envelopes[ENV3_PLACE].level(&mut voice.envelopes[ENV3_PLACE], note, None);
    }
}

/// A sample through the filter: its cutoff, in octaves, moved by the matrix, Env 2 through the filter's amount and the
/// note's accent, and key tracking; filtered by the voice's own filter, or, for a filter the voices share, its cutoff
/// and resonance kept by the newest voice for the shared filter to read. Inlined into the voice's per-sample loop.
#[inline]
fn filter_stage(
    modular: &mut Modular,
    voice: &mut Voice,
    wave: f64,
    (moved, env2): (&Moved, f64),
    (at, is_newest): (usize, bool),
) -> f64 {
    let Some(filter) = &modular.filter else {
        return wave;
    };
    let mut octaves = moved.cutoff;
    if modular.env2_to_filter {
        octaves += env2 * (filter.amount + voice.accent_depth) * ENVELOPE_OCTAVES;
    }
    if filter.key_track != 0.0 {
        octaves += filter.key_track * (voice.pitch - MIDDLE_C) / SEMITONES_AN_OCTAVE;
    }
    if modular.own_filter {
        return filter.process(&mut voice.filter, wave, octaves, moved.resonance);
    }
    if is_newest {
        modular.shared_octaves[at] = octaves;
        modular.shared_resonance[at] = moved.resonance;
    }
    wave
}

/// Tell a sound's modulators that keep a memory of the notes when a note began and was released, in seconds.
fn tell_release(sound: &mut Sound, began: f64, ended: f64) {
    let Sound::Modular(modular) = sound else {
        return;
    };
    let memories = modular
        .memory
        .iter_mut()
        .chain(modular.gate_memory.iter_mut());
    for memory in memories {
        memory.note_released(began, ended);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::RATE;

    /// The filter's coefficients are worked out every sample where the Mod Matrix moves its cutoff at audio rate, by the
    /// oscillator or an LFO past hearing's bottom, and every few samples where only a slow source moves it.
    #[test]
    fn an_audio_rate_route_to_the_cutoff_works_the_filter_out_every_sample() {
        let half_amount = 0.5;
        let every_sample = |source: &str, lfo_hertz: f64| {
            let route = Value::Map(vec![
                (spec::SOURCE.into(), source.into()),
                (spec::DESTINATION.into(), spec::CUTOFF.into()),
                (spec::AMOUNT.into(), half_amount.into()),
            ]);
            let (speed, percent) = crate::parts::synth::speeds::rate_at(lfo_hertz);
            let lfo = Value::Map(vec![
                (spec::SPEED.into(), speed.into()),
                (spec::RATE_PERCENT.into(), percent.into()),
            ]);
            let spec = Value::Map(vec![
                (
                    spec::FILTER.into(),
                    Value::Map(vec![(spec::TYPE.into(), spec::LADDER.into())]),
                ),
                (spec::MATRIX.into(), Value::Array(vec![route])),
                (spec::LFOS.into(), Value::Array(vec![lfo])),
            ]);
            let Sound::Modular(modular) = Patch::compiled(&spec, RATE).sound else {
                panic!("a modular sound")
            };
            modular.filter.expect("a filter").every_sample
        };
        let (slow, audio) = (5.0, 440.0);
        assert!(every_sample(spec::OSC, slow));
        assert!(every_sample(spec::LFO1, audio));
        assert!(!every_sample(spec::LFO1, slow));
        assert!(!every_sample(spec::VELOCITY, slow));
    }
}
