// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The oscillator parts a voice's Oscillators slot holds, each making the raw sound before the filter and the amp:
//!
//! - Basic: up to three band-limited table oscillators, each a waveform, a detune in cents and a level.
//! - SID: one voice of the classic home computer's chip: a triangle, saw, pulse whose width can sweep, or noise clocked by
//!   the pitch, ring modulated or synced by a second oscillator an interval away, an arpeggio stepped 50 times a second.
//! - Pocket: one voice of the handheld's chip: a pulse of one of four duties, a drawn wave of 32 steps, or a shift
//!   register's noise, and its pitch sweep moving the chip's period register 128 times a second.
//! - Acid: the acid bass's band-limited saw, or the square a transistor shapes from it.
//!
//! Tables are read with linear interpolation between samples, so that a slow note is smooth. Everything a part needs is
//! made when it is compiled; a sample is plain arithmetic.

pub mod acid;
pub mod asheville;
pub mod basic;
pub mod drum;
pub mod drum_voice;
pub mod glitch_computer;
pub mod glitch_drum;
pub mod glitch_saw;
pub mod grain;
pub mod kit;
pub mod names;
pub mod pocket;
pub mod power_cart;
pub mod sid;
pub mod tables;
pub mod texts;
pub mod ultrasawrus;

use std::sync::Arc;

use llamatron_names::spec;
use rmpv::Value;

use self::tables::{Tables, Waveform, TABLE_MASK, TABLE_SIZE};
use crate::dsp::one_pole::OnePoleHighpass;
use crate::dsp::stereo_chorus::ChorusDepth;
use crate::dsp::{
    blep, OCTAVE, SEMITONES_AN_OCTAVE, SHARE_BITS, SHARE_SHIFT, SPLITMIX_LAST,
    SPLITMIX_MULTIPLIERS, SPLITMIX_SHIFTS,
};
use crate::parts::{Control, Offers, Part, Preset, Setting, Unit};
use crate::protocol::values::{list, number, numbers, truth, word};
use crate::registry::{self, Registered};

const MIDDLE_A: f64 = 69.0;
const A_FREQUENCY: f64 = 440.0;
const NARROWEST: f64 = 0.1;
/// A pulse's width where nothing moves it: a square.
const PULSE_MIDDLE: f64 = 0.5;
const WIDEST: f64 = 0.9;
/// The most of a cycle a band-limited wave moves a sample: just under half, the highest a sample rate holds.
const MOST_STEP: f64 = 0.45;
const FRAMES_PER_SECOND: f64 = 50.0;
const NOISE_STEPS_PER_CYCLE: f64 = 16.0;
const SID_NOISE_STEPS_PER_CYCLE: f64 = 64.0;
const SWEEP_TICKS: f64 = 128.0;
const CHIP_CLOCK: f64 = 131072.0;
const LONGEST_PERIOD: i64 = 2047;
const PERIODS: f64 = 2048.0;

/// A MIDI number's frequency in hertz, equal tempered from A 440.
pub fn frequency_of(pitch: f64) -> f64 {
    unclamped_frequency_of(pitch.clamp(LOWEST_PITCH, HIGHEST_PITCH))
}

/// A MIDI number's frequency in hertz, equal tempered from A 440, at any pitch, as an oscillator running below hearing
/// takes it.
pub fn unclamped_frequency_of(pitch: f64) -> f64 {
    A_FREQUENCY * OCTAVE.powf((pitch - MIDDLE_A) / SEMITONES_AN_OCTAVE)
}

/// The lowest and highest pitch any oscillator plays, about 8 Hz and 20 kHz, whatever the pitch envelope, the Mod
/// Matrix, an audio-rate LFO or a glide asks: a protection of ears and speakers no patch can turn off, so that no
/// modulation drives an oscillator to a subsonic thump or past hearing.
pub const LOWEST_PITCH: f64 = 0.0;
pub const HIGHEST_PITCH: f64 = 135.0;

/// A table read at a fractional position, interpolated between its two nearest samples.
#[inline]
fn read(table: &[f32], position: f64) -> f64 {
    let whole = position.floor();
    let index = whole as usize & TABLE_MASK;
    let next = (index + 1) & TABLE_MASK;
    let fraction = position - whole;
    let here = table[index] as f64;
    here + (table[next] as f64 - here) * fraction
}

/// A read position brought back into the table, by a subtraction, since a read never moves a whole table in a sample (its
/// frequency stays under half the rate) and a remainder of floats is slow.
#[inline]
fn wrapped(position: f64) -> f64 {
    if position >= TABLE_SIZE as f64 {
        position - TABLE_SIZE as f64
    } else {
        position
    }
}

/// What one voice's oscillators keep from sample to sample.
#[derive(Clone, Copy, Default)]
pub struct OscillatorState {
    pub phases: [f64; MOST_OSCILLATORS],
    pub second_phase: f64,
    pub period: i64,
    pub ticks: i64,
    pub band: usize,
    /// The pitch the read speeds were last worked out for, and those speeds, so that a note whose pitch nothing
    /// moves works out its powers of two once, not every sample.
    pub speeds_for: f64,
    pub speeds: [f64; MOST_OSCILLATORS],
    /// Oh3's coupling into its filter, a one-pole high-pass, made as its note begins, or the first time the voice plays
    /// Oh3, where a note began on another oscillator type and its sound changed to Oh3 while it sounded.
    pub coupling: Option<OnePoleHighpass>,
    /// Asheville: each oscillator's last value, which the Mod Matrix's Osc 1 to Osc 3 sources read; its noise's state;
    /// the mixer's last output, which Feedback loops back; and when the note began after the instrument started, with
    /// the voice's own random number, from which each oscillator's drift is its own.
    pub sides: [f64; OWN_OSCILLATORS],
    pub noise_state: u64,
    pub last_out: f64,
    /// Asheville: each oscillator's sub-oscillator's phase.
    pub sub_phases: [f64; OWN_OSCILLATORS],
    /// The SID's synced wave: its phase in cycles, and the share of a jump's smoothing owed to the next sample.
    pub sync_phase: f64,
    pub sync_next: f64,
    pub began: f64,
    pub random: f64,
    /// Asheville: each oscillator's fast jitter, in cents before Drift scales it, and the seeded noise it is drawn from.
    pub jitter: [f64; OWN_OSCILLATORS],
    pub jitter_noise: u64,
    pub glitch_computer: glitch_computer::GlitchComputerState,
    pub glitch_saw: glitch_saw::GlitchSawState,
    pub glitch_drum: glitch_drum::GlitchDrumState,
    pub ultrasawrus: ultrasawrus::UltrasawrusState,
    pub power_cart: power_cart::PowerCartState,
}

/// One of Basic's oscillators: its waveform, made every sample by voice/blep.rs, its detune in cents and its level.
pub struct Partial {
    waveform: Waveform,
    cents: f64,
    level: f64,
}

/// An oscillator type as its entry builds it.
pub enum OscillatorPart {
    /// What a type no registry holds plays: nothing.
    Silent,
    Basic {
        partials: Vec<Partial>,
    },
    Sid {
        wave: SidWave,
        /// The chip's own saw and triangle, through its uneven DAC.
        chip_saw: Tables,
        triangle: Tables,
        noise: Arc<Vec<f32>>,
        pulse_width: f64,
        /// The chip's Ring and Sync switches, each on or off, both on together as the chip allows.
        ring: bool,
        sync: bool,
        interval: f64,
        arpeggio: Vec<f64>,
    },
    Pocket {
        tables: Option<Tables>,
        noise: Option<Arc<Vec<f32>>>,
        sweep_pace: i64,
        sweep_up: bool,
        sweep_step: i64,
    },
    /// Asheville: three free-running oscillators into an overloading mixer (asheville.rs).
    Asheville(Box<asheville::Asheville>),
    /// Oh3: Open303's saw or its shaped square, each its own band-limited tables (acid.rs).
    Acid {
        tables: Tables,
        tuning: f64,
        rate: f64,
    },
    GlitchComputer(Box<glitch_computer::GlitchComputer>),
    GlitchSaw(Box<glitch_saw::GlitchSaw>),
    GlitchDrum(Box<glitch_drum::GlitchDrum>),
    Ultrasawrus(Box<ultrasawrus::Ultrasawrus>),
    PowerCart(Box<power_cart::PowerCart>),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SidWave {
    Triangle,
    Saw,
    Pulse,
    Noise,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ChipVoice {
    Pulse,
    Wave,
    Noise,
}

/// The oscillators a spec describes, built by their registry's entry; a type no entry holds sounds nothing.
pub fn compiled(spec: &Value, rate: f64) -> OscillatorPart {
    let named = word(spec, spec::TYPE, spec::BASIC);
    match registry::entry(REGISTRY, named) {
        Some(entry) => (entry.build)(spec, rate),
        None => OscillatorPart::Silent,
    }
}

/// How an oscillator type is built: from its spec, at a sample rate.
pub type Build = fn(&Value, f64) -> OscillatorPart;

pub static DETUNE: Setting = Setting::new(
    spec::DETUNE,
    texts::MSG_DETUNE,
    Control::bounded(-100, 100, texts::MSG_DETUNE_UNIT),
    Preset::Whole(0),
);
pub static FINE: Setting = Setting::new(
    spec::FINE,
    texts::MSG_FINE,
    Control::gauge(-100, 100, Unit::TenthCents),
    Preset::Whole(0),
);

/// What a type of one oscillator gives the Mod Matrix: its oscillator, Osc 1, to read, and its pitch, pulse width,
/// detune and fine to move.
pub static ONE_OSCILLATOR: Offers = Offers {
    sources: &[spec::OSC],
    destinations: &[spec::PITCH, spec::PULSE_WIDTH, spec::DETUNE, spec::FINE],
};

/// What a type of oscillators plays: voices of its oscillators, as many as its Voices setting says or only ever one, as a
/// monosynth with no Voices setting does, or in their place one drum's hits or a kit's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plays {
    Voices,
    OneVoice,
    Hits,
    Kit,
}

impl Plays {
    /// Whether it plays voices of its oscillators, however many.
    pub fn has_voices(self) -> bool {
        matches!(self, Plays::Voices | Plays::OneVoice)
    }
}

/// Where a type sounds best. Only an instrument of one drum offers those for drums, only a kit offers kits, and neither
/// offers any other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Range {
    Any,
    Bass,
    Chords,
    Drum,
    Kit,
}

/// One oscillator type: its name, its description, how it is built, what it plays and where it sounds best.
pub struct Entry {
    pub name: &'static str,
    pub part: &'static Part,
    pub build: Build,
    pub plays: Plays,
    pub range: Range,
    pub glide: GlideSupport,
}

/// Whether a type offers Glide, sliding from one note into the next when it plays one note at a time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GlideSupport {
    Offered,
    Never,
}

/// Whether the oscillator type of a name offers Glide; a name no registry holds offers none.
pub fn offers_glide(name: &str) -> bool {
    registry::entry(REGISTRY, name).is_some_and(|entry| entry.glide == GlideSupport::Offered)
}

impl Registered for Entry {
    fn name(&self) -> &'static str {
        self.name
    }

    fn part(&self) -> Option<&'static Part> {
        Some(self.part)
    }

    fn shown_name(&self) -> &'static str {
        self.part.shown_name
    }
}

/// What a type of oscillators plays, by its name; voices for a name no entry holds.
pub fn plays(name: &str) -> Plays {
    registry::entry(REGISTRY, name).map_or(Plays::Voices, |entry| entry.plays)
}

/// Where a type sounds best, by its name.
pub fn range(name: &str) -> Range {
    registry::entry(REGISTRY, name).map_or(Range::Any, |entry| entry.range)
}

/// Whether the oscillators a spec describes offer Glide, their type the one a spec that names none plays.
pub fn offers_glide_of(spec: &Value) -> bool {
    offers_glide(word(spec, spec::TYPE, spec::BASIC))
}

/// What the oscillators a spec describes play, their type the one a spec that names none plays unless given.
pub fn plays_of(spec: &Value) -> Plays {
    plays(word(spec, spec::TYPE, spec::BASIC))
}

/// Every oscillator type, the one list of them, in the order its picker offers them.
pub static REGISTRY: &[Entry] = &[
    Entry {
        name: basic::BASIC.name,
        part: &basic::BASIC,
        build: |spec, _rate| basic::compiled(spec),
        plays: Plays::Voices,
        range: Range::Any,
        glide: GlideSupport::Offered,
    },
    Entry {
        name: asheville::ASHEVILLE.name,
        part: &asheville::ASHEVILLE,
        build: |spec, _rate| OscillatorPart::Asheville(Box::new(asheville::compiled(spec))),
        plays: Plays::OneVoice,
        range: Range::Any,
        glide: GlideSupport::Offered,
    },
    Entry {
        name: sid::SID.name,
        part: &sid::SID,
        build: sid::compiled,
        plays: Plays::Voices,
        range: Range::Any,
        glide: GlideSupport::Never,
    },
    Entry {
        name: pocket::POCKET.name,
        part: &pocket::POCKET,
        build: pocket::compiled,
        plays: Plays::Voices,
        range: Range::Any,
        glide: GlideSupport::Never,
    },
    Entry {
        name: acid::ACID.name,
        part: &acid::ACID,
        build: acid::compiled,
        plays: Plays::OneVoice,
        range: Range::Bass,
        glide: GlideSupport::Offered,
    },
    Entry {
        name: drum::DRUM.name,
        part: &drum::DRUM,
        build: |_spec, _rate| OscillatorPart::Silent,
        plays: Plays::Hits,
        range: Range::Drum,
        glide: GlideSupport::Never,
    },
    Entry {
        name: kit::KIT.name,
        part: &kit::KIT,
        build: |_spec, _rate| OscillatorPart::Silent,
        plays: Plays::Kit,
        range: Range::Kit,
        glide: GlideSupport::Never,
    },
    Entry {
        name: glitch_computer::GLITCH_COMPUTER.name,
        part: &glitch_computer::GLITCH_COMPUTER,
        build: glitch_computer::compiled,
        plays: Plays::Voices,
        range: Range::Any,
        glide: GlideSupport::Never,
    },
    Entry {
        name: glitch_saw::GLITCH_SAW.name,
        part: &glitch_saw::GLITCH_SAW,
        build: glitch_saw::compiled,
        plays: Plays::Voices,
        range: Range::Bass,
        glide: GlideSupport::Never,
    },
    Entry {
        name: glitch_drum::GLITCH_DRUM.name,
        part: &glitch_drum::GLITCH_DRUM,
        build: glitch_drum::compiled,
        plays: Plays::Voices,
        range: Range::Drum,
        glide: GlideSupport::Offered,
    },
    Entry {
        name: ultrasawrus::ULTRASAWRUS.name,
        part: &ultrasawrus::ULTRASAWRUS,
        build: ultrasawrus::compiled,
        plays: Plays::Voices,
        range: Range::Chords,
        glide: GlideSupport::Offered,
    },
    Entry {
        name: power_cart::POWER_CART.name,
        part: &power_cart::POWER_CART,
        build: power_cart::compiled,
        plays: Plays::Voices,
        range: Range::Any,
        glide: GlideSupport::Never,
    },
];

/// Every oscillator type, each its name and its name on the picker.
pub fn offered() -> Vec<(&'static str, &'static str)> {
    registry::offered(REGISTRY)
}

/// The description of the oscillator type of a name, where one is registered.
pub fn oscillator(name: &str) -> Option<&'static Part> {
    registry::part(REGISTRY, name)
}

/// What mixes a note's random number and an oscillator's place into a seed of their own: the golden ratio as a
/// 64-bit number, the usual odd constant of such hashes.
const PHASE_MIX: u64 = crate::dsp::GOLDEN_GAMMA;

/// Where a free-running oscillator is in its cycle as a note starts, from the note's random number, from -1 to 1, and the
/// oscillator's place: each oscillator its own draw, unrelated to the others', so that no two start near together more
/// often than chance would have them.
pub fn free_phase(random: f64, place: usize) -> f64 {
    // A SplitMix64 step of the random number's bits and the place, its top 53 bits a share of a cycle.
    let mut bits = random.to_bits() ^ (place as u64 + 1).wrapping_mul(PHASE_MIX);
    bits = (bits ^ (bits >> SPLITMIX_SHIFTS[0])).wrapping_mul(SPLITMIX_MULTIPLIERS[0]);
    bits = (bits ^ (bits >> SPLITMIX_SHIFTS[1])).wrapping_mul(SPLITMIX_MULTIPLIERS[1]);
    bits ^= bits >> SPLITMIX_SHIFTS[SPLITMIX_LAST];
    (bits >> SHARE_SHIFT) as f64 / (1u64 << SHARE_BITS) as f64
}

/// What moves the oscillators at one sample: semitones of pitch, the Mod Matrix's Detune and Fine among them, a share of
/// the pulse's width, and semitones added to the SID's Interval.
#[derive(Clone, Copy, Default)]
pub struct Moves {
    pub pitch: f64,
    pub width: f64,
    pub interval: f64,
    /// What the Mod Matrix moves each of Asheville's oscillators alone by: its pitch in semitones, its Detune and Fine
    /// with it, and its pulse width.
    pub osc_pitch: [f64; OWN_OSCILLATORS],
    pub osc_width: [f64; OWN_OSCILLATORS],
    /// What the Mod Matrix moves each of Asheville's oscillators' Mix by, and Basic's oscillator's Level, a share of
    /// full either way, unrounded.
    pub osc_mix: [f64; OWN_OSCILLATORS],
    pub level: f64,
    /// What moves each setting of the type's own, as a share of its whole range either way.
    pub of_type: [f64; type_move::COUNT],
}

/// The index in `Moves::of_type` of each setting that the Mod Matrix moves. Only one type sounds in a voice, so the
/// types share the indexes.
pub mod type_move {
    pub const GRAIN: usize = 0;
    pub const TONE: usize = 1;
    pub const DRIVEN_BY: usize = 2;
    pub const FOLD_OVER: usize = 1;
    pub const BLUR: usize = 2;
    pub const SHRED: usize = 3;
    pub const LOW_PASS: usize = 4;
    pub const ENVELOPE: usize = 5;
    pub const ENV_MOD: usize = 6;
    pub const HARMONICS: usize = 1;
    pub const SPREAD: usize = 2;
    pub const MORPH: usize = 3;
    pub const FOLD: usize = 4;
    pub const ATTACK: usize = 5;
    pub const HOLD: usize = 6;
    pub const DECAY: usize = 7;
    pub const CURVE: usize = 8;
    pub const BEND: usize = 9;
    pub const BEND_TIME: usize = 10;
    pub const OCTAVE_UP: usize = 3;
    pub const OCTAVE_DOWN: usize = 4;
    pub const SUB: usize = 5;
    pub const DRIVE: usize = 6;
    pub const COUNT: usize = 11;
}

/// How many oscillators of Asheville's the Mod Matrix moves one by one.
pub const OWN_OSCILLATORS: usize = asheville::OSCILLATOR_COUNT;
/// The most oscillators an engine has, each a phase and a speed of a voice's own.
pub const MOST_OSCILLATORS: usize = asheville::OSCILLATOR_COUNT;

/// Whether a pitch sweep starts again as a note's pitch changes: on a note struck, not through a slide.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Sweep {
    Restarts,
    GoesOn,
}

impl OscillatorPart {
    /// Seed what makes the instrument's oscillators a unit of their own by a number, such as the instrument's; only an
    /// oscillator whose parts drift takes one.
    pub fn seed_unit(&mut self, seed: u64) {
        match self {
            OscillatorPart::Asheville(asheville) => asheville.seed(seed),
            OscillatorPart::GlitchComputer(computer) => computer.seed(seed),
            OscillatorPart::GlitchSaw(saw) => saw.seed(seed),
            _ => {}
        }
    }

    /// Ready a voice's state as its note begins.
    pub fn begin(&self, state: &mut OscillatorState, pitch: f64) {
        *state = OscillatorState::default();
        if let OscillatorPart::GlitchComputer(computer) = self {
            computer.begin(state, pitch);
        }
        if let OscillatorPart::GlitchSaw(saw) = self {
            saw.begin(state, pitch);
        }
        if let OscillatorPart::Acid { rate, .. } = self {
            state.coupling = Some(OnePoleHighpass::new(acid::COUPLING_HIGHPASS_HZ, *rate));
        }
        self.retune(state, pitch, Sweep::Restarts);
    }

    /// Tune what a type holds of the note's pitch to a note it now plays, as a restrike or a slide makes it play: the
    /// handheld chip's period register, set from the pitch, its sweep starting again from there where a new note is
    /// struck, as one written to the chip does, and going on through a slide. A type that reads the pitch as it plays
    /// holds nothing of it.
    pub fn retune(&self, state: &mut OscillatorState, pitch: f64, sweep: Sweep) {
        if let OscillatorPart::Pocket { .. } = self {
            state.period = ((PERIODS - CHIP_CLOCK / frequency_of(pitch)).round() as i64)
                .clamp(0, LONGEST_PERIOD);
            if sweep == Sweep::Restarts {
                state.ticks = 0;
            }
        }
        if let OscillatorPart::PowerCart(cart) = self {
            cart.retune(state, pitch, sweep);
        }
        if sweep == Sweep::Restarts {
            self.strike(state);
        }
    }

    /// Fires a type's own envelope.
    fn strike(&self, state: &mut OscillatorState) {
        match self {
            OscillatorPart::GlitchSaw(saw) => saw.strike(state),
            OscillatorPart::GlitchDrum(drum) => drum.strike(state),
            _ => {}
        }
    }

    /// Whether a note rings past its end, by an envelope of the oscillator's own.
    pub fn rings_out(&self) -> bool {
        match self {
            OscillatorPart::GlitchSaw(saw) => saw.rings_out(),
            OscillatorPart::GlitchDrum(_) => true,
            _ => false,
        }
    }

    /// The pitch that a percussion instrument's middle note plays, if it is not its own.
    pub fn percussion_pitch(&self) -> Option<f64> {
        match self {
            OscillatorPart::GlitchDrum(_) => Some(glitch_drum::PERCUSSION_PITCH),
            _ => None,
        }
    }

    /// Set a voice's free-running oscillators going as its note begins, at phases of the voice's own, and say when the note
    /// began after the instrument started, for the oscillators that drift by it.
    pub fn free_run(&self, state: &mut OscillatorState, random: f64, began: f64) {
        state.random = random;
        state.began = began;
        match self {
            OscillatorPart::Asheville(asheville) => asheville.begin(state, random),
            // Each of Basic's oscillators runs free, starting the note at a phase of its own: oscillators that all
            // started together would lock, so that a saw and a square in tune add up to one fixed wave, a saw an octave
            // up, rather than mixing.
            OscillatorPart::Basic { .. } => {
                for (place, phase) in state.phases.iter_mut().enumerate() {
                    *phase = free_phase(random, place);
                }
            }
            OscillatorPart::GlitchComputer(computer) => {
                computer.free_run(state, free_phase(random, 0));
            }
            OscillatorPart::GlitchSaw(saw) => saw.free_run(state, random),
            OscillatorPart::Ultrasawrus(stack) => stack.free_run(state, random),
            OscillatorPart::PowerCart(cart) => cart.free_run(state, random),
            _ => {}
        }
    }

    /// Choose the table band for the chunk ahead, once a chunk, from the highest pitch the note will sound: its pitch, the
    /// most the modulation bent it up over the last chunk, and an arpeggio's highest step, so that a pitch modulated up
    /// fast, as analog-style FM does, reads a table cut low enough not to fold its harmonics back down.
    pub fn choose_band(&self, state: &mut OscillatorState, pitch: f64, reach: f64) {
        let highest_step = match self {
            OscillatorPart::Sid { arpeggio, .. } => arpeggio.iter().copied().fold(0.0, f64::max),
            _ => 0.0,
        };
        let frequency = match self {
            OscillatorPart::Pocket { .. } => {
                CHIP_CLOCK / (PERIODS - state.period as f64)
                    * OCTAVE.powf(reach / SEMITONES_AN_OCTAVE)
            }
            _ => frequency_of(pitch + reach + highest_step),
        };
        state.band = tables::band_of(frequency);
    }

    /// Whether its left and right differ.
    pub fn is_stereo(&self) -> bool {
        match self {
            OscillatorPart::Ultrasawrus(stack) => stack.is_stereo(),
            _ => false,
        }
    }

    /// How deep a chorus its instrument's notes go through together.
    pub fn chorus(&self) -> Option<ChorusDepth> {
        match self {
            OscillatorPart::Ultrasawrus(stack) => stack.chorus(),
            _ => None,
        }
    }

    #[inline]
    pub fn sample(&self, state: &mut OscillatorState, note: SampledNote) -> OscillatorSample {
        let SampledNote {
            pitch,
            seconds,
            moves,
            rate,
        } = note;
        match self {
            OscillatorPart::Basic { partials } => {
                OscillatorSample::mono(basic::basic_sample(partials, state, pitch, moves, rate))
            }
            OscillatorPart::Sid { .. } => {
                OscillatorSample::mono(self.sid_sample(state, pitch, seconds, moves, rate))
            }
            OscillatorPart::Pocket { .. } => {
                OscillatorSample::ending(self.pocket_sample(state, seconds, moves, rate))
            }
            OscillatorPart::Acid { tables, tuning, .. } => {
                let sounded = pitch + tuning + moves.pitch;
                OscillatorSample::mono(acid::acid_sample(tables, state, sounded, rate))
            }
            OscillatorPart::Asheville(asheville) => {
                OscillatorSample::mono(asheville.sample(state, pitch, seconds, moves, rate))
            }
            OscillatorPart::GlitchComputer(computer) => {
                OscillatorSample::mono(computer.sample(state, pitch, moves))
            }
            OscillatorPart::GlitchSaw(saw) => {
                OscillatorSample::ending(saw.sample(state, pitch, moves))
            }
            OscillatorPart::GlitchDrum(drum) => {
                OscillatorSample::ending(drum.sample(state, pitch, moves))
            }
            OscillatorPart::Ultrasawrus(stack) => stack.sample(state, pitch, moves),
            OscillatorPart::PowerCart(cart) => OscillatorSample::ending(cart.sample(state, note)),
            OscillatorPart::Silent => OscillatorSample::mono(0.0),
        }
    }
}

/// What a sample of an oscillator is worked out from: the note's pitch, how far into it, and what moves it.
#[derive(Clone, Copy)]
pub struct SampledNote {
    pub pitch: f64,
    pub seconds: f64,
    pub moves: Moves,
    pub rate: f64,
}

impl SampledNote {
    /// A note at the tests' rate that nothing moves.
    #[cfg(test)]
    pub(crate) fn unmoved(pitch: f64) -> SampledNote {
        SampledNote {
            pitch,
            seconds: 0.0,
            moves: Moves::default(),
            rate: crate::dsp::testing::RATE,
        }
    }
}

/// A sample of an oscillator, and whether it has gone silent for good.
#[derive(Clone, Copy)]
pub struct OscillatorSample {
    pub left: f64,
    pub right: f64,
    pub is_over: bool,
}

impl OscillatorSample {
    #[inline]
    pub fn mono(value: f64) -> OscillatorSample {
        OscillatorSample::stereo(value, value)
    }

    #[inline]
    pub fn stereo(left: f64, right: f64) -> OscillatorSample {
        OscillatorSample {
            left,
            right,
            is_over: false,
        }
    }

    #[inline]
    fn ending(sampled: (f64, bool)) -> OscillatorSample {
        let (value, is_over) = sampled;
        OscillatorSample {
            left: value,
            right: value,
            is_over,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::{RATE, SECOND, TENTH_SECOND};

    /// The most a wave's crossings may stray from its pitch's frequency.
    const CROSSINGS_STRAY: f64 = 2.0;

    /// No pitch, however far modulation moves it, plays outside about 8 Hz to 20 kHz: never under MIDI's lowest note.
    #[test]
    fn every_oscillator_frequency_is_held_within_hearing() {
        let (far_above, far_below) = (400.0, -300.0);
        assert_eq!(frequency_of(far_above), frequency_of(HIGHEST_PITCH));
        assert_eq!(frequency_of(far_below), frequency_of(LOWEST_PITCH));
        let (top_of_hearing, bottom_of_hearing) = (20_000.0, 8.0);
        assert!(
            frequency_of(HIGHEST_PITCH) < top_of_hearing
                && frequency_of(LOWEST_PITCH) > bottom_of_hearing
        );
    }

    /// A note bent up by its modulation reads the table of the highest pitch it reaches, cut lower, so that analog-style
    /// FM does not fold harmonics back down; a note bent nowhere reads its own pitch's table.
    #[test]
    fn a_note_bent_up_reads_the_table_of_its_highest_pitch() {
        let spec = Value::Map(vec![(spec::TYPE.into(), spec::ACID.into())]);
        let part = compiled(&spec, RATE);
        let mut state = OscillatorState::default();
        let (pitch, two_octaves) = (60.0, 24.0);
        part.choose_band(&mut state, pitch, 0.0);
        let own = state.band;
        part.choose_band(&mut state, pitch, two_octaves);
        assert!(state.band > own, "{} against {own}", state.band);
    }

    /// A hard-synced saw is smoothed at its sync's jumps: from sample to sample it never leaps the full height a naive
    /// sync makes, and it stays within its bounds.
    #[test]
    fn a_synced_saw_is_smoothed_at_its_jumps() {
        let mut state = OscillatorState::default();
        let (slave, master, width) = (3_100.0, 440.0, 0.5);
        let values: Vec<f64> = (0..TENTH_SECOND)
            .map(|_| sid::sid_synced(SidWave::Saw, &mut state, slave, master, width, RATE))
            .collect();
        let pair = 2;
        let most_leap = values
            .windows(pair)
            .map(|pair| (pair[1] - pair[0]).abs())
            .fold(0.0, f64::max);
        let (naive_leap, smoothed, bound) = (2.0, 0.95, 1.5);
        assert!(most_leap < naive_leap * smoothed, "{most_leap}");
        assert!(values.iter().all(|value| value.abs() < bound));
    }

    /// A note of an oscillator part from its spec, a second of it at a pitch.
    fn played(pairs: Vec<(&str, Value)>, pitch: f64) -> Vec<f64> {
        let spec = Value::Map(
            pairs
                .into_iter()
                .map(|(key, value)| (Value::from(key), value))
                .collect(),
        );
        let part = compiled(&spec, RATE);
        let mut state = OscillatorState::default();
        part.begin(&mut state, pitch);
        part.choose_band(&mut state, pitch, 0.0);
        (0..SECOND)
            .map(|place| {
                let note = SampledNote {
                    pitch,
                    seconds: place as f64 / RATE,
                    moves: Moves::default(),
                    rate: RATE,
                };
                part.sample(&mut state, note).left
            })
            .collect()
    }

    /// How many times a second a wave crosses zero upward, which for a plain wave is its pitch's frequency.
    fn crossings(samples: &[f64]) -> usize {
        let pair = 2;
        samples
            .windows(pair)
            .filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0)
            .count()
    }

    /// Each of Basic's waveforms plays at its note's frequency and within full scale.
    #[test]
    fn every_basic_waveform_plays_at_its_pitch() {
        let (pitch, hertz) = (57.0, 220.0);
        for waveform in [
            spec::SINE,
            spec::SAW,
            spec::SQUARE,
            spec::TRIANGLE,
            spec::PULSE,
        ] {
            let oscillator = Value::Map(vec![(spec::WAVEFORM.into(), waveform.into())]);
            let samples = played(
                vec![
                    (spec::TYPE, spec::BASIC.into()),
                    (spec::OSCILLATORS, Value::Array(vec![oscillator])),
                ],
                pitch,
            );
            let bound = 1.1;
            assert!(
                samples.iter().all(|sample| sample.abs() <= bound),
                "{waveform}"
            );
            assert!(
                (crossings(&samples) as f64 - hertz).abs() <= CROSSINGS_STRAY,
                "{waveform} {}",
                crossings(&samples)
            );
        }
    }

    /// The Pocket's pulse and wave channels play at the note's frequency, the chip's period rounding it to a hair, and
    /// its noise channel is noise, pitched by the note: far more crossings than its pitch.
    #[test]
    fn the_pockets_channels_play_their_notes() {
        let (pitch, hertz) = (57.0, 220.0);
        for voice in [spec::PULSE, spec::WAVE] {
            let samples = played(
                vec![
                    (spec::TYPE, spec::POCKET.into()),
                    (spec::CHIP_VOICE, voice.into()),
                ],
                pitch,
            );
            let (bound, rounded_stray) = (1.1, 3.0);
            assert!(
                samples.iter().all(|sample| sample.abs() <= bound),
                "{voice}"
            );
            assert!(
                (crossings(&samples) as f64 - hertz).abs() <= rounded_stray,
                "{voice} {}",
                crossings(&samples)
            );
        }
        let noise = played(
            vec![
                (spec::TYPE, spec::POCKET.into()),
                (spec::CHIP_VOICE, spec::NOISE.into()),
            ],
            pitch,
        );
        let far_more = 2;
        assert!(
            crossings(&noise) > far_more * hertz as usize,
            "{}",
            crossings(&noise)
        );
    }

    /// Oh3's saw and square play at the note's frequency, the saw through its coupling high-pass, within bounds.
    #[test]
    fn oh3s_waves_play_at_their_pitch() {
        let (pitch, hertz) = (45.0, 110.0);
        for wave in [spec::SAW, spec::SQUARE] {
            let samples = played(
                vec![
                    (spec::TYPE, spec::ACID.into()),
                    (spec::ACID_WAVE, wave.into()),
                ],
                pitch,
            );
            let bound = 1.5;
            assert!(samples.iter().all(|sample| sample.abs() <= bound), "{wave}");
            assert!(
                (crossings(&samples) as f64 - hertz).abs() <= CROSSINGS_STRAY,
                "{wave} {}",
                crossings(&samples)
            );
        }
    }

    /// A synced SID wave sounds at the note played: its master runs at the note, so that its lowest strong partial is the
    /// note's, whatever the Interval tunes the synced wave to.
    #[test]
    fn a_synced_sid_wave_sounds_at_its_note() {
        let a_fifth = 7.0;
        let (pitch, hertz) = (57.0, 220usize);
        let pairs = vec![
            (spec::TYPE, Value::from(spec::SID)),
            (spec::WAVE, Value::from(spec::SAW)),
            (spec::SYNC_ON, Value::from(true)),
            (spec::INTERVAL, Value::from(a_fifth)),
        ];
        let out: Vec<f64> = played(pairs, pitch);
        let mut bins: Vec<rustfft::num_complex::Complex<f64>> = out
            .iter()
            .map(|sample| rustfft::num_complex::Complex::new(*sample, 0.0))
            .collect();
        rustfft::FftPlanner::new()
            .plan_fft_forward(SECOND)
            .process(&mut bins);
        let (strong_share, half, lowest_read, highest_read, near) = (0.05, 2.0, 20, 2000, 2);
        let strong = strong_share * SECOND as f64 / half;
        let lowest = (lowest_read..highest_read).find(|bin| bins[*bin].norm() > strong);
        assert!(
            lowest.is_some_and(|bin| bin.abs_diff(hertz) <= near),
            "lowest strong partial {lowest:?} Hz"
        );
    }
}
