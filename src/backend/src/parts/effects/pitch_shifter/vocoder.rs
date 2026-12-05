// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Digitize's vocoder: sixteen bands read how loud the instrument's sound is in each part of its spectrum, and the
//! same sixteen bands shape a carrier of band-limited saws, pulses or noise playing the held notes, shifted. Hold
//! freezes what the bands read, so the carrier keeps the last spectrum.

use crate::dsp::blep::{pulse, saw};
use crate::dsp::svf::{integrator_gain, Svf, SvfCoefficients};
use crate::dsp::Random;

/// How many bands, and the centers of the lowest and the highest in hertz; the others stand evenly in pitch between.
const BANDS: usize = 16;
const LOWEST_BAND: f64 = 100.0;
const HIGHEST_BAND: f64 = 8000.0;
/// How long each band's reading takes to rise and to fall, in seconds.
const RISE_SECONDS: f64 = 0.002;
const FALL_SECONDS: f64 = 0.025;
/// The most notes the carrier plays, and how long one takes to fade in or out, in seconds.
pub(super) const MOST_CARRIERS: usize = 24;
const CARRIER_FADE_SECONDS: f64 = 0.01;
/// How much of its cycle the pulse carrier is high for.
const PULSE_WIDTH: f64 = 0.25;
/// How much louder the bands play together, since each passes only its slice of the carrier.
const MAKE_UP: f64 = 6.0;

/// What the carrier is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Carrier {
    Saw,
    Pulse,
    Noise,
}

/// One note of the carrier: where it is in its cycle, how far it moves a sample, and its level fading to where it is
/// going.
#[derive(Clone, Copy, Debug, Default)]
struct CarrierNote {
    place: f64,
    step: f64,
    level: f64,
    target: f64,
}

/// The bands that read the sound and those that shape the carrier, what each reads, and the carrier's notes.
pub(super) struct Vocoder {
    coefficients: [SvfCoefficients; BANDS],
    reading: [Svf; BANDS],
    shaping: [Svf; BANDS],
    loudness: [f64; BANDS],
    notes: [CarrierNote; MOST_CARRIERS],
    note_count: usize,
    rise: f64,
    fall: f64,
    fade: f64,
    random: Random,
    rate: f64,
}

impl Vocoder {
    pub(super) fn new(rate: f64, seed: u64) -> Vocoder {
        let spread = (HIGHEST_BAND / LOWEST_BAND).powf(1.0 / (BANDS - 1) as f64);
        // Each band as wide as the gap to its neighbors, so that together they cover the spectrum evenly.
        let damping = (spread - 1.0) / spread.sqrt();
        let coefficients = std::array::from_fn(|band| {
            let hertz = LOWEST_BAND * spread.powi(band as i32);
            SvfCoefficients::new(integrator_gain(hertz, rate), damping)
        });
        Vocoder {
            coefficients,
            reading: [Svf::default(); BANDS],
            shaping: [Svf::default(); BANDS],
            loudness: [0.0; BANDS],
            notes: [CarrierNote::default(); MOST_CARRIERS],
            note_count: 0,
            rise: one_pole_share(RISE_SECONDS, rate),
            fall: one_pole_share(FALL_SECONDS, rate),
            fade: one_pole_share(CARRIER_FADE_SECONDS, rate),
            random: Random::new(seed),
            rate,
        }
    }

    /// The pitches the carrier plays from now on, in hertz: a note already playing glides on from its place, a new
    /// one fades in, and one no longer wanted fades out.
    pub(super) fn set_pitches(&mut self, hertz: &[f64]) {
        let count = hertz.len().min(MOST_CARRIERS);
        for (note, pitch) in self.notes.iter_mut().zip(&hertz[..count]) {
            note.step = pitch / self.rate;
            note.target = 1.0;
        }
        for note in &mut self.notes[count..] {
            note.target = 0.0;
        }
        self.note_count = count;
    }

    /// One sample: the sound read in each band, unless held, then the carrier shaped by what was read.
    #[inline]
    pub(super) fn process(&mut self, input: f64, carrier: Carrier, is_held: bool) -> f64 {
        let played = self.carrier_sample(carrier);
        let mut sum = 0.0;
        for band in 0..BANDS {
            let section = &self.coefficients[band];
            let read = section.damping * self.reading[band].process(input, section).band;
            if !is_held {
                let loudness = &mut self.loudness[band];
                let share = if read.abs() > *loudness {
                    self.rise
                } else {
                    self.fall
                };
                *loudness += (read.abs() - *loudness) * share;
            }
            let shaped = section.damping * self.shaping[band].process(played, section).band;
            sum += shaped * self.loudness[band];
        }
        sum * MAKE_UP
    }

    /// One sample of the carrier's notes, summed and evened by how many play.
    #[inline]
    fn carrier_sample(&mut self, carrier: Carrier) -> f64 {
        let noise = self.random.between(-1.0, 1.0);
        let mut sum = 0.0;
        for note in &mut self.notes {
            note.level += (note.target - note.level) * self.fade;
            if note.level <= f64::EPSILON && note.target == 0.0 {
                continue;
            }
            let wave = match carrier {
                Carrier::Saw => saw(note.place, note.step),
                Carrier::Pulse => pulse(note.place, note.step, PULSE_WIDTH),
                Carrier::Noise => noise,
            };
            sum += wave * note.level;
            note.place = (note.place + note.step).fract();
        }
        sum / (self.note_count.max(1) as f64).sqrt()
    }

    pub(super) fn reset(&mut self) {
        self.reading = [Svf::default(); BANDS];
        self.shaping = [Svf::default(); BANDS];
        self.loudness = [0.0; BANDS];
    }
}

/// The share of the way a one-pole follower moves each sample toward its target, to get most of the way there in a
/// time.
fn one_pole_share(seconds: f64, rate: f64) -> f64 {
    1.0 - (-1.0 / (seconds * rate)).exp()
}
