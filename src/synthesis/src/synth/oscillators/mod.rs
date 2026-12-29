// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The oscillator parts a voice's Oscillators slot holds, each making the raw sound before the filter and the amp:
//!
//! - Basic: up to three band-limited table oscillators, each a waveform, a detune in cents and a level.
//! - SID: one voice of the 1982 home computer's chip: a triangle, saw, pulse whose width can sweep, or noise clocked by
//!   the pitch, ring modulated or synced by a second oscillator an interval away, an arpeggio stepped by its frames.
//! - Pocket: one voice of the handheld's chip: a pulse of one of four duties, a drawn wave of 32 steps, or a shift
//!   register's noise, and its pitch sweep moving the chip's period register 128 times a second.
//! - Acid: the acid bass's band-limited saw, or the square a transistor shapes from it.
//!
//! Tables are read between their samples, so that a slow note is smooth. Everything a part needs is
//! made when it is compiled; a sample is plain arithmetic.

pub mod asheville;
pub mod basic;
pub(crate) mod chip;
pub(crate) mod detuning;
pub mod drone;
pub mod drum;
pub mod drum_voice;
pub(crate) mod glitch_computer;
pub(crate) mod glitch_drum;
pub mod grain;
pub mod growl;
pub mod guitar;
pub(crate) mod key_run;
pub mod kit;
pub(crate) mod offers;
pub(crate) mod oh3;
pub mod organ;
pub(crate) mod phases;
pub(crate) mod pictures;
pub(crate) mod pocket;
pub(crate) mod power_cart;
pub mod sid;
pub mod source;
pub mod speech;
pub mod stringy;
pub(crate) mod tables;
#[cfg(test)]
pub(crate) mod testing;
pub mod text;
pub mod ultrasawrus;
pub(crate) mod wave_tables;

use std::ops::RangeInclusive;
use std::sync::Arc;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, ObjectLayout, ObjectSetting};
use llamatron_core::editing::edited::{SavedObject, SavedObjectAccess};
use llamatron_core::editing::kinds::choice::{ChoiceKind, NamedWords};
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_math::Rational;

use self::tables::{Waveform, TABLE_MASK, TABLE_SIZE};
use self::wave_tables::WaveTables;
use crate::constants::{spec, tabs};
use crate::dsp::one_pole::OnePoleHighpass;
use crate::dsp::smoother::GlidingValue;
use crate::dsp::steps::{StepKernel, SteppedLevel};
use crate::dsp::stereo_chorus::ChorusDepth;
use crate::dsp::{
    blep, FIRST_TEMPO, OCTAVE, SEMITONES_AN_OCTAVE, SHARE_BITS, SHARE_SHIFT, SPLITMIX_LAST,
    SPLITMIX_MULTIPLIERS, SPLITMIX_SHIFTS,
};
use crate::pictures::PicturePlan;
use crate::registry::{self, Registered};
use crate::synth::note_details::{
    LanePlace, NoteMarks, NoteStyle, NoteToPlace, PickStroke, StrumPlace, Techniques,
};
use crate::synth::oscillators::guitar::fingering::{FrettingHand, OpenTuning};
use crate::synth::oscillators::guitar::strokes::JoiningKey;
use crate::synth::presets::SoundPreset;
use crate::synth::sound::settings::MAX_VOICES;
use crate::synth::sound::PartType;
use crate::{MatrixOffers, Part, PartConfig};

/// Concert A, the pitch every tuning is equal tempered from, as a MIDI number and in hertz.
pub(crate) const MIDDLE_A: f64 = 69.0;
pub(crate) const A_FREQUENCY: f64 = 440.0;
const NARROWEST: f64 = 0.1;
/// A pulse's width where nothing moves it: a square.
const PULSE_MIDDLE: f64 = 0.5;
const WIDEST: f64 = 0.9;
/// The most of a cycle a band-limited wave moves a sample: just under half, the highest a sample rate holds.
const MOST_STEP: f64 = 0.45;
/// How many of the song's samples a table's band is chosen for, counted from the song's start, so that the band falls
/// the same however the song is cut into chunks: 1.3 ms at 48 kHz.
pub const BAND_SPAN: i64 = 64;
const NOISE_STEPS_PER_CYCLE: f64 = 16.0;
const SWEEP_TICKS: f64 = 128.0;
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
    /// The handheld chip's sweep clock, counted from the note's first sample; None before it.
    pub(crate) ticks: Option<i64>,
    pub(crate) band: usize,
    /// The pitch the read speeds were last worked out for, and those speeds, so that a note whose pitch nothing
    /// moves works out its powers of two once, not every sample.
    pub(crate) speeds_for: f64,
    pub(crate) speeds: [f64; MOST_OSCILLATORS],
    /// Oh3's coupling into its filter, a one-pole high-pass, made as its note begins, or the first time the voice plays
    /// Oh3, where a note began on another oscillator type and its sound changed to Oh3 while it sounded.
    pub(crate) coupling: Option<OnePoleHighpass>,
    /// Each oscillator's last value, which the Mod Matrix's Osc 1 to Osc 3 sources read, where the type plays its
    /// oscillators one by one. Asheville: its noise's state; the mixer's last output, which Feedback loops back; and when the note began after the instrument started, with
    /// the voice's own random number, from which each oscillator's drift is its own.
    pub sides: [f64; OWN_OSCILLATORS],
    pub(crate) noise_state: u64,
    pub(crate) last_out: f64,
    /// Asheville: each oscillator's sub-oscillator's phase.
    pub(crate) sub_phases: [f64; OWN_OSCILLATORS],
    /// The SID's synced wave's next sample as far as it is known.
    pub(crate) sync_next: f64,
    /// The chips' noise: the SID's register and the handheld's, and the level they jump between.
    pub(crate) noise_register: sid::noise::NoiseRegister,
    pub(crate) chip_register: pocket::noise::ChipRegister,
    pub(crate) stepped: SteppedLevel,
    pub(crate) began: f64,
    pub(crate) random: f64,
    /// Asheville: each oscillator's fast jitter, in cents before Drift scales it, and the seeded noise it is drawn from.
    pub(crate) jitter: [f64; OWN_OSCILLATORS],
    pub(crate) jitter_noise: u64,
    pub(crate) glitch_computer: glitch_computer::GlitchComputerState,
    pub(crate) glitch_drum: glitch_drum::GlitchDrumState,
    pub(crate) ultrasawrus: ultrasawrus::UltrasawrusState,
    pub(crate) power_cart: power_cart::PowerCartState,
    pub(crate) stringy: stringy::StringyState,
    pub(crate) organ: organ::OrganState,
    pub(crate) drone: drone::DroneState,
    pub(crate) growl: growl::GrowlOscillatorState,
    pub(crate) speech: speech::speaker::SpeakerState,
    /// The line of Words the voice says, which only Speech reads: the one its own pass started, never carried from a
    /// voice it takes over.
    pub words_line: Option<speech::SpokenLine>,
    /// Where and how the voice's note is played, which only a type that plays in lanes reads: its own note's, like its
    /// line.
    pub placed: Option<PlacedNote>,
    pub(crate) guitar: guitar::GuitarVoice,
}

/// A note as a type that plays in lanes plays it: at its place, with its techniques, its velocity from 0 to 1, its
/// pitch, whether it is reached by sliding from the note before in its lane, whether an upstroke plays it, its place in
/// the strum of the notes that start with it, the song's tempo as it starts, in quarter notes a minute, its random
/// number, from -1 to 1, whether it moves here from another lane, where it began, and how long ago it was plucked there,
/// in seconds, none where it is still to be.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlacedNote {
    pub place: LanePlace,
    pub techniques: Techniques,
    pub velocity: f64,
    pub pitch: f64,
    pub slid: bool,
    pub is_up: bool,
    pub strum: StrumPlace,
    pub tempo: f64,
    pub random: f64,
    pub moved: bool,
    pub plucked_before: Option<f64>,
}

impl PlacedNote {
    /// The note played at the song's tempo, in quarter notes a minute, with a random number of its own.
    pub fn struck_at(self, tempo: f64, random: f64) -> PlacedNote {
        PlacedNote { tempo, random, ..self }
    }
}

/// A note still to come, as the hand that lands before it plays it: its style, its velocity from 0 to 1, and a random
/// number of its landing, from -1 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ComingNote {
    pub style: NoteStyle,
    pub velocity: f64,
    pub random: f64,
}

/// One of Basic's oscillators: its waveform, made every sample by voice/blep.rs, its detune in cents and its level.
pub struct DetunedWave {
    waveform: Waveform,
    cents: f64,
    /// Its Level, gliding where an edit moves it.
    level: GlidingValue,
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
        chip_saw: Arc<WaveTables>,
        triangle: Arc<WaveTables>,
        /// The chip's noise's levels, by the word its register shows, and the steps they are drawn with.
        noise_levels: Box<[f64]>,
        steps: &'static StepKernel,
        pulse_width: f64,
        /// The chip's Ring and Sync switches, each on or off, both on together as the chip allows.
        ring: bool,
        sync: bool,
        interval: f64,
        arpeggio: sid::Arpeggio,
    },
    Pocket {
        voice: pocket::PocketVoice,
        /// How often its cycle repeats at the chip's shortest period, in hertz.
        clock: f64,
        sweep: pocket::PocketSweep,
    },
    /// Asheville: three free-running oscillators into an overloading mixer (asheville.rs).
    Asheville(Box<asheville::Asheville>),
    /// Oh3: Open303's saw or its shaped square, each its own band-limited tables (acid.rs).
    Acid {
        tables: Arc<WaveTables>,
        tuning: f64,
        rate: f64,
    },
    GlitchComputer(Box<glitch_computer::GlitchComputer>),
    GlitchDrum(Box<glitch_drum::GlitchDrum>),
    Ultrasawrus(Box<ultrasawrus::Ultrasawrus>),
    PowerCart(Box<power_cart::PowerCart>),
    Stringy(Box<stringy::Stringy>),
    Guitar(Box<guitar::GuitarSound>),
    Organ(Box<organ::Organ>),
    Drone(Box<drone::Drone>),
    Growl(Box<growl::Growl>),
    /// Speech: the renderer its Mode chose, saying each line its sound says (speech/speaker.rs).
    Speech(Box<speech::speaker::Speaker>),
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

/// The oscillators' type, Basic where their data names none.
pub(crate) static OSCILLATORS_TYPE: PartType = PartType::playing(spec::BASIC);

/// The oscillators a spec describes, built by their registry's entry; a type no entry holds sounds nothing.
pub fn compiled(spec: &Data, rate: f64) -> CompiledOscillators {
    match registry::entry(REGISTRY, &OSCILLATORS_TYPE.value_in(spec)) {
        Some(entry) => (entry.build)(spec, rate),
        None => CompiledOscillators::Silent,
    }
}

/// How far the oscillators a spec describes move the voice's notes, in cents: an engine of one oscillator, such as the
/// SID's, is tuned by its Detune and Fine; the engines of several tune each oscillator their own way and have neither.
pub fn tuning_cents(spec: &Data) -> f64 {
    registry::entry(REGISTRY, &OSCILLATORS_TYPE.value_in(spec))
        .map_or(0.0, |entry| (entry.tuning)(spec))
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

/// The Oscillators tab of a type's page whose settings are in one column, under the part's heading.
fn oscillators_layout<O: HasLayout>(entries: Vec<ObjectSetting<O>>) -> ObjectLayout<O> {
    ObjectLayout::column(tabs::OSCILLATORS, entries)
}

/// What a type of oscillators plays: voices of its oscillators, as many as its Voices setting says up to the most the
/// type plays, or only ever one, as a monosynth with no Voices setting does, a voice for every key held, as many as the
/// instrument has room for, each gated from one source the instrument shares, as a divide-down or tonewheel keyboard
/// plays with no Voices setting, a voice in each of its lanes, or in their place one drum's hits or a kit's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Polyphony {
    Voices(i64),
    OneVoice,
    Keys,
    Lanes(LaneLayout),
    Hits,
    Kit,
}

/// How a type that plays in lanes plays, as a guitar plays on its strings: a voice in each of so many lanes, each note
/// placed in one before it is played by the type's own placing, a note in a lane another voice sounds taking that voice
/// over; how long before each note the hand that plays it lands on its lane; when the hand reaches the lane of a key
/// that joins the chord of the keys pressed just before it; the hand that frets the lanes; and the setting that tunes
/// them.
#[derive(Clone, Copy, Debug)]
pub struct LaneLayout {
    pub count: i64,
    pub(crate) place: PlaceNotes,
    pub(crate) lands_before: LandsBefore,
    pub(crate) strum_key: StrumKey,
    pub(crate) hand: fn(&Data) -> FrettingHand,
    pub(crate) tuning: fn(&Data) -> &'static TuningSetting,
}

/// What ends the sound of a lane once the note it plays has ended: that end itself; the next note of the instrument that
/// stops it, by the type's own rule; or only the next note in the same lane, which takes it over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaneEnd {
    AtItsEnd,
    AtNextNote,
    WhenPlayedAgain,
}

/// How a type that plays in lanes places notes, by its spec: every note of a list that has no place yet, in time order.
pub(crate) type PlaceNotes = fn(&Data, &mut [NoteToPlace]);
/// How long before a note of a style a type's hand lands, in seconds, by its spec.
pub(crate) type LandsBefore = fn(&Data, &NoteStyle) -> f64;
/// When a type's hand reaches the lane of a key that joins a chord, by its spec.
pub(crate) type StrumKey = fn(&Data, JoiningKey) -> StrumPlace;
/// The setting that a type that plays in lanes is tuned by.
pub type TuningSetting = Setting<ChoiceKind<OpenTuning, NamedWords>>;

impl PartialEq for LaneLayout {
    fn eq(&self, other: &LaneLayout) -> bool {
        self.count == other.count
            && std::ptr::fn_addr_eq(self.place, other.place)
            && std::ptr::fn_addr_eq(self.lands_before, other.lands_before)
            && std::ptr::fn_addr_eq(self.strum_key, other.strum_key)
            && std::ptr::fn_addr_eq(self.hand, other.hand)
            && std::ptr::fn_addr_eq(self.tuning, other.tuning)
    }
}

impl Eq for LaneLayout {}

/// The oscillators of a type that plays in lanes, as a spec describes them, which place the notes they are to play, and
/// how far each lane is tuned from the instrument's own tuning, in half steps, none where every lane is in it.
#[derive(Clone, Debug, PartialEq)]
pub struct NotePlacer {
    spec: Data,
    lanes: LaneLayout,
    retuned: Vec<i64>,
}

impl NotePlacer {
    /// The placer of the oscillators a spec describes; none where their type plays in no lanes.
    pub fn from_spec(spec: &Data) -> Option<NotePlacer> {
        match plays_of(spec) {
            Polyphony::Lanes(lanes) => {
                Some(NotePlacer { spec: spec.clone(), lanes, retuned: Vec::new() })
            }
            _ => None,
        }
    }

    /// The same instrument with its lanes tuned to a tuning, every note it places marked with how far its lane is from
    /// the instrument's own; as it is where the instrument cannot be in that tuning.
    pub fn with_tuning(self, tuning: OpenTuning) -> NotePlacer {
        let own = self.hand().tuning;
        if tuning == own || !self.can_be_in(tuning) {
            return self;
        }
        let strings = tuning.open_strings().iter().zip(own.open_strings());
        let retuned = strings.map(|(open, own)| open - own).collect();
        let (key, word) = self.tuning_data(tuning);
        let mut spec = self.spec;
        spec.set(key, word);
        NotePlacer { spec, retuned, ..self }
    }

    /// The hand that frets the lanes.
    pub fn hand(&self) -> FrettingHand {
        (self.lanes.hand)(&self.spec)
    }

    /// The name of the instrument's type, as its picker shows it.
    pub fn shown_name(&self) -> &'static str {
        shown_name(&OSCILLATORS_TYPE.value_in(&self.spec))
    }

    /// Whether the instrument can be in a tuning: one that it offers, of as many strings as it has.
    pub fn can_be_in(&self, tuning: OpenTuning) -> bool {
        let setting = (self.lanes.tuning)(&self.spec);
        let has_as_many = tuning.strings() == self.hand().tuning.strings();
        has_as_many && setting.taken(&Data::text(tuning.word())).is_ok()
    }

    /// The setting's word and value in the data of the instrument's oscillators that tune it to a tuning.
    pub fn tuning_data(&self, tuning: OpenTuning) -> (&'static str, Data) {
        ((self.lanes.tuning)(&self.spec).name(), Data::text(tuning.word()))
    }

    /// Every note of a list that has no place yet given one, in time order, by the type's own placing; a note none of
    /// its lanes reaches stays with no place, and is silent.
    pub fn place(&self, notes: &mut [NoteToPlace]) {
        (self.lanes.place)(&self.spec, notes);
        for place in notes.iter_mut().filter_map(|note| note.marks.style.place.as_mut()) {
            if let Some(half_steps) = self.retuned.get(place.lane()) {
                *place = place.retuned_by(*half_steps);
            }
        }
    }

    /// How long before a note of a style the hand that plays it lands on its lane, in seconds; none where no hand
    /// lands before it.
    pub fn lands_before(&self, style: &NoteStyle) -> f64 {
        (self.lanes.lands_before)(&self.spec, style)
    }

    /// When the hand reaches the lane of a key that joins the chord of the keys pressed just before it.
    pub fn strum_key(&self, key: JoiningKey) -> StrumPlace {
        (self.lanes.strum_key)(&self.spec, key)
    }
}

/// The marks of notes, each of a pitch with its marks, started together on the oscillators a spec describes: placed as
/// one chord by their type's own placing where it plays in lanes, as a clip's notes are; else as given.
pub fn placed_together(spec: &Data, notes: &[(f64, NoteMarks)]) -> Vec<NoteMarks> {
    let (start, end) = (Rational::ZERO, Rational::whole(1));
    let to_place = |(pitch, marks): &(f64, NoteMarks)| NoteToPlace {
        start,
        end,
        written: start,
        pitch: pitch.round() as i64,
        marks: *marks,
        stays: None,
    };
    let mut placed: Vec<NoteToPlace> = notes.iter().map(to_place).collect();
    if let Some(placer) = NotePlacer::from_spec(spec) {
        placer.place(&mut placed);
    }
    placed.iter().map(|note| note.marks).collect()
}

impl Polyphony {
    /// Whether it plays voices of its oscillators, however many.
    pub fn has_voices(self) -> bool {
        matches!(
            self,
            Polyphony::Voices(_) | Polyphony::OneVoice | Polyphony::Keys | Polyphony::Lanes(_)
        )
    }

    /// Whether each note it plays has envelopes of its own, as a voice and one drum's hit have: a kit's hits have none.
    pub fn has_envelopes(self) -> bool {
        self != Polyphony::Kit
    }

    /// Whether a note sounds for as long as it lasts: a voice does, while a drum's or a kit's hit rings out on its own
    /// whatever the note's length, as the engine plays it.
    pub fn plays_lengths(self) -> bool {
        self.has_voices()
    }
}

/// How many oscillators a voice of a type has, as its page shows them: one, which the Mod Matrix reads and moves as Osc 1
/// and as all there are; or several, of which the type itself offers those it plays one by one. A drum's and a kit's
/// hits have none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OscillatorCount {
    None,
    One,
    Several,
}

/// Where a type sounds best: Speech's says words, its notes each a line. Only an instrument of one drum offers those
/// for drums, only a kit offers kits, and neither offers any other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Suitability {
    Any,
    Bass,
    Chords,
    Drum,
    Kit,
    Speech,
}

impl Suitability {
    /// Whether it is a drum's: one drum's or a kit's.
    pub fn is_drum(self) -> bool {
        matches!(self, Suitability::Drum | Suitability::Kit)
    }
}

/// One oscillator type: its name, its description, how it is built and tuned, how its page edits it, what it plays,
/// how many oscillators its voice has, where it sounds best, the notes it is made for, whether its aliasing and whether its tracking is its own sound,
/// whether it offers Glide, its part config: the whole sound an instrument starts with when it plays the type, for the
/// first type of a family, and for any other what it starts on over its family's, such as its own Voices; and its gain
/// in decibels, which brings it at its defaults to the loudness of the General MIDI piano playing the same notes (the
/// user's level match, 1495 B).
pub struct OscillatorEntry {
    pub name: &'static str,
    pub part: &'static Part,
    pub(crate) build: Build,
    pub(crate) tuning: fn(&Data) -> f64,
    pub(crate) editor: SavedObjectAccess,
    pub plays: Polyphony,
    pub count: OscillatorCount,
    pub range: Suitability,
    /// The notes a spec of the type is made for, by MIDI number, which its guide page gives as its suggested range,
    /// such as the notes a Guitar's tuning reaches; notes outside it play as well. None for a drum's or a kit's, which
    /// play hits, and for Speech's, whose notes sound only the words of a pattern.
    pub suggested_range: fn(&Data) -> Option<RangeInclusive<u8>>,
    /// How many octaves over the one from middle C a tune is played on an instrument a spec makes, below 0 for one played
    /// lower, such as a bass.
    pub register_octaves: fn(&Data) -> i64,
    pub aliasing: Aliasing,
    pub tracking: Tracking,
    pub(crate) glide: GlideSupport,
    pub(crate) part_config: Option<&'static PartConfig>,
    /// Its named sounds, its plain sound first.
    pub presets: &'static [SoundPreset],
    /// How its Oscillators part is drawn.
    pub pictures: PicturePlan,
    pub(crate) gain_decibels: f64,
    /// The names of the ways of playing a note it declares for a spec, such as a Guitar's in its mode, in the order of
    /// a step's keyswitch slots, which choose them; each slot's keyswitch is the MIDI note of its slot's number. None
    /// for a type that declares none.
    pub techniques: fn(&Data) -> Vec<&'static str>,
}

/// The techniques of a type that declares none.
pub(crate) fn no_techniques(_spec: &Data) -> Vec<&'static str> {
    Vec::new()
}

/// Whether a type's aliasing is avoided, as every wave's is band-limited, or is the instrument's own sound, kept on
/// purpose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aliasing {
    Avoided,
    OwnSound,
}

/// Whether a type plays each note at its equal-tempered frequency, or its tracking strays from it as the instrument's
/// own sound, on purpose, as Growl's runs sharp at the bottom and flat at the top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tracking {
    Exact,
    OwnSound,
}

/// Whether a type offers Glide, sliding from one note into the next when it plays one note at a time; or, as a speech
/// synth does, slides its sounding voice to every note's pitch, always, at the glide time alone, shown as Pitch glide
/// (3472 A).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum GlideSupport {
    Offered,
    PitchGlide,
    Never,
}

/// Whether the oscillator type of a name offers Glide; a name no registry holds offers none.
pub fn offers_glide(name: &str) -> bool {
    glide_support(name) == GlideSupport::Offered
}

/// How the oscillator type of a name glides; a name no registry holds never does.
pub(crate) fn glide_support(name: &str) -> GlideSupport {
    registry::entry(REGISTRY, name).map_or(GlideSupport::Never, |entry| entry.glide)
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

    fn picture_plan(&self) -> Option<PicturePlan> {
        Some(self.pictures)
    }

    /// What every voice offers, its one oscillator beside it where it has one, and what the type offers of its own.
    fn offers(&self) -> Vec<MatrixOffers> {
        let of_voice: &[MatrixOffers] = match self.count {
            OscillatorCount::None => &[],
            OscillatorCount::One => &[offers::EVERY_VOICE, offers::ONE_OSCILLATOR],
            OscillatorCount::Several => &[offers::EVERY_VOICE],
        };
        of_voice.iter().copied().chain([self.part.offers]).collect()
    }

    fn editor(&self) -> Option<SavedObjectAccess> {
        Some(self.editor)
    }
}

/// A type's name as its picker shows it, by its name in the file; nothing for a name no entry has.
pub fn shown_name(name: &str) -> &'static str {
    registry::entry(REGISTRY, name).map_or("", Registered::shown_name)
}

/// How many entries of pictures a type declares, by its name, its wave with its harmonics one.
pub fn picture_count(name: &str) -> usize {
    registry::entry(REGISTRY, name).map_or(0, |entry| entry.pictures.entries().len())
}

/// What a type of oscillators plays, by its name; voices for a name no entry holds.
pub fn plays(name: &str) -> Polyphony {
    registry::entry(REGISTRY, name).map_or(Polyphony::Voices(MAX_VOICES), |entry| entry.plays)
}

/// The names of the techniques a type declares for a spec of it, by its name, in slot order; none for a name the
/// registry does not list.
pub fn techniques(name: &str, spec: &Data) -> Vec<&'static str> {
    registry::entry(REGISTRY, name).map_or_else(Vec::new, |entry| (entry.techniques)(spec))
}

/// Where a type sounds best, by its name.
pub fn range(name: &str) -> Suitability {
    registry::entry(REGISTRY, name).map_or(Suitability::Any, |entry| entry.range)
}

/// Whether a track that takes the types of a range takes the type of a name: a kit's on a kit's track, a drum's on one
/// drum's, any other on neither's.
pub fn is_taken(name: &str, takes: Suitability) -> bool {
    let family = |range: Suitability| match range {
        Suitability::Bass | Suitability::Chords | Suitability::Speech => Suitability::Any,
        other => other,
    };
    family(range(name)) == family(takes)
}

/// The presets of a type, by its name, its plain sound first; none for a name no entry holds.
pub fn presets(name: &str) -> &'static [SoundPreset] {
    registry::entry(REGISTRY, name).map_or(&[], |entry| entry.presets)
}

/// The first type, in the order its picker offers them, that a track taking the types of a range takes.
pub fn first_taken(takes: Suitability) -> &'static str {
    let first = REGISTRY.iter().find(|entry| is_taken(entry.name, takes));
    first.map_or(basic::BASIC.name, |entry| entry.name)
}

/// The whole sound an instrument starts with when its oscillators are of a type: the part config of the first type of
/// its family, with the type's own over it.
pub(crate) fn starting_config(entry: &OscillatorEntry) -> Data {
    let first = first_taken(entry.range);
    let family = registry::entry(REGISTRY, first).and_then(|first| first.part_config);
    let mut config = family.map_or(Data::Null, |config| config.to_data());
    if let Some(own) = entry.part_config.filter(|_| entry.name != first) {
        config.set_all(&own.to_data());
    }
    config
}

/// What a type of one voice starts on over its family's part config.
/// The footages a two- or three-oscillator type's octave offers, each a pipe's length in feet, and the one that plays
/// the note itself.
pub(crate) const FOOTAGES: [i64; 5] = [32, 16, 8, 4, 2];
pub(crate) const NOTE_FOOTAGE: i64 = 8;

/// How many octaves above the note a footage plays: 8' the note itself, each halving of the pipe an octave up.
pub(crate) fn footage_octaves(feet: i64) -> f64 {
    (NOTE_FOOTAGE as f64 / feet as f64).log2()
}

pub(crate) static ONE_VOICE: PartConfig = PartConfig::Map(&[(spec::VOICES, PartConfig::Whole(1))]);

/// Whether the oscillators a spec describes offer Glide, their type the one a spec that names none plays.
pub fn offers_glide_of(spec: &Data) -> bool {
    offers_glide(&OSCILLATORS_TYPE.value_in(spec))
}

/// Whether the oscillators a spec describes slide by a glide time: those offering Glide, and Speech's Pitch glide.
pub fn has_glide_time_of(spec: &Data) -> bool {
    glide_support(&OSCILLATORS_TYPE.value_in(spec)) != GlideSupport::Never
}

/// The gain the oscillators a spec describes play at, as an amplitude: their type's level match; none for a type no
/// entry holds.
pub fn gain_of(spec: &Data) -> f64 {
    registry::entry(REGISTRY, &OSCILLATORS_TYPE.value_in(spec))
        .map_or(1.0, |entry| crate::dsp::decibel_gain(entry.gain_decibels))
}

/// What the oscillators a spec describes play, their type the one a spec that names none plays unless given.
pub fn plays_of(spec: &Data) -> Polyphony {
    plays(&OSCILLATORS_TYPE.value_in(spec))
}

/// Every oscillator type, the one list of them, in the order its picker offers them.
pub static REGISTRY: &[OscillatorEntry] = &[
    basic::ENTRY,
    asheville::ENTRY,
    sid::ENTRY,
    pocket::ENTRY,
    oh3::ENTRY,
    drum::ENTRY,
    kit::ENTRY,
    glitch_computer::ENTRY,
    glitch_drum::ENTRY,
    ultrasawrus::ENTRY,
    power_cart::ENTRY,
    stringy::ENTRY,
    organ::ENTRY,
    drone::ENTRY,
    growl::ENTRY,
    speech::ENTRY,
    guitar::ENTRY,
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
    /// What the Mod Matrix moves one oscillator alone by, where the type plays them one by one: its pitch in semitones, its Detune and Fine
    /// with it, and its pulse width.
    pub osc_pitch: [f64; OWN_OSCILLATORS],
    pub osc_width: [f64; OWN_OSCILLATORS],
    /// What the Mod Matrix moves each of Asheville's oscillators' Mix by, and Basic's oscillator's Level, a share of
    /// full either way, unrounded.
    pub osc_mix: [f64; OWN_OSCILLATORS],
    pub level: f64,
    /// What moves each setting of the type's own, as a share of its whole range either way.
    pub of_type: [f64; type_move::COUNT],
    /// How far the glide still has to slide, in semitones, already in the pitch: what an oscillator that does not
    /// glide, such as Growl's Osc 2, takes away.
    pub glide: f64,
    /// The keys the instrument holds down, as far from the voice's key as they reach, which a type that plays two keys
    /// at once, such as Growl with Duo on, plays.
    pub keys: PressedKeySpan,
}

/// How far the lowest and the highest key an instrument holds down stand from a voice's key, in semitones, the voice's
/// own key counted held: both none with one key held.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PressedKeySpan {
    pub lowest: f64,
    pub highest: f64,
}

/// How many octaves a type's time moves at a Mod Matrix route's full amount.
pub(crate) const TIME_OCTAVES: f64 = 4.0;

/// The index in `OscillatorModulation::of_type` of each setting that the Mod Matrix moves. Only one type sounds in a voice, so the
/// types share the indexes.
pub(crate) mod type_move {
    pub(crate) const GRAIN: usize = 0;
    pub(crate) const TONE: usize = 1;
    pub(crate) const DRIVEN_BY: usize = 2;
    pub(crate) const HARMONICS: usize = 1;
    pub(crate) const SPREAD: usize = 2;
    pub(crate) const WAVE: usize = 3;
    pub(crate) const FOLD: usize = 4;
    pub(crate) const ATTACK: usize = 5;
    pub(crate) const DECAY: usize = 6;
    pub(crate) const BODY: usize = 7;
    pub(crate) const BEND: usize = 8;
    pub(crate) const BEND_TIME: usize = 9;
    pub(crate) const OCTAVE_UP: usize = 3;
    pub(crate) const OCTAVE_DOWN: usize = 4;
    pub(crate) const SUB: usize = 5;
    pub(crate) const DRIVE: usize = 6;
    /// Speech's gauges.
    pub(crate) const SIZE: usize = 0;
    pub(crate) const PACE: usize = 1;
    pub(crate) const CONSONANTS: usize = 2;
    pub(crate) const BUZZ: usize = 3;
    pub(crate) const BREATH: usize = 4;
    pub(crate) const CLOCK: usize = 5;
    pub(crate) const WIDTH: usize = 6;
    /// The Guitar's pick.
    pub(crate) const PICK_NOISE: usize = 0;
    /// Growl's gauges.
    pub(crate) const GROWL_DETUNE: usize = 0;
    pub(crate) const GROWL_FM: usize = 1;
    pub(crate) const GROWL_LEVEL1: usize = 2;
    pub(crate) const GROWL_LEVEL2: usize = 3;
    pub(crate) const GROWL_NOISE: usize = 4;
    pub(crate) const GROWL_UNEVEN: usize = 5;
    pub(crate) const GROWL_DRIFT: usize = 6;
    /// As many as Drone's gauges, the most a type moves, each at its place in `drone::gauges::DroneGauge`.
    pub(crate) const COUNT: usize = super::drone::MATRIX_GAUGES;
    /// The Organ's drawbars, 16' to 1'.
    pub(crate) const DRAWBARS: [usize; 9] = [0, 1, 2, 3, 4, 5, 6, 7, 8];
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
    /// oscillator whose parts drift or stray takes one.
    pub fn seed_unit(&mut self, seed: u64) {
        match self {
            CompiledOscillators::Asheville(asheville) => asheville.seed(seed),
            CompiledOscillators::GlitchComputer(computer) => computer.seed(seed),
            CompiledOscillators::Stringy(stringy) => stringy.seed(seed),
            CompiledOscillators::Organ(organ) => organ.seed(seed),
            CompiledOscillators::Drone(drone) => drone.seed(seed),
            CompiledOscillators::Growl(growl) => growl.seed(seed),
            CompiledOscillators::Ultrasawrus(stack) => stack.seed(seed),
            _ => {}
        }
    }

    /// Ready a voice's state as its note begins, with the line of Words it says, which only Speech reads.
    pub fn begin(
        &self,
        state: &mut OscillatorState,
        pitch: f64,
        words_line: Option<speech::SpokenLine>,
    ) {
        *state = OscillatorState { words_line, placed: state.placed, ..OscillatorState::default() };
        if let CompiledOscillators::GlitchComputer(computer) = self {
            computer.begin(state, pitch);
        }
        if let CompiledOscillators::Acid { rate, .. } = self {
            state.coupling = Some(OnePoleHighpass::new(oh3::COUPLING_HIGHPASS_HZ, *rate));
        }
        self.retune(state, pitch, Sweep::Restarts);
    }

    /// Glide what moves from where the oscillators an edit replaces had it, with as much of that edit's move left: each
    /// of Basic's oscillators' Level, where both are Basic, and Drone's whole sound, where both are Drone.
    pub fn glide_from(&mut self, old: &CompiledOscillators, left: f64) {
        match (self, old) {
            (
                CompiledOscillators::Basic { partials },
                CompiledOscillators::Basic { partials: old_partials },
            ) => {
                for (partial, was) in partials.iter_mut().zip(old_partials) {
                    partial.level.glide_from(was.level, left);
                }
            }
            (CompiledOscillators::Drone(drone), CompiledOscillators::Drone(old)) => {
                drone.glide_from(old, left);
            }
            _ => {}
        }
    }

    /// Ready a voice carried into this sound from another while it sounds: the read speeds it worked out from the old
    /// sound's tuning (Basic's Detune and Fine, Oh3's) are worked out again at its next sample, so that a voice holds
    /// nothing of a setting; and the handheld chip's register, for the note's pitch, goes over to the new sound's clock.
    pub fn carry(&self, state: &mut OscillatorState, from: &CompiledOscillators, pitch: f64) {
        state.speeds_for = f64::NAN;
        self.carry_register(state, from, pitch);
        match self {
            CompiledOscillators::Growl(growl) => growl.carry(state),
            CompiledOscillators::Guitar(guitar) => guitar.carry(state),
            CompiledOscillators::Drone(drone) => drone.carry(state),
            _ => {}
        }
    }

    /// Tune what a type holds of the note's pitch to a note it now plays, as a restrike or a slide makes it play: the
    /// handheld chip's period register, set from the pitch, its sweep starting again from there where a new note is
    /// struck, as one written to the chip does, and going on through a slide. A type that reads the pitch as it plays
    /// holds nothing of it.
    pub fn retune(&self, state: &mut OscillatorState, pitch: f64, sweep: Sweep) {
        if let CompiledOscillators::Pocket { clock, .. } = self {
            state.period = pocket::register_of(*clock, pitch);
            if sweep == Sweep::Restarts {
                state.ticks = None;
                state.chip_register = pocket::noise::ChipRegister::default();
            }
        }
        if let CompiledOscillators::PowerCart(cart) = self {
            cart.retune(state, pitch, sweep);
        }
        if sweep == Sweep::Restarts {
            self.strike(state);
        }
    }

    /// Fires a type's own envelope, or starts saying the note's line.
    fn strike(&self, state: &mut OscillatorState) {
        if let CompiledOscillators::GlitchDrum(drum) = self {
            drum.strike(state);
        }
        if let CompiledOscillators::Speech(speaker) = self {
            speaker.begin(&mut state.speech, state.words_line);
        }
        if let CompiledOscillators::Guitar(guitar) = self {
            guitar.strike(state);
        }
    }

    /// How long before a note of a style the hand that plays it lands on what it plays, in seconds: none on a type that
    /// no hand plays, and for a note that no hand touches first.
    pub fn lands_before(&self, style: &NoteStyle) -> f64 {
        match self {
            CompiledOscillators::Guitar(guitar) => guitar.lands_before(style),
            _ => 0.0,
        }
    }

    /// Land the hand that plays a note, so many samples before the note, on what a voice sounds.
    pub fn land(&self, state: &mut OscillatorState, note: &ComingNote, samples: u32) {
        if let CompiledOscillators::Guitar(guitar) = self {
            guitar.land(state, note, samples);
        }
    }

    /// Whether the hand that lands for a note of a style is heard before the note, also where nothing sounds yet.
    pub fn is_heard_landing(&self, style: &NoteStyle) -> bool {
        match self {
            CompiledOscillators::Guitar(guitar) => guitar.is_heard_landing(style),
            _ => false,
        }
    }

    /// What ends the sound of a note's lane once the note has ended: its end itself on a type that plays in no lanes.
    pub fn lane_end(&self) -> LaneEnd {
        match self {
            CompiledOscillators::Guitar(guitar) => guitar.lane_end(),
            _ => LaneEnd::AtItsEnd,
        }
    }

    /// Whether the lane of an earlier note is stopped by one in another lane that starts so many seconds after it, on a
    /// type whose lanes end at a later note, as the type says.
    pub fn is_stopped_by(&self, earlier: &PlacedNote, later: &PlacedNote, apart: f64) -> bool {
        match self {
            CompiledOscillators::Guitar(guitar) => guitar.is_stopped_by(earlier, later, apart),
            _ => false,
        }
    }

    /// End the swell that a type starts each note with, where it has one, so that the note is at its full level.
    pub(crate) fn end_swell(&self, state: &mut OscillatorState) {
        if let CompiledOscillators::Stringy(_) = self {
            stringy::Stringy::end_swell(state);
        }
    }

    /// Tell a voice's oscillators, as its note begins, whether the other keys were all up, which strikes the Organ's
    /// percussion.
    pub fn begin_among(&self, state: &mut OscillatorState, keys: organ::KeysDown) {
        if let CompiledOscillators::Organ(organ) = self {
            organ.begin_among(state, keys);
        }
    }

    /// Whether the type says lines of Words, each started by a pass of a pattern, while notes only steer its pitch
    /// (SYN-37.16).
    pub fn says_words(&self) -> bool {
        matches!(self, CompiledOscillators::Speech(_))
    }

    /// Whether a note rings past its end, by an envelope of the oscillator's own.
    pub fn rings_out(&self) -> bool {
        matches!(
            self,
            CompiledOscillators::GlitchDrum(_)
                | CompiledOscillators::Stringy(_)
                | CompiledOscillators::Guitar(_)
        )
    }

    /// Whether the type strikes each note as hard as its velocity says, so that its sound is at the note's level
    /// already and the voice adds no level of its own.
    pub fn sets_own_level(&self) -> bool {
        matches!(self, CompiledOscillators::Guitar(_))
    }

    /// How a type that plays in lanes plays a note of a pitch and a velocity from 0 to 1, at a new song's tempo until
    /// it is given the song's: at the place it was given before it was played, with its techniques; none on any other
    /// type, and for a note with no place, which none of its lanes reaches.
    pub fn placed(&self, pitch: f64, style: NoteStyle, velocity: f64) -> Option<PlacedNote> {
        let place = style.place.filter(|_| matches!(self, CompiledOscillators::Guitar(_)))?;
        Some(PlacedNote {
            place,
            techniques: style.techniques,
            velocity,
            pitch,
            slid: style.slid,
            is_up: style.stroke == PickStroke::Up,
            strum: style.strum,
            tempo: FIRST_TEMPO,
            random: 0.0,
            moved: style.moved,
            plucked_before: style.plucked_before(),
        })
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
            CompiledOscillators::Sid { .. } => {
                state.noise_register = sid::noise::NoiseRegister::from_share(free_phase(random, 0));
            }
            CompiledOscillators::GlitchComputer(computer) => {
                computer.free_run(state, free_phase(random, 0));
            }
            CompiledOscillators::Ultrasawrus(stack) => stack.free_run(state, random),
            CompiledOscillators::PowerCart(cart) => cart.free_run(state, random),
            CompiledOscillators::Stringy(_) => stringy::Stringy::free_run(state, random),
            CompiledOscillators::Organ(organ) => organ.free_run(state, random),
            CompiledOscillators::Drone(drone) => drone.free_run(state, random),
            CompiledOscillators::Growl(growl) => growl.free_run(state, random),
            CompiledOscillators::Speech(speaker) => speaker.free_run(&mut state.speech, random),
            _ => {}
        }
    }

    /// Whether notes that touch, one starting within a short time of the last's end, are one held note, the pitch moving
    /// to the new note's (Drone).
    pub fn joins_notes(&self) -> bool {
        matches!(self, CompiledOscillators::Drone(_))
    }

    /// Whether a voice plays the keys the instrument holds down (`OscillatorModulation::keys`), going on while any is
    /// held and ending when the last comes up (Growl's Duo).
    pub fn plays_held_keys(&self) -> bool {
        matches!(self, CompiledOscillators::Growl(growl) if growl.plays_held_keys())
    }

    /// Whether every key of the type sounds from one source the instrument shares, which is worked out a span at a time.
    pub fn has_shared_source(&self) -> bool {
        matches!(self, CompiledOscillators::Stringy(_) | CompiledOscillators::Organ(_))
    }

    /// Go on from the shared source of the oscillators an edit replaces, where both are of the type that has it.
    pub fn carry_source(&mut self, from: &CompiledOscillators) {
        match (self, from) {
            (CompiledOscillators::Stringy(stringy), CompiledOscillators::Stringy(old)) => {
                stringy.carry_source(old);
            }
            (CompiledOscillators::Organ(organ), CompiledOscillators::Organ(old)) => {
                organ.carry_source(old);
            }
            _ => {}
        }
    }

    /// Work out the shared source through a span, for the keys of the pitches given, where the type has one.
    pub fn run_source(&mut self, span: source::SourceSpan, keys: impl Iterator<Item = f64>) {
        match self {
            CompiledOscillators::Stringy(stringy) => stringy.run_source(span, keys),
            CompiledOscillators::Organ(organ) => organ.run_source(span, keys),
            _ => {}
        }
    }

    /// Choose the table band for the span of BAND_SPAN samples ahead from the highest pitch the note will sound: its
    /// pitch, the most the modulation bent it up over the span before, and an arpeggio's highest step, so that a pitch
    /// modulated up fast, as analog-style FM does, reads a table cut low enough not to fold its harmonics back down.
    pub fn choose_band(&self, state: &mut OscillatorState, pitch: f64, reach: f64) {
        let highest_step = match self {
            CompiledOscillators::Sid { arpeggio, .. } => arpeggio.highest(),
            _ => 0.0,
        };
        let frequency = match self {
            CompiledOscillators::Pocket { clock, .. } => {
                pocket::hertz_of(*clock, state.period) * OCTAVE.powf(reach / SEMITONES_AN_OCTAVE)
            }
            _ => frequency_of(pitch + reach + highest_step),
        };
        state.band = match self {
            CompiledOscillators::PowerCart(_) => tables::band_of(frequency),
            _ => WaveTables::band_of(frequency),
        };
    }

    /// Whether its left and right differ.
    pub fn is_stereo(&self) -> bool {
        match self {
            CompiledOscillators::Ultrasawrus(stack) => stack.is_stereo(),
            CompiledOscillators::Drone(_) => true,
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
            CompiledOscillators::Stringy(stringy) => stringy.sample(state, note),
            CompiledOscillators::Guitar(guitar) => guitar.sample(state, note),
            CompiledOscillators::Organ(organ) => organ.sample(state, note),
            CompiledOscillators::Drone(drone) => drone.sample(state, note),
            CompiledOscillators::Growl(growl) => growl.sample(state, note),
            CompiledOscillators::Speech(speaker) => speaker.sample(&mut state.speech, note),
            CompiledOscillators::Silent => OscillatorSample::mono(0.0),
        }
    }
}

/// What a sample of an oscillator is worked out from: the note's pitch, how far into it, how far into it it was let go,
/// if it was, and how far into it it ended, where its lane goes on sounding until a later note, what moves it, and the
/// sample's place in its instrument's chunk, where a shared source is read.
#[derive(Clone, Copy)]
pub struct SampledNote {
    pub pitch: f64,
    pub seconds: f64,
    pub released: Option<f64>,
    pub ended: Option<f64>,
    /// When the last note of the instrument that was down ended, in seconds after this one's start; none while one is
    /// down.
    pub rested: Option<f64>,
    pub moves: OscillatorModulation,
    pub rate: f64,
    pub at: usize,
    /// How much of an edit's move the oscillators' settings have still to go.
    pub edit_left: f64,
}

impl SampledNote {
    /// A note at the tests' rate that nothing moves.
    #[cfg(test)]
    #[cfg(test)]
    pub(crate) fn unmoved(pitch: f64) -> SampledNote {
        SampledNote {
            pitch,
            seconds: 0.0,
            released: None,
            ended: None,
            rested: None,
            moves: OscillatorModulation::default(),
            rate: crate::dsp::testing::RATE,
            at: 0,
            edit_left: crate::dsp::smoother::SETTLED,
        }
    }
    /// The same note, seconds into it.
    #[cfg(test)]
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
    pub(crate) fn ending(sampled: (f64, bool)) -> OscillatorSample {
        let (value, is_over) = sampled;
        OscillatorSample { left: value, right: value, is_over }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::{RATE, TENTH_SECOND};
    use crate::synth::oscillators::testing::{crossings, period, played, played_keys};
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
        let paces =
            phases::Paces { own: frequency / RATE, second: master / RATE, synced_to: Some(0.0) };
        let synced = sid::synced::SyncedWave { wave: SidWave::Saw, width, paces, is_rung: false };
        let values: Vec<f64> =
            (0..TENTH_SECOND).map(|_| sid::synced::synced_sample(&mut state, synced)).collect();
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
        // A kit's oscillators show no row of their own: its Kit tab edits its voices, which its own tests try.
        for entry in REGISTRY.iter().filter(|entry| entry.plays != Polyphony::Kit) {
            settings_keep_what_is_set_leave_their_start_out_and_refuse_past_their_limits(
                entry.name,
                &entry.editor,
            );
        }
    }

    /// No two engines that play notes sound alike: a second of A3 from each, heard and brought to one level, differs
    /// from every other's by more than its own level at some sample. Speech is left out: a note alone says no line, so
    /// it is silent here, and its own tests hear it.
    #[test]
    fn no_two_engines_sound_alike() {
        let a3 = 57.0;
        // Sixty decibels under full scale: an engine any quieter is silent, and silence would differ from every sound.
        let least_heard = 1e-3;
        let heard: Vec<(&str, Vec<f64>)> = REGISTRY
            .iter()
            .filter(|entry| entry.plays.has_voices() && entry.range != Suitability::Speech)
            .map(|entry| {
                let samples = played(vec![(spec::TYPE, entry.name.into())], a3);
                let level = (samples.iter().map(|sample| sample * sample).sum::<f64>()
                    / samples.len() as f64)
                    .sqrt();
                assert!(level > least_heard, "{} is silent: {level}", entry.name);
                (entry.name, samples.iter().map(|sample| sample / level).collect())
            })
            .collect();
        let least_apart = 0.0;
        for (place, (name, samples)) in heard.iter().enumerate() {
            for (other, other_samples) in &heard[place + 1..] {
                let apart = crate::dsp::testing::difference_decibels(samples, other_samples);
                assert!(apart > least_apart, "{name} and {other}: {apart:.1} dB");
            }
        }
    }

    /// On every type whose keys sound from one shared source, a bend moves every held key by the same ratio, as
    /// moving the shared masters does: A2 and E4 held together and bent an octave each repeat twice as often.
    #[test]
    fn a_bend_moves_every_held_key_by_the_same_ratio() {
        let (a2, e4, octave) = (45.0, 64.0, SEMITONES_AN_OCTAVE);
        let near = 0.01;
        for entry in REGISTRY.iter().filter(|entry| entry.plays == Polyphony::Keys) {
            let keys =
                |bend: f64| played_keys(vec![(spec::TYPE, entry.name.into())], &[a2, e4], bend);
            let (unbent, bent) = (keys(0.0), keys(octave));
            for (still, moved) in unbent.iter().zip(&bent) {
                let (unbent_period, bent_period) = (period(still), period(moved));
                let ratio = unbent_period / bent_period;
                let periods = format!("{unbent_period} and {bent_period} samples");
                assert!((ratio - OCTAVE).abs() < OCTAVE * near, "{}: {periods}", entry.name);
            }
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
