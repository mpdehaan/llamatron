// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tonewheel generator: 91 wheels on shafts turned by one motor, each wheel's pitch set by its pitch class's pair of
//! gears and its number of teeth, so that the wheels approximate equal temperament with small errors fixed for ever.
//!
//! The motor turns the shafts 20 times a second. A pitch class's gears turn its wheels at a ratio of two whole numbers
//! of teeth, here the pair of at most 110 teeth nearest the tempered ratio, worked out once; each octave up doubles a
//! wheel's teeth. A wheel is read as a sine with a little of its third harmonic, more on the low wheels and as they age,
//! and its level spread a little from wheel to wheel by age; both drawn for the instrument.
//!
//! The motor turns every wheel once a sample for the whole instrument, a span of samples at a time
//! (`oscillators/source.rs`), each wheel that a key held reads, however many keys read it; a bend moves the motor, and so
//! every key, together.

use crate::dsp::{Random, OCTAVE, SEMITONES_AN_OCTAVE};
use crate::synth::oscillators::source::{SourceClock, SourceSpan, SOURCE_SPAN};
use crate::synth::oscillators::tables::TABLE_SIZE;

/// How many wheels the generator has, and the MIDI key of the lowest, C one octave under the lowest key's 8'.
pub(super) const WHEEL_COUNT: usize = 91;
const LOWEST_WHEEL_KEY: i64 = 24;
/// How many times a second the motor turns the shafts, and the lowest wheels' teeth.
const SHAFT_HERTZ: f64 = 20.0;
const LOWEST_TEETH: f64 = 2.0;
/// The fewest and the most teeth a gear has.
const FEWEST_TEETH: u32 = 24;
const MOST_TEETH: u32 = 110;
const KEYS_AN_OCTAVE: usize = 12;
const MIDDLE_A: f64 = 69.0;
const A_HERTZ: f64 = 440.0;
/// A wheel's third harmonic, as a share of it: on the lowest wheel new and fully aged, falling to none on the highest.
const NEW_HARMONIC: f64 = 0.02;
const AGED_HARMONIC: f64 = 0.08;
/// How far a wheel's level strays at full age, as a share either way.
const AGED_LEVEL_SPREAD: f64 = 0.2;
const SEED: u64 = 91;
/// A wheel's third harmonic turns three times to its once.
const THIRD_HARMONIC_RATIO: f64 = 3.0;

/// The generator's wheels: each one's frequency, where it stood in its turn as the song began, its level and its third
/// harmonic's share; the sine they are read from; the motor's clock; and each wheel's sound through the span.
pub(super) struct Wheels {
    pub(super) hertz: [f64; WHEEL_COUNT],
    pub(super) starts: [f64; WHEEL_COUNT],
    pub(super) levels: [f64; WHEEL_COUNT],
    pub(super) harmonics: [f64; WHEEL_COUNT],
    sine: Vec<f32>,
    clock: SourceClock,
    sounds: [[f64; SOURCE_SPAN]; WHEEL_COUNT],
}

/// The gear pair nearest a ratio, as a ratio of two whole numbers of teeth.
fn gear_ratio(target: f64) -> f64 {
    let mut best = (f64::MAX, target);
    for driven in FEWEST_TEETH..=MOST_TEETH {
        let driving = (target * f64::from(driven)).round();
        if !(f64::from(FEWEST_TEETH)..=f64::from(MOST_TEETH)).contains(&driving) {
            continue;
        }
        let ratio = driving / f64::from(driven);
        let miss = (ratio - target).abs();
        if miss < best.0 {
            best = (miss, ratio);
        }
    }
    best.1
}

impl Wheels {
    /// The wheels new at a sample rate, each at the start of its turn, until the instrument draws their places and their
    /// age.
    pub(super) fn new(age: f64, rate: f64) -> Wheels {
        let ratios: [f64; KEYS_AN_OCTAVE] = std::array::from_fn(|class| {
            let key = (LOWEST_WHEEL_KEY + class as i64) as f64;
            let tempered = A_HERTZ * OCTAVE.powf((key - MIDDLE_A) / SEMITONES_AN_OCTAVE);
            gear_ratio(tempered / (SHAFT_HERTZ * LOWEST_TEETH))
        });
        let hertz = std::array::from_fn(|wheel| {
            let octave = (wheel / KEYS_AN_OCTAVE) as i32;
            SHAFT_HERTZ * ratios[wheel % KEYS_AN_OCTAVE] * LOWEST_TEETH * OCTAVE.powi(octave)
        });
        let harmonics = std::array::from_fn(|wheel| {
            let low = 1.0 - wheel as f64 / WHEEL_COUNT as f64;
            (NEW_HARMONIC + (AGED_HARMONIC - NEW_HARMONIC) * age) * low
        });
        let sine = (0..TABLE_SIZE)
            .map(|place| (std::f64::consts::TAU * place as f64 / TABLE_SIZE as f64).sin() as f32)
            .collect();
        let highest = (LOWEST_WHEEL_KEY + WHEEL_COUNT as i64 - 1) as f64;
        Wheels {
            hertz,
            starts: [0.0; WHEEL_COUNT],
            levels: [1.0; WHEEL_COUNT],
            harmonics,
            sine,
            clock: SourceClock::new(rate, highest),
            sounds: [[0.0; SOURCE_SPAN]; WHEEL_COUNT],
        }
    }

    /// Turn the wheels through a span, working out the sound of each wheel wanted.
    pub(super) fn run(&mut self, span: SourceSpan, wanted: &[bool; WHEEL_COUNT]) {
        self.clock.run(span);
        let count = span.count.min(SOURCE_SPAN);
        for wheel in (0..WHEEL_COUNT).filter(|wheel| wanted[*wheel]) {
            for place in 0..count {
                self.sounds[wheel][place] = self.sound(wheel, self.clock.times[place]);
            }
        }
    }

    /// A wheel's sound at the motor's time: its sine and its third harmonic, at its level.
    #[inline]
    fn sound(&self, wheel: usize, seconds: f64) -> f64 {
        let turn = (self.hertz[wheel] * seconds + self.starts[wheel]).rem_euclid(1.0);
        let place = turn * TABLE_SIZE as f64;
        let third = (place * THIRD_HARMONIC_RATIO) % TABLE_SIZE as f64;
        (super::super::read(&self.sine, place)
            + self.harmonics[wheel] * super::super::read(&self.sine, third))
            * self.levels[wheel]
    }

    /// A wheel's sound at a sample of the span, by its place in the instrument's chunk.
    #[inline]
    pub(super) fn at(&self, wheel: usize, at: usize) -> f64 {
        self.sounds[wheel][self.clock.place(at)]
    }

    /// Draw where each wheel stood as the song began, and its level's spread at an age, for an instrument.
    pub(super) fn seed(&mut self, seed: u64, age: f64) {
        let mut random = Random::new(SEED.wrapping_add(seed));
        for wheel in 0..WHEEL_COUNT {
            self.starts[wheel] = random.uniform();
            self.levels[wheel] = 1.0 + age * AGED_LEVEL_SPREAD * random.between(-1.0, 1.0);
        }
    }

    /// The wheel a key's footage reads, a number of semitones above the key: beyond either end of the generator it folds
    /// back an octave at a time, as the organ's lowest and highest footages do.
    pub(super) fn of(key: i64, semitones: i64) -> usize {
        let highest = LOWEST_WHEEL_KEY + WHEEL_COUNT as i64 - 1;
        let mut note = key + semitones;
        let octave = KEYS_AN_OCTAVE as i64;
        while note > highest {
            note -= octave;
        }
        while note < LOWEST_WHEEL_KEY {
            note += octave;
        }
        (note - LOWEST_WHEEL_KEY) as usize
    }

    /// A wheel's pitch against equal temperament, in cents.
    #[cfg(test)]
    pub(super) fn cents_off(&self, wheel: usize) -> f64 {
        let key = (LOWEST_WHEEL_KEY + wheel as i64) as f64;
        let tempered = A_HERTZ * OCTAVE.powf((key - MIDDLE_A) / SEMITONES_AN_OCTAVE);
        let cents_an_octave = 1200.0;
        cents_an_octave * (self.hertz[wheel] / tempered).log2()
    }
}
