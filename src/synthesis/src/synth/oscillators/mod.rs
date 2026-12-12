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

pub mod asheville;
pub mod basic;
pub(crate) mod chip;
pub(crate) mod detuning;
pub mod drum;
pub mod drum_voice;
pub(crate) mod glitch_computer;
pub(crate) mod glitch_drum;
pub(crate) mod grain;
pub mod kit;
pub(crate) mod oh3;
pub(crate) mod pocket;
pub(crate) mod power_cart;
pub(crate) mod sid;
pub(crate) mod tables;
#[cfg(test)]
pub(crate) mod testing;
pub mod text;
pub(crate) mod ultrasawrus;

use std::sync::Arc;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, ObjectLayout, ObjectSetting};
use llamatron_core::editing::edited::{SavedObject, SavedObjectAccess};
use llamatron_strings::synths;
use llamatron_strings::utils::pairs::lookup;

use self::tables::{Tables, Waveform, TABLE_MASK, TABLE_SIZE};
use crate::constants::spec;
use crate::dsp::one_pole::OnePoleHighpass;
use crate::dsp::stereo_chorus::ChorusDepth;
use crate::dsp::{
    blep, OCTAVE, SEMITONES_AN_OCTAVE, SHARE_BITS, SHARE_SHIFT, SPLITMIX_LAST,
    SPLITMIX_MULTIPLIERS, SPLITMIX_SHIFTS,
};
use crate::registry::{self, Registered};
use crate::synth::text::MSG_PART_HEADINGS;
use crate::values::word;
use crate::{MatrixOffers, Part, PartConfig};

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
pub(crate) fn unclamped_frequency_of(pitch: f64) -> f64 {
    A_FREQUENCY * OCTAVE.powf((pitch - MIDDLE_A) / SEMITONES_AN_OCTAVE)
}

/// The lowest and highest pitch any oscillator plays, about 8 Hz and 20 kHz, whatever the pitch envelope, the Mod
/// Matrix, an audio-rate LFO or a glide asks: a protection of ears and speakers no patch can turn off, so that no
/// modulation drives an oscillator to a subsonic thump or past hearing.
pub(crate) const LOWEST_PITCH: f64 = 0.0;
pub(crate) const HIGHEST_PITCH: f64 = 135.0;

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
    pub(crate) phases: [f64; MOST_OSCILLATORS],
    pub(crate) second_phase: f64,
    pub(crate) period: i64,
    pub(crate) ticks: i64,
    pub(crate) band: usize,
    /// The pitch the read speeds were last worked out for, and those speeds, so that a note whose pitch nothing
    /// moves works out its powers of two once, not every sample.
    pub(crate) speeds_for: f64,
    pub(crate) speeds: [f64; MOST_OSCILLATORS],
    /// Oh3's coupling into its filter, a one-pole high-pass, made as its note begins, or the first time the voice plays
    /// Oh3, where a note began on another oscillator type and its sound changed to Oh3 while it sounded.
    pub(crate) coupling: Option<OnePoleHighpass>,
    /// Asheville: each oscillator's last value, which the Mod Matrix's Osc 1 to Osc 3 sources read; its noise's state;
    /// the mixer's last output, which Feedback loops back; and when the note began after the instrument started, with
    /// the voice's own random number, from which each oscillator's drift is its own.
    pub sides: [f64; OWN_OSCILLATORS],
    pub(crate) noise_state: u64,
    pub(crate) last_out: f64,
    /// Asheville: each oscillator's sub-oscillator's phase.
    pub(crate) sub_phases: [f64; OWN_OSCILLATORS],
    /// The SID's synced wave: its phase in cycles, and the share of a jump's smoothing owed to the next sample.
    pub(crate) sync_phase: f64,
    pub(crate) sync_next: f64,
    pub(crate) began: f64,
    pub(crate) random: f64,
    /// Asheville: each oscillator's fast jitter, in cents before Drift scales it, and the seeded noise it is drawn from.
    pub(crate) jitter: [f64; OWN_OSCILLATORS],
    pub(crate) jitter_noise: u64,
    pub(crate) glitch_computer: glitch_computer::GlitchComputerState,
    pub(crate) glitch_drum: glitch_drum::GlitchDrumState,
    pub(crate) ultrasawrus: ultrasawrus::UltrasawrusState,
    pub(crate) power_cart: power_cart::PowerCartState,
}

/// One of Basic's oscillators: its waveform, made every sample by voice/blep.rs, its detune in cents and its level.
pub struct DetunedWave {
    waveform: Waveform,
    cents: f64,
    level: f64,
}

/// An oscillator type as its entry builds it.
pub enum CompiledOscillators {
    /// What a type no registry holds plays: nothing.
    Silent,
    Basic {
        partials: Vec<DetunedWave>,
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
    GlitchDrum(Box<glitch_drum::GlitchDrum>),
    Ultrasawrus(Box<ultrasawrus::Ultrasawrus>),
    PowerCart(Box<power_cart::PowerCart>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidWave {
    Triangle,
    Saw,
    Pulse,
    Noise,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChipChannel {
    Pulse,
    Wave,
    Noise,
}

/// The oscillators a spec describes, built by their registry's entry; a type no entry holds sounds nothing.
pub fn compiled(spec: &Data, rate: f64) -> CompiledOscillators {
    let named = word(spec, spec::TYPE, spec::BASIC);
    match registry::entry(REGISTRY, named) {
        Some(entry) => (entry.build)(spec, rate),
        None => CompiledOscillators::Silent,
    }
}

/// How far the oscillators a spec describes move the voice's notes, in cents: an engine of one oscillator, such as the
/// SID's, is tuned by its Detune and Fine; the engines of several tune each oscillator their own way and have neither.
pub fn tuning_cents(spec: &Data) -> f64 {
    let named = word(spec, spec::TYPE, spec::BASIC);
    registry::entry(REGISTRY, named).map_or(0.0, |entry| (entry.tuning)(spec))
}

/// How the page edits the oscillators of a type, by the type's name; None for a kit's, whose voices its Kit tab edits.
pub fn editor(name: &str) -> Option<SavedObjectAccess> {
    registry::entry(REGISTRY, name).and_then(|entry| entry.editor)
}

/// The words of the settings the oscillator type of a name holds, in its file's order; None for a name no registry
/// holds.
pub fn names(name: &str) -> Option<Vec<&'static str>> {
    registry::entry(REGISTRY, name).map(|entry| (entry.names)())
}

/// How an oscillator type is built: from its spec, at a sample rate.
pub(crate) type Build = fn(&Data, f64) -> CompiledOscillators;

/// An oscillator type's settings as an object: read from the part's data and written back, its rows on the page, and
/// what it compiles into, each setting in the units its file holds, converted here.
pub(crate) trait OscillatorSettings: SavedObject {
    fn compiled(&self, rate: f64) -> CompiledOscillators;

    /// How far the type moves the voice's notes, in cents; none for a type that tunes each oscillator its own way.
    fn tuning_cents(&self) -> f64 {
        0.0
    }
}

/// The oscillators of a type built from a spec, read as the type's object.
fn built<O: OscillatorSettings>(spec: &Data, rate: f64) -> CompiledOscillators {
    O::from_data(spec).compiled(rate)
}

/// How far the oscillators of a type that a spec holds move the voice's notes, in cents.
fn tuned<O: OscillatorSettings>(spec: &Data) -> f64 {
    O::from_data(spec).tuning_cents()
}

/// The tuning of a type that moves no note, such as a drum's.
fn untuned(_spec: &Data) -> f64 {
    0.0
}

/// The Oscillators tab of a type's page whose settings stand in one column, headed as the part.
fn oscillators_layout<O: HasLayout>(entries: Vec<ObjectSetting<O>>) -> ObjectLayout<O> {
    ObjectLayout::columns(synths::MSG_OSCILLATORS_TAB, vec![(part_column_heading(), entries)])
}

/// The heading of a column of a type's page that has none of its own: the part's.
fn part_column_heading() -> Option<&'static str> {
    lookup(MSG_PART_HEADINGS, &spec::OSCILLATORS).copied()
}

/// What a type of one oscillator gives the Mod Matrix: its oscillator, Osc 1, to read, and its pitch, pulse width,
/// detune and fine to move.
pub(crate) static ONE_OSCILLATOR: MatrixOffers = MatrixOffers {
    sources: &[spec::OSC],
    destinations: &[spec::PITCH, spec::PULSE_WIDTH, spec::DETUNE, spec::FINE],
};

/// What a type of oscillators plays: voices of its oscillators, as many as its Voices setting says or only ever one, as a
/// monosynth with no Voices setting does, or in their place one drum's hits or a kit's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Polyphony {
    Voices,
    OneVoice,
    Hits,
    Kit,
}

impl Polyphony {
    /// Whether it plays voices of its oscillators, however many.
    pub fn has_voices(self) -> bool {
        matches!(self, Polyphony::Voices | Polyphony::OneVoice)
    }
}

/// Where a type sounds best. Only an instrument of one drum offers those for drums, only a kit offers kits, and neither
/// offers any other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Suitability {
    Any,
    Bass,
    Chords,
    Drum,
    Kit,
}

impl Suitability {
    /// Whether it is a drum's: one drum's or a kit's.
    pub fn is_drum(self) -> bool {
        matches!(self, Suitability::Drum | Suitability::Kit)
    }
}

/// One oscillator type: its name, its description, how it is built and tuned, how its page edits it, what it plays,
/// where it sounds best, whether it offers Glide, the whole sound an instrument starts with when it plays the type,
/// where it has one, and the Voices it starts on, where that is its own and not its part config's.
pub struct OscillatorEntry {
    pub name: &'static str,
    pub part: &'static Part,
    pub(crate) build: Build,
    pub(crate) tuning: fn(&Data) -> f64,
    /// None for a kit, whose voices its Kit tab edits.
    pub(crate) editor: Option<SavedObjectAccess>,
    /// The words of its object's settings in its file's order.
    pub(crate) names: fn() -> Vec<&'static str>,
    pub plays: Polyphony,
    pub range: Suitability,
    pub(crate) glide: GlideSupport,
    pub(crate) part_config: Option<&'static PartConfig>,
    pub(crate) voices: Option<i64>,
}

/// Whether a type offers Glide, sliding from one note into the next when it plays one note at a time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum GlideSupport {
    Offered,
    Never,
}

/// Whether the oscillator type of a name offers Glide; a name no registry holds offers none.
pub fn offers_glide(name: &str) -> bool {
    registry::entry(REGISTRY, name).is_some_and(|entry| entry.glide == GlideSupport::Offered)
}

impl Registered for OscillatorEntry {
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
pub fn plays(name: &str) -> Polyphony {
    registry::entry(REGISTRY, name).map_or(Polyphony::Voices, |entry| entry.plays)
}

/// Where a type sounds best, by its name.
pub fn range(name: &str) -> Suitability {
    registry::entry(REGISTRY, name).map_or(Suitability::Any, |entry| entry.range)
}

/// Whether a track that takes the types of a range takes the type of a name: a kit's on a kit's track, a drum's on one
/// drum's, any other on neither's.
pub fn is_taken(name: &str, takes: Suitability) -> bool {
    let family = |range: Suitability| match range {
        Suitability::Bass | Suitability::Chords => Suitability::Any,
        other => other,
    };
    family(range(name)) == family(takes)
}

/// The first type, in the order its picker offers them, that a track taking the types of a range takes.
pub fn first_taken(takes: Suitability) -> &'static str {
    let first = REGISTRY.iter().find(|entry| is_taken(entry.name, takes));
    first.map_or(basic::BASIC.name, |entry| entry.name)
}

/// The whole sound an instrument starts with when its oscillators are of the family of the type of a name, where the
/// type is the first of its family and so has one.
pub(crate) fn part_config(name: &str) -> Option<&'static PartConfig> {
    registry::entry(REGISTRY, name).and_then(|entry| entry.part_config)
}

/// The Voices the type of a name starts on, where that is its own and not its part config's.
pub(crate) fn voices(name: &str) -> Option<i64> {
    registry::entry(REGISTRY, name).and_then(|entry| entry.voices)
}

/// Whether the oscillators a spec describes offer Glide, their type the one a spec that names none plays.
pub fn offers_glide_of(spec: &Data) -> bool {
    offers_glide(word(spec, spec::TYPE, spec::BASIC))
}

/// What the oscillators a spec describes play, their type the one a spec that names none plays unless given.
pub fn plays_of(spec: &Data) -> Polyphony {
    plays(word(spec, spec::TYPE, spec::BASIC))
}

/// Every oscillator type, the one list of them, in the order its picker offers them.
pub static REGISTRY: &[OscillatorEntry] = &[
    OscillatorEntry {
        name: basic::BASIC.name,
        part: &basic::BASIC,
        build: |spec, _rate| basic::compiled(&basic::settings::BasicOscillators::from_data(spec)),
        tuning: untuned,
        editor: Some(basic::settings::EDITOR),
        names: basic::settings::BasicOscillators::names,
        plays: Polyphony::Voices,
        range: Suitability::Any,
        glide: GlideSupport::Offered,
        part_config: Some(&basic::part_config::PART_CONFIG),
        voices: None,
    },
    OscillatorEntry {
        name: asheville::ASHEVILLE.name,
        part: &asheville::ASHEVILLE,
        build: built::<asheville::settings::AshevilleOscillators>,
        tuning: tuned::<asheville::settings::AshevilleOscillators>,
        editor: Some(SavedObjectAccess::of::<asheville::settings::AshevilleOscillators>()),
        names: asheville::settings::AshevilleOscillators::names,
        plays: Polyphony::OneVoice,
        range: Suitability::Any,
        glide: GlideSupport::Offered,
        part_config: None,
        voices: Some(1),
    },
    OscillatorEntry {
        name: sid::SID.name,
        part: &sid::SID,
        build: built::<sid::settings::SidOscillators>,
        tuning: tuned::<sid::settings::SidOscillators>,
        editor: Some(SavedObjectAccess::of::<sid::settings::SidOscillators>()),
        names: sid::settings::SidOscillators::names,
        plays: Polyphony::Voices,
        range: Suitability::Any,
        glide: GlideSupport::Never,
        part_config: None,
        voices: Some(1),
    },
    OscillatorEntry {
        name: pocket::POCKET.name,
        part: &pocket::POCKET,
        build: built::<pocket::settings::PocketOscillators>,
        tuning: tuned::<pocket::settings::PocketOscillators>,
        editor: Some(SavedObjectAccess::of::<pocket::settings::PocketOscillators>()),
        names: pocket::settings::PocketOscillators::names,
        plays: Polyphony::Voices,
        range: Suitability::Any,
        glide: GlideSupport::Never,
        part_config: None,
        voices: Some(1),
    },
    OscillatorEntry {
        name: oh3::ACID.name,
        part: &oh3::ACID,
        build: built::<oh3::settings::Oh3Oscillators>,
        tuning: tuned::<oh3::settings::Oh3Oscillators>,
        editor: Some(SavedObjectAccess::of::<oh3::settings::Oh3Oscillators>()),
        names: oh3::settings::Oh3Oscillators::names,
        plays: Polyphony::OneVoice,
        range: Suitability::Bass,
        glide: GlideSupport::Offered,
        part_config: None,
        voices: Some(1),
    },
    OscillatorEntry {
        name: drum::DRUM.name,
        part: &drum::DRUM,
        build: |_spec, _rate| CompiledOscillators::Silent,
        tuning: untuned,
        editor: Some(SavedObjectAccess::of::<drum::DrumOscillators>()),
        names: drum::DrumOscillators::names,
        plays: Polyphony::Hits,
        range: Suitability::Drum,
        glide: GlideSupport::Never,
        part_config: Some(&drum::part_config::PART_CONFIG),
        voices: None,
    },
    OscillatorEntry {
        name: kit::KIT.name,
        part: &kit::KIT,
        build: |_spec, _rate| CompiledOscillators::Silent,
        tuning: untuned,
        editor: None,
        names: kit::Kit::names,
        plays: Polyphony::Kit,
        range: Suitability::Kit,
        glide: GlideSupport::Never,
        part_config: Some(&kit::part_config::PART_CONFIG),
        voices: None,
    },
    OscillatorEntry {
        name: glitch_computer::GLITCH_COMPUTER.name,
        part: &glitch_computer::GLITCH_COMPUTER,
        build: built::<glitch_computer::settings::GlitchComputerOscillators>,
        tuning: tuned::<glitch_computer::settings::GlitchComputerOscillators>,
        editor: Some(
            SavedObjectAccess::of::<glitch_computer::settings::GlitchComputerOscillators>(),
        ),
        names: glitch_computer::settings::GlitchComputerOscillators::names,
        plays: Polyphony::Voices,
        range: Suitability::Any,
        glide: GlideSupport::Never,
        part_config: None,
        voices: Some(1),
    },
    OscillatorEntry {
        name: glitch_drum::GLITCH_DRUM.name,
        part: &glitch_drum::GLITCH_DRUM,
        build: built::<glitch_drum::settings::GlitchDrumOscillators>,
        tuning: tuned::<glitch_drum::settings::GlitchDrumOscillators>,
        editor: Some(SavedObjectAccess::of::<glitch_drum::settings::GlitchDrumOscillators>()),
        names: glitch_drum::settings::GlitchDrumOscillators::names,
        plays: Polyphony::Voices,
        range: Suitability::Drum,
        glide: GlideSupport::Never,
        part_config: None,
        voices: Some(1),
    },
    OscillatorEntry {
        name: ultrasawrus::ULTRASAWRUS.name,
        part: &ultrasawrus::ULTRASAWRUS,
        build: built::<ultrasawrus::settings::UltrasawrusOscillators>,
        tuning: tuned::<ultrasawrus::settings::UltrasawrusOscillators>,
        editor: Some(SavedObjectAccess::of::<ultrasawrus::settings::UltrasawrusOscillators>()),
        names: ultrasawrus::settings::UltrasawrusOscillators::names,
        plays: Polyphony::Voices,
        range: Suitability::Chords,
        glide: GlideSupport::Offered,
        part_config: None,
        voices: Some(8),
    },
    OscillatorEntry {
        name: power_cart::POWER_CART.name,
        part: &power_cart::POWER_CART,
        build: built::<power_cart::settings::PowerCartOscillators>,
        tuning: tuned::<power_cart::settings::PowerCartOscillators>,
        editor: Some(SavedObjectAccess::of::<power_cart::settings::PowerCartOscillators>()),
        names: power_cart::settings::PowerCartOscillators::names,
        plays: Polyphony::Voices,
        range: Suitability::Any,
        glide: GlideSupport::Never,
        part_config: None,
        voices: Some(1),
    },
];

/// Every oscillator type, each its name and its name on the picker.
pub fn offered() -> Vec<(&'static str, &'static str)> {
    registry::offered(REGISTRY)
}

/// What mixes a note's random number and an oscillator's place into a seed of their own: the golden ratio as a
/// 64-bit number, the usual odd constant of such hashes.
const PHASE_MIX: u64 = crate::dsp::GOLDEN_GAMMA;

/// Where a free-running oscillator is in its cycle as a note starts, from the note's random number, from -1 to 1, and the
/// oscillator's place: each oscillator its own draw, unrelated to the others', so that no two start near together more
/// often than chance would have them.
pub(crate) fn free_phase(random: f64, place: usize) -> f64 {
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
pub struct OscillatorModulation {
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

/// The index in `OscillatorModulation::of_type` of each setting that the Mod Matrix moves. Only one type sounds in a voice, so the
/// types share the indexes.
pub(crate) mod type_move {
    pub(crate) const GRAIN: usize = 0;
    pub(crate) const TONE: usize = 1;
    pub(crate) const DRIVEN_BY: usize = 2;
    pub(crate) const FOLD_OVER: usize = 1;
    pub(crate) const BLUR: usize = 2;
    pub(crate) const SHRED: usize = 3;
    pub(crate) const LOW_PASS: usize = 4;
    pub(crate) const ENVELOPE: usize = 5;
    pub(crate) const ENV_MOD: usize = 6;
    pub(crate) const HARMONICS: usize = 1;
    pub(crate) const SPREAD: usize = 2;
    pub(crate) const MORPH: usize = 3;
    pub(crate) const FOLD: usize = 4;
    pub(crate) const ATTACK: usize = 5;
    pub(crate) const HOLD: usize = 6;
    pub(crate) const DECAY: usize = 7;
    pub(crate) const CURVE: usize = 8;
    pub(crate) const BEND: usize = 9;
    pub(crate) const BEND_TIME: usize = 10;
    pub(crate) const OCTAVE_UP: usize = 3;
    pub(crate) const OCTAVE_DOWN: usize = 4;
    pub(crate) const SUB: usize = 5;
    pub(crate) const DRIVE: usize = 6;
    pub(crate) const COUNT: usize = 11;
}

/// How many oscillators of Asheville's the Mod Matrix moves one by one.
pub const OWN_OSCILLATORS: usize = asheville::OSCILLATOR_COUNT;
/// The most oscillators an engine has, each a phase and a speed of a voice's own.
pub(crate) const MOST_OSCILLATORS: usize = asheville::OSCILLATOR_COUNT;

/// Whether a pitch sweep starts again as a note's pitch changes: on a note struck, not through a slide.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Sweep {
    Restarts,
    GoesOn,
}

impl CompiledOscillators {
    /// Seed what makes the instrument's oscillators a unit of their own by a number, such as the instrument's; only an
    /// oscillator whose parts drift takes one.
    pub fn seed_unit(&mut self, seed: u64) {
        match self {
            CompiledOscillators::Asheville(asheville) => asheville.seed(seed),
            CompiledOscillators::GlitchComputer(computer) => computer.seed(seed),
            _ => {}
        }
    }

    /// Ready a voice's state as its note begins.
    pub fn begin(&self, state: &mut OscillatorState, pitch: f64) {
        *state = OscillatorState::default();
        if let CompiledOscillators::GlitchComputer(computer) = self {
            computer.begin(state, pitch);
        }
        if let CompiledOscillators::Acid { rate, .. } = self {
            state.coupling = Some(OnePoleHighpass::new(oh3::COUPLING_HIGHPASS_HZ, *rate));
        }
        self.retune(state, pitch, Sweep::Restarts);
    }

    /// Tune what a type holds of the note's pitch to a note it now plays, as a restrike or a slide makes it play: the
    /// handheld chip's period register, set from the pitch, its sweep starting again from there where a new note is
    /// struck, as one written to the chip does, and going on through a slide. A type that reads the pitch as it plays
    /// holds nothing of it.
    pub fn retune(&self, state: &mut OscillatorState, pitch: f64, sweep: Sweep) {
        if let CompiledOscillators::Pocket { .. } = self {
            state.period = ((PERIODS - CHIP_CLOCK / frequency_of(pitch)).round() as i64)
                .clamp(0, LONGEST_PERIOD);
            if sweep == Sweep::Restarts {
                state.ticks = 0;
            }
        }
        if let CompiledOscillators::PowerCart(cart) = self {
            cart.retune(state, pitch, sweep);
        }
        if sweep == Sweep::Restarts {
            self.strike(state);
        }
    }

    /// Fires a type's own envelope.
    fn strike(&self, state: &mut OscillatorState) {
        if let CompiledOscillators::GlitchDrum(drum) = self {
            drum.strike(state);
        }
    }

    /// Whether a note rings past its end, by an envelope of the oscillator's own.
    pub fn rings_out(&self) -> bool {
        matches!(self, CompiledOscillators::GlitchDrum(_))
    }

    /// The pitch that a percussion instrument's middle note plays, if it is not its own.
    pub fn percussion_pitch(&self) -> Option<f64> {
        match self {
            CompiledOscillators::GlitchDrum(_) => Some(glitch_drum::PERCUSSION_PITCH),
            _ => None,
        }
    }

    /// Set a voice's free-running oscillators going as its note begins, at phases of the voice's own, and say when the note
    /// began after the instrument started, for the oscillators that drift by it.
    pub fn free_run(&self, state: &mut OscillatorState, random: f64, began: f64) {
        state.random = random;
        state.began = began;
        match self {
            CompiledOscillators::Asheville(asheville) => asheville.begin(state, random),
            // Each of Basic's oscillators runs free, starting the note at a phase of its own: oscillators that all
            // started together would lock, so that a saw and a square in tune add up to one fixed wave, a saw an octave
            // up, rather than mixing.
            CompiledOscillators::Basic { .. } => {
                for (place, phase) in state.phases.iter_mut().enumerate() {
                    *phase = free_phase(random, place);
                }
            }
            CompiledOscillators::GlitchComputer(computer) => {
                computer.free_run(state, free_phase(random, 0));
            }
            CompiledOscillators::Ultrasawrus(stack) => stack.free_run(state, random),
            CompiledOscillators::PowerCart(cart) => cart.free_run(state, random),
            _ => {}
        }
    }

    /// Choose the table band for the chunk ahead, once a chunk, from the highest pitch the note will sound: its pitch, the
    /// most the modulation bent it up over the last chunk, and an arpeggio's highest step, so that a pitch modulated up
    /// fast, as analog-style FM does, reads a table cut low enough not to fold its harmonics back down.
    pub fn choose_band(&self, state: &mut OscillatorState, pitch: f64, reach: f64) {
        let highest_step = match self {
            CompiledOscillators::Sid { arpeggio, .. } => {
                arpeggio.iter().copied().fold(0.0, f64::max)
            }
            _ => 0.0,
        };
        let frequency = match self {
            CompiledOscillators::Pocket { .. } => {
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
            CompiledOscillators::Ultrasawrus(stack) => stack.is_stereo(),
            _ => false,
        }
    }

    /// How deep a chorus its instrument's notes go through together.
    pub fn chorus(&self) -> Option<ChorusDepth> {
        match self {
            CompiledOscillators::Ultrasawrus(stack) => stack.chorus(),
            _ => None,
        }
    }

    #[inline]
    pub fn sample(&self, state: &mut OscillatorState, note: SampledNote) -> OscillatorSample {
        let SampledNote { pitch, moves, rate, .. } = note;
        match self {
            CompiledOscillators::Basic { partials } => {
                OscillatorSample::mono(basic::basic_sample(partials, state, note))
            }
            CompiledOscillators::Sid { .. } => OscillatorSample::mono(self.sid_sample(state, note)),
            CompiledOscillators::Pocket { .. } => {
                OscillatorSample::ending(self.pocket_sample(state, note))
            }
            CompiledOscillators::Acid { tables, tuning, .. } => {
                let sounded = pitch + tuning + moves.pitch;
                OscillatorSample::mono(oh3::acid_sample(tables, state, sounded, rate))
            }
            CompiledOscillators::Asheville(asheville) => {
                OscillatorSample::mono(asheville.sample(state, note))
            }
            CompiledOscillators::GlitchComputer(computer) => {
                OscillatorSample::mono(computer.sample(state, pitch, moves))
            }
            CompiledOscillators::GlitchDrum(drum) => {
                OscillatorSample::ending(drum.sample(state, pitch, moves))
            }
            CompiledOscillators::Ultrasawrus(stack) => stack.sample(state, pitch, moves),
            CompiledOscillators::PowerCart(cart) => {
                OscillatorSample::ending(cart.sample(state, note))
            }
            CompiledOscillators::Silent => OscillatorSample::mono(0.0),
        }
    }
}

/// What a sample of an oscillator is worked out from: the note's pitch, how far into it, and what moves it.
#[derive(Clone, Copy)]
pub struct SampledNote {
    pub pitch: f64,
    pub seconds: f64,
    pub moves: OscillatorModulation,
    pub rate: f64,
}

impl SampledNote {
    /// A note at the tests' rate that nothing moves.
    #[cfg(test)]
    pub(crate) fn unmoved(pitch: f64) -> SampledNote {
        SampledNote {
            pitch,
            seconds: 0.0,
            moves: OscillatorModulation::default(),
            rate: crate::dsp::testing::RATE,
        }
    }
    /// The same note, seconds into it.
    #[cfg(test)]
    pub(crate) fn at(self, seconds: f64) -> SampledNote {
        SampledNote { seconds, ..self }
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
    pub(crate) fn mono(value: f64) -> OscillatorSample {
        OscillatorSample::stereo(value, value)
    }

    #[inline]
    pub(crate) fn stereo(left: f64, right: f64) -> OscillatorSample {
        OscillatorSample { left, right, is_over: false }
    }

    #[inline]
    fn ending(sampled: (f64, bool)) -> OscillatorSample {
        let (value, is_over) = sampled;
        OscillatorSample { left: value, right: value, is_over }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::{RATE, TENTH_SECOND};
    use crate::synth::oscillators::testing::{crossings, played};
    use crate::synth::testing::settings_keep_what_is_set_leave_their_start_out_and_refuse_past_their_limits;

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
        let spec = Data::Map(vec![(spec::TYPE.into(), spec::OH3.into())]);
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
        let (frequency, master, width) = (3_100.0, 440.0, 0.5);
        let synced = sid::SyncedWave { wave: SidWave::Saw, width, frequency, master };
        let values: Vec<f64> =
            (0..TENTH_SECOND).map(|_| sid::sid_synced(&mut state, synced, RATE)).collect();
        let pair = 2;
        let most_leap =
            values.windows(pair).map(|pair| (pair[1] - pair[0]).abs()).fold(0.0, f64::max);
        let (naive_leap, smoothed, bound) = (2.0, 0.95, 1.5);
        assert!(most_leap < naive_leap * smoothed, "{most_leap}");
        assert!(values.iter().all(|value| value.abs() < bound));
    }

    /// A plain wave of a type, as a spec of its settings, the pitch it is played at, the frequency it plays, how far
    /// above full scale it may peak, and how far its crossings may stray from that frequency.
    struct PlainWave {
        spec: Vec<(&'static str, Data)>,
        pitch: f64,
        hertz: f64,
        bound: f64,
        stray: f64,
    }

    /// Every type's plain waves: Basic's five waveforms; the Pocket's pulse and wave channels, whose chip period rounds
    /// a note to a hair; and Oh3's saw and square, the saw through its coupling high-pass.
    fn plain_waves() -> Vec<PlainWave> {
        let (a3, a3_hertz, a2, a2_hertz) = (57.0, 220.0, 45.0, 110.0);
        let (full, oh3_bound, rounded_stray) = (1.1, 1.5, 3.0);
        let basic =
            [spec::SINE, spec::SAW, spec::SQUARE, spec::TRIANGLE, spec::PULSE].map(|wave| {
                let oscillator = Data::Map(vec![(spec::WAVEFORM.into(), wave.into())]);
                let spec = vec![
                    (spec::TYPE, spec::BASIC.into()),
                    (spec::OSCILLATORS, Data::List(vec![oscillator])),
                ];
                PlainWave { spec, pitch: a3, hertz: a3_hertz, bound: full, stray: CROSSINGS_STRAY }
            });
        let pocket = [spec::PULSE, spec::WAVE].map(|voice| PlainWave {
            spec: vec![(spec::TYPE, spec::POCKET.into()), (spec::CHIP_VOICE, voice.into())],
            pitch: a3,
            hertz: a3_hertz,
            bound: full,
            stray: rounded_stray,
        });
        let oh3 = [spec::SAW, spec::SQUARE].map(|wave| PlainWave {
            spec: vec![(spec::TYPE, spec::OH3.into()), (spec::ACID_WAVE, wave.into())],
            pitch: a2,
            hertz: a2_hertz,
            bound: oh3_bound,
            stray: CROSSINGS_STRAY,
        });
        basic.into_iter().chain(pocket).chain(oh3).collect()
    }

    #[test]
    fn every_oscillator_setting_keeps_what_is_set_leaves_its_start_out_and_refuses_past_its_limits()
    {
        for entry in REGISTRY {
            let Some(editor) = entry.editor else { continue };
            settings_keep_what_is_set_leave_their_start_out_and_refuse_past_their_limits(
                entry.name, &editor,
            );
        }
    }

    /// Every type's plain waves play at their note's frequency and within their bounds.
    #[test]
    fn every_plain_wave_plays_at_its_pitch() {
        for wave in plain_waves() {
            let named = format!("{:?}", wave.spec);
            let samples = played(wave.spec, wave.pitch);
            assert!(samples.iter().all(|sample| sample.abs() <= wave.bound), "{named}");
            let heard = crossings(&samples);
            assert!((heard as f64 - wave.hertz).abs() <= wave.stray, "{named}: {heard}");
        }
    }
}
