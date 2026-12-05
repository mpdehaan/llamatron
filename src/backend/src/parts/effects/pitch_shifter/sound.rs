// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Pitch Shifter's sound: its settings read from its spec, the streams of grains or the carrier's notes planned
//! from the notes it follows whenever they change, and each sample through the chosen mode.

use llamatron_names::units::HALF_STEPS_PER_OCTAVE;
use llamatron_names::{divisions, frequency_words as words, spec};
use rmpv::Value;

use super::following::{Chord, Following, Shift, ShiftedNotes};
use super::formants::Throat;
use super::grains::{GrainTiming, Grains, StreamPlan, MOST_RATIOS, MOST_STREAMS};
use super::vocoder::{Carrier, Vocoder, MOST_CARRIERS};
use super::{names, GRIT, PITCH_SEMITONES, PITCH_STEPS, SIZE, SWARM, VOWEL};
use crate::dsp::{OCTAVE, SECONDS_A_MINUTE};
use crate::engine::FIRST_TEMPO;
use crate::instrument::clip_scale::ClipScale;
use crate::parts::effects::knobs::{GlidingKnobs, Knob, KNOB_COUNT};
use crate::parts::synth::oscillators::frequency_of;
use crate::parts::Setting;
use crate::protocol::values::{is_on, number, word};

/// The most Swarm voices, and how far apart the outermost stand at full Swarm: in cents of pitch and seconds of time.
const MOST_VOICES: usize = 6;
const WIDEST_CENTS: f64 = 25.0;
const WIDEST_SECONDS: f64 = 0.03;
const CENTS_A_SEMITONE: f64 = 100.0;
/// A grain's fades at no Grit, half the grain each, and at full Grit, two hundredths.
const SMOOTH_FADE: f64 = 0.5;
const HARDEST_FADE: f64 = 0.02;
/// The grain rate on a mixer, which hears no note to follow, and Vocalize's grains when no note has been struck.
const UNFOLLOWED_HERTZ: f64 = 75.0;
/// How often the throat is shaped again while Vowel glides, in samples.
const SHAPE_EVERY: u32 = 32;
/// The knob the Mod Matrix moves.
static TURNED: [Knob; 1] = [Knob::Vowel];

/// The way the sound is shifted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Granulate,
    Vocalize,
    Digitize,
}

/// How often grains start: so many a second, a division of the beat in quarter notes, or a share of the followed
/// note's frequency.
#[derive(Clone, Copy, Debug, PartialEq)]
enum GrainRate {
    Hertz(f64),
    Quarters(f64),
    OfNote(f64),
}

/// Each grain rate's word, and the rate it is.
const GRAIN_RATES: [(&str, GrainRate); 18] = [
    (words::HZ_8, GrainRate::Hertz(8.0)),
    (words::HZ_12, GrainRate::Hertz(12.0)),
    (words::HZ_16, GrainRate::Hertz(16.0)),
    (words::HZ_25, GrainRate::Hertz(25.0)),
    (words::HZ_35, GrainRate::Hertz(35.0)),
    (words::HZ_50, GrainRate::Hertz(50.0)),
    (words::HZ_75, GrainRate::Hertz(75.0)),
    (words::HZ_100, GrainRate::Hertz(100.0)),
    (words::HZ_150, GrainRate::Hertz(150.0)),
    (divisions::THIRTY_SECOND, GrainRate::Quarters(0.125)),
    (divisions::SIXTEENTH, GrainRate::Quarters(0.25)),
    (divisions::SIXTEENTH_TRIPLET, GrainRate::Quarters(1.0 / 6.0)),
    (divisions::EIGHTH, GrainRate::Quarters(0.5)),
    (divisions::EIGHTH_TRIPLET, GrainRate::Quarters(1.0 / 3.0)),
    (divisions::QUARTER, GrainRate::Quarters(1.0)),
    (names::HALF_NOTE, GrainRate::OfNote(0.5)),
    (names::WHOLE_NOTE, GrainRate::OfNote(1.0)),
    (names::DOUBLE_NOTE, GrainRate::OfNote(2.0)),
];

/// What its settings ask, as read from its spec.
#[derive(Clone, Copy, Debug)]
struct Asked {
    mode: Mode,
    steps: i64,
    semitones: i64,
    counts_steps: bool,
    swarm: f64,
    chord: Chord,
    grain_rate: GrainRate,
    grit: f64,
    climbs: bool,
    size: f64,
    carrier: Carrier,
    is_held: bool,
}

impl Asked {
    fn read(spec: &Value) -> Asked {
        Asked {
            mode: match word(spec, names::MODE, names::GRANULATE) {
                names::VOCALIZE => Mode::Vocalize,
                names::DIGITIZE => Mode::Digitize,
                _ => Mode::Granulate,
            },
            steps: read_number(spec, &PITCH_STEPS) as i64,
            semitones: read_number(spec, &PITCH_SEMITONES) as i64,
            counts_steps: word(spec, names::STEPS, names::SCALE_STEPS) == names::SCALE_STEPS,
            swarm: read_number(spec, &SWARM).clamp(0.0, 1.0),
            chord: chord_named(word(spec, names::CHORD, spec::OFF)),
            grain_rate: grain_rate_named(word(spec, names::GRAIN_RATE, names::WHOLE_NOTE)),
            grit: read_number(spec, &GRIT).clamp(0.0, 1.0),
            climbs: is_on(spec, names::CLIMB),
            size: read_number(spec, &SIZE),
            carrier: match word(spec, names::CARRIER, spec::SAW) {
                spec::PULSE => Carrier::Pulse,
                spec::NOISE => Carrier::Noise,
                _ => Carrier::Saw,
            },
            is_held: is_on(spec, names::HOLD),
        }
    }
}

/// A number setting from the spec, as the backend reads it, or the setting's own default where the spec gives none.
fn read_number(spec: &Value, setting: &Setting) -> f64 {
    number(spec, setting.key, setting.default_read().unwrap_or(0.0))
}

fn chord_named(name: &str) -> Chord {
    match name {
        names::THIRD => Chord::Third,
        names::FIFTH => Chord::Fifth,
        names::THIRD_AND_FIFTH => Chord::ThirdAndFifth,
        names::SEVENTH_CHORD => Chord::Seventh,
        _ => Chord::Off,
    }
}

fn grain_rate_named(name: &str) -> GrainRate {
    let found = GRAIN_RATES.iter().find(|(word, _)| *word == name);
    found.map_or(GrainRate::OfNote(1.0), |(_, rate)| *rate)
}

/// The Pitch Shifter: what it is asked, what it follows, and the grains, throat and vocoder that make its sound.
pub struct PitchShifter {
    asked: Asked,
    following: Following,
    grains: Grains,
    throat: Throat,
    vocoder: Vocoder,
    knobs: GlidingKnobs,
    tempo: f64,
    rate: f64,
    until_shaped: u32,
}

impl PitchShifter {
    pub fn compiled(spec: &Value, rate: f64) -> PitchShifter {
        let asked = Asked::read(spec);
        let mut set = [0.0; KNOB_COUNT];
        set[Knob::Vowel.index()] = read_number(spec, &VOWEL).clamp(0.0, 1.0);
        let mut shifter = PitchShifter {
            asked,
            following: Following::default(),
            grains: Grains::new(rate, 0),
            throat: Throat::new(rate),
            vocoder: Vocoder::new(rate, 0),
            knobs: GlidingKnobs::standing(set, &TURNED, rate),
            tempo: FIRST_TEMPO,
            rate,
            until_shaped: 0,
        };
        shifter.shape_throat();
        shifter.plan();
        shifter
    }

    /// One sample through the chosen mode.
    #[inline]
    pub fn process(&mut self, input: f64) -> f64 {
        match self.mode() {
            Mode::Granulate => {
                let timing = self.granulate_timing();
                self.grains.process(input, &timing)
            }
            Mode::Vocalize => {
                self.glide_vowel();
                let timing = self.vocalize_timing();
                let shifted = self.grains.process(input, &timing);
                self.throat.process(shifted)
            }
            Mode::Digitize => self
                .vocoder
                .process(input, self.asked.carrier, self.asked.is_held),
        }
    }

    /// Follow an instrument's notes and its clip's scale.
    pub fn hear_notes(&mut self) {
        self.following.hear_notes();
        self.plan();
    }

    pub fn note_on(&mut self, pitch: i64) {
        self.following.note_on(pitch);
        self.plan();
    }

    pub fn note_off(&mut self, pitch: i64) {
        self.following.note_off(pitch);
        self.plan();
    }

    pub fn notes_off(&mut self) {
        self.following.notes_off();
        self.plan();
    }

    pub fn set_scale(&mut self, scale: ClipScale) {
        self.following.set_scale(scale);
        self.plan();
    }

    /// The song's tempo now, in quarter notes a minute, which synced grains follow.
    pub fn set_tempo(&mut self, tempo: f64) {
        self.tempo = tempo.max(1.0);
    }

    /// Move Vowel by what the Mod Matrix moves it by.
    pub fn move_knobs(&mut self, moved: &[f64; KNOB_COUNT]) {
        self.knobs.move_by(moved);
    }

    /// Seed its grains' scatter and its noise carrier.
    pub fn seed(&mut self, number: u64) {
        self.grains = Grains::new(self.rate, number);
        self.vocoder = Vocoder::new(self.rate, number);
        self.plan();
    }

    pub fn tail_samples(&self) -> usize {
        self.grains.tail_samples()
    }

    pub fn reset(&mut self) {
        self.grains.reset();
        self.throat.reset();
        self.vocoder.reset();
    }

    /// The mode it plays: on a mixer, Digitize, which needs held notes, plays as Granulate.
    fn mode(&self) -> Mode {
        match self.asked.mode {
            Mode::Digitize if !self.following.hears_notes() => Mode::Granulate,
            mode => mode,
        }
    }

    /// How far Pitch moves: some steps of the scale or some half steps, as Steps says; on a mixer always half steps.
    fn shift(&self) -> Shift {
        if self.asked.counts_steps && self.following.hears_notes() {
            Shift::Steps(self.asked.steps)
        } else {
            Shift::Semitones(self.asked.semitones)
        }
    }

    /// Plan what plays from the notes now followed: the grains' streams, or the carrier's notes.
    fn plan(&mut self) {
        if self.mode() == Mode::Digitize {
            self.plan_carrier();
        } else {
            self.plan_streams();
        }
    }

    /// The grains' streams: each Swarm voice of each note of the shifted chord, or, with Climb, each Swarm voice
    /// stepping through the chord's notes grain by grain.
    fn plan_streams(&mut self) {
        let followed = self.following.followed();
        let notes = self
            .following
            .shifted(followed, self.shift(), self.asked.chord);
        let climbs =
            self.asked.climbs && self.following.hears_notes() && self.mode() == Mode::Granulate;
        let voices = swarm_voices(self.asked.swarm);
        let mut plans = [StreamPlan::at(1.0, 0.0, 0.0); MOST_STREAMS];
        let mut count = 0;
        for voice in voices.iter() {
            let offset = voice.seconds * self.rate;
            if climbs {
                plans[count] = climbing_plan(&notes, followed, voice.cents, offset);
                count += 1;
                continue;
            }
            for note in notes.all() {
                let ratio = ratio_of(note - followed, voice.cents);
                plans[count] = StreamPlan::at(ratio, offset, 1.0);
                count += 1;
            }
        }
        let level = 1.0 / (count.max(1) as f64).sqrt();
        for plan in &mut plans[..count] {
            plan.level = level;
        }
        self.grains.set_streams(&plans[..count]);
    }

    /// The carrier's notes: every held note shifted, with its chord, in each Swarm voice, as many as the carrier plays.
    fn plan_carrier(&mut self) {
        let voices = swarm_voices(self.asked.swarm);
        let mut pitches = [0.0; MOST_CARRIERS];
        let mut count = 0;
        for held in self.following.held() {
            let notes = self
                .following
                .shifted(*held, self.shift(), self.asked.chord);
            for note in notes.all() {
                count += tune_voices(note, &voices, &mut pitches[count..]);
            }
        }
        self.vocoder.set_pitches(&pitches[..count]);
    }

    /// How Granulate's grains are timed: by Grain rate, their fades and scatter by Grit.
    fn granulate_timing(&self) -> GrainTiming {
        let grit = self.asked.grit;
        let rate = match self.asked.grain_rate {
            GrainRate::OfNote(_) if !self.following.hears_notes() => {
                GrainRate::Hertz(UNFOLLOWED_HERTZ)
            }
            rate => rate,
        };
        GrainTiming {
            spacing: self.spacing(rate),
            period: matches!(rate, GrainRate::OfNote(_)).then(|| self.period()),
            fade: SMOOTH_FADE - grit * (SMOOTH_FADE - HARDEST_FADE),
            scatter: grit,
        }
    }

    /// How Vocalize's grains are timed: a period of the followed note apart, smooth, so the shift is clean.
    fn vocalize_timing(&self) -> GrainTiming {
        let rate = if self.following.hears_notes() && self.following.has_followed() {
            GrainRate::OfNote(1.0)
        } else {
            GrainRate::Hertz(UNFOLLOWED_HERTZ)
        };
        GrainTiming {
            spacing: self.spacing(rate),
            period: matches!(rate, GrainRate::OfNote(_)).then(|| self.period()),
            fade: SMOOTH_FADE,
            scatter: 0.0,
        }
    }

    /// The samples between grains at a grain rate.
    fn spacing(&self, rate: GrainRate) -> f64 {
        match rate {
            GrainRate::Hertz(hertz) => self.rate / hertz,
            GrainRate::Quarters(quarters) => quarters * SECONDS_A_MINUTE / self.tempo * self.rate,
            GrainRate::OfNote(share) => self.period() / share,
        }
    }

    /// The followed note's period, in samples.
    fn period(&self) -> f64 {
        self.rate / frequency_of(self.following.followed() as f64)
    }

    /// Glide Vowel, shaping the throat again now and then while it moves.
    #[inline]
    fn glide_vowel(&mut self) {
        if !self.knobs.is_gliding() {
            return;
        }
        self.knobs.glide();
        if self.until_shaped == 0 {
            self.shape_throat();
            self.until_shaped = SHAPE_EVERY;
        }
        self.until_shaped -= 1;
    }

    fn shape_throat(&mut self) {
        self.throat
            .shape(self.knobs.place(Knob::Vowel), self.asked.size);
    }
}

/// One Swarm voice: how far it is tuned from the others, in cents, and how much later it reads, in seconds.
#[derive(Clone, Copy, Debug, Default)]
struct SwarmVoice {
    cents: f64,
    seconds: f64,
}

/// The Swarm voices: one at none, more and wider as Swarm rises, spread evenly from the lowest and earliest to the
/// highest and latest.
fn swarm_voices(swarm: f64) -> SwarmVoices {
    let count = 1 + (swarm * (MOST_VOICES - 1) as f64).round() as usize;
    let mut voices = SwarmVoices {
        voices: [SwarmVoice::default(); MOST_VOICES],
        count,
    };
    for (index, voice) in voices.voices[..count].iter_mut().enumerate() {
        let place = if count == 1 {
            0.0
        } else {
            2.0 * index as f64 / (count - 1) as f64 - 1.0
        };
        voice.cents = place * WIDEST_CENTS * swarm;
        voice.seconds = (place + 1.0) / 2.0 * WIDEST_SECONDS * swarm;
    }
    voices
}

/// The Swarm voices in use.
struct SwarmVoices {
    voices: [SwarmVoice; MOST_VOICES],
    count: usize,
}

impl SwarmVoices {
    fn iter(&self) -> impl Iterator<Item = &SwarmVoice> {
        self.voices[..self.count].iter()
    }
}

/// A stream that climbs the shifted chord grain by grain, or up the octave when there is no chord.
fn climbing_plan(notes: &ShiftedNotes, followed: i64, cents: f64, offset: f64) -> StreamPlan {
    let mut climbed = [notes.shifted; MOST_RATIOS];
    let mut count = 0;
    if notes.chord_count == 0 {
        let note_and_octave = [notes.shifted, notes.shifted + HALF_STEPS_PER_OCTAVE];
        climbed[..note_and_octave.len()].copy_from_slice(&note_and_octave);
        count = note_and_octave.len();
    } else {
        for (place, note) in climbed.iter_mut().zip(notes.all()) {
            *place = note;
            count += 1;
        }
    }
    let mut plan = StreamPlan::at(1.0, offset, 1.0);
    for (ratio, note) in plan.ratios.iter_mut().zip(&climbed[..count]) {
        *ratio = ratio_of(note - followed, cents);
    }
    plan.ratio_count = count;
    plan
}

/// A note's frequency in each Swarm voice, in hertz, written into the places given as far as they reach; how many were
/// written.
fn tune_voices(note: i64, voices: &SwarmVoices, places: &mut [f64]) -> usize {
    let mut count = 0;
    for (place, voice) in places.iter_mut().zip(voices.iter()) {
        *place = frequency_of(note as f64 + voice.cents / CENTS_A_SEMITONE);
        count += 1;
    }
    count
}

/// The ratio a grain reads at to move a note some half steps and cents.
fn ratio_of(semitones: i64, cents: f64) -> f64 {
    OCTAVE.powf((semitones as f64 + cents / CENTS_A_SEMITONE) / HALF_STEPS_PER_OCTAVE as f64)
}
