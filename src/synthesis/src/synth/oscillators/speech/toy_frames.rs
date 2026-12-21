// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Toy's frames, 40 a second, made from a phrase's frames away from the audio thread: each one's target power
//! spectrum, its autocorrelation, and the Levinson-Durbin recursion's ten reflection coefficients and gain
//! (`../llamatron_designs/notes/synthesis/SPEECH.md` 7.2, decision 7000), rounded to the chip's tables at 4-bit Grain (7.4).

use std::f64::consts::{PI, TAU};

use super::constants::chip::{COEFFICIENTS, ENERGIES};
use super::frames::{Frame, FRAME_LENGTH};
use super::sounds::FormantTarget;
use super::toy::{chirp_power_at, excitation_level};
use crate::dsp::{decibel_gain, MILLISECONDS_A_SECOND, OCTAVE, SEMITONES_AN_OCTAVE};

/// The lattice's order: ten reflection coefficients.
pub(super) const ORDER: usize = 10;
/// Toy's frames a second, whatever its clock (SYN-37.1).
pub(super) const TOY_FRAMES_A_SECOND: f64 = 40.0;
/// The frequencies a target spectrum is worked out at, up to half the clock.
const SPECTRUM_POINTS: usize = 256;
/// Klatt's level of a full source, in dB, which a level is taken relative to.
const FULL_LEVEL: f64 = 60.0;
/// Where the glottal source's spectrum starts to fall 12 dB an octave, and the radiation rises 6 dB an octave from.
const SOURCE_CORNER_HZ: f64 = 100.0;
/// Klatt's fixed fourth and fifth formants, of the cascade and of the parallel branch, whose sixth is the frame's
/// noise peak, in Hz (frequency, bandwidth).
const FIXED_UPPER: [(f64, f64); 2] = [(3300.0, 250.0), (3750.0, 200.0)];
/// The highest a resonance stands, as a share of the clock: energy above half the clock is placed at the band's top.
const HIGHEST_SHARE: f64 = 0.45;
/// The bands A2 to A6 of a frame, and its bypass AB, last.
const BYPASS: usize = 5;
/// The chips' tables' unit, 1/512.
pub(super) const TABLE_UNIT: f64 = 512.0;
/// The chip's loudest energy, which a frame's energy of 1 stands at.
pub(super) const LOUDEST_ENERGY: f64 = 114.0;
/// The share of the chip's loudest energy a line's loudest frame stands at, so that a frame whose filter makes up for
/// the chirp's fall in the upper formants peaks under the lattice's 12-bit clip rather than breaking up on every loud
/// vowel.
const HEADROOM: f64 = 0.4;
/// Where in its band a spectrum's point stands, as a share of the band: its middle.
const POINT_MIDDLE: f64 = 0.5;

/// One of Toy's frames: its loudness, a share of the chip's loudest energy, its reflection coefficients, whether it is voiced, its
/// pitch in half steps from the note, which Spoken pitch sets and Note leaves at none, and the share of it that is a
/// noisy consonant, which a move of Consonants lengthens or shortens and makes louder or softer.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub(crate) struct ToyFrame {
    pub(crate) energy: f64,
    pub(crate) coefficients: [f64; ORDER],
    pub(crate) is_voiced: bool,
    pub(crate) pitch: f64,
    pub(crate) noisy: f64,
}

/// Whether a frame is rounded to the chip's tables, as 4-bit Grain plays it, or kept as worked out, as Fine does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Rounding {
    ToTables,
    Unrounded,
}

/// What Toy's frames are worked out for: its clock in hertz, how far Size moves the formants in half steps, and its
/// rounding.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ToyFraming {
    pub clock: f64,
    pub size: f64,
    pub rounding: Rounding,
}

/// A phrase's frames as Toy's, with each frame's pitch in half steps from the note: each Toy frame the spectrum of the
/// phrase's frames it covers, their mean pitch, and the share of them that are noisy consonants.
pub(super) fn toy_frames(frames: &[Frame], pitches: &[f64], framing: ToyFraming) -> Vec<ToyFrame> {
    let covered =
        (((MILLISECONDS_A_SECOND / TOY_FRAMES_A_SECOND) / f64::from(FRAME_LENGTH)).round()
            as usize)
            .max(1);
    let mean = |chunk: &[f64]| chunk.iter().sum::<f64>() / chunk.len().max(1) as f64;
    let noisy = |chunk: &[Frame]| {
        chunk.iter().filter(|frame| frame.is_noisy).count() as f64 / chunk.len().max(1) as f64
    };
    let mut toy: Vec<ToyFrame> = frames
        .chunks(covered)
        .zip(pitches.chunks(covered))
        .map(|(chunk, pitch)| ToyFrame {
            pitch: mean(pitch),
            noisy: noisy(chunk),
            ..toy_frame(chunk, framing)
        })
        .collect();
    let loudest = toy.iter().map(|frame| frame.energy).fold(0.0, f64::max);
    for frame in &mut toy {
        frame.energy = if loudest > 0.0 { frame.energy / loudest * HEADROOM } else { 0.0 };
        if framing.rounding == Rounding::ToTables {
            *frame = rounded(*frame);
        }
    }
    toy
}

/// The target power spectrum of a few frames, split into what the voice makes and what noise makes.
struct Spectrum {
    voiced: [f64; SPECTRUM_POINTS],
    noise: [f64; SPECTRUM_POINTS],
}

fn toy_frame(frames: &[Frame], framing: ToyFraming) -> ToyFrame {
    let mut spectrum = Spectrum { voiced: [0.0; SPECTRUM_POINTS], noise: [0.0; SPECTRUM_POINTS] };
    for frame in frames {
        add_frame(&mut spectrum, frame, framing);
    }
    let voiced: f64 = spectrum.voiced.iter().sum();
    let noise: f64 = spectrum.noise.iter().sum();
    let is_voiced = voiced > noise;
    let total: Vec<f64> = spectrum.voiced.iter().zip(&spectrum.noise).map(|(a, b)| a + b).collect();
    let (coefficients, error) = reflection_coefficients(&autocorrelation(&total));
    // The recursion's gain is for an excitation of unit power: divided by the excitation's own level, every frame is
    // heard at its spectrum's level whichever excitation plays it.
    ToyFrame {
        energy: error.max(0.0).sqrt() / excitation_level(is_voiced),
        coefficients,
        is_voiced,
        ..ToyFrame::default()
    }
}

/// A level in dB as an amplitude, 1 at Klatt's full level, none at 0 dB or below.
fn amplitude(decibels: f32) -> f64 {
    if decibels <= 0.0 {
        return 0.0;
    }
    decibel_gain(f64::from(decibels) - FULL_LEVEL)
}

/// Adds a frame's spectrum: the cascade's response to the glottal source and the radiation, and to aspiration; the
/// parallel branch's response to frication.
fn add_frame(spectrum: &mut Spectrum, frame: &Frame, framing: ToyFraming) {
    let scale = OCTAVE.powf(framing.size / SEMITONES_AN_OCTAVE);
    let placed = |frequency: f64| (frequency * scale).min(HIGHEST_SHARE * framing.clock);
    let mut cascade: Vec<(f64, f64)> = frame
        .formants
        .iter()
        .map(|FormantTarget { frequency, bandwidth }| {
            (placed(f64::from(*frequency)), f64::from(*bandwidth))
        })
        .collect();
    let FormantTarget { frequency: peak, bandwidth: peak_width } = frame.noise.peak;
    let parallel_upper = FIXED_UPPER
        .into_iter()
        .chain([(f64::from(peak), f64::from(peak_width))])
        .map(|(frequency, bandwidth)| (placed(frequency), bandwidth));
    let parallel: Vec<(f64, f64)> = cascade[1..].iter().copied().chain(parallel_upper).collect();
    // A fixed upper formant above the band's top is left out of the cascade, as Klatt's synthesizer sounds fewer
    // cascade formants at a lower rate, rather than piled onto the formants under it at the top of the band.
    let highest = HIGHEST_SHARE * framing.clock;
    cascade.extend(
        FIXED_UPPER
            .iter()
            .map(|&(frequency, bandwidth)| (frequency * scale, bandwidth))
            .filter(|&(frequency, _)| frequency <= highest),
    );
    let voicing = power_of(amplitude(frame.source.voicing));
    let aspiration = power_of(amplitude(frame.source.aspiration));
    let frication = power_of(amplitude(frame.source.frication));
    let bands = frame.noise.bands.map(|band| power_of(amplitude(band)));
    for point in 0..SPECTRUM_POINTS {
        let frequency = point_frequency(point, framing.clock);
        let angle = TAU * frequency / framing.clock;
        let through_cascade: f64 = cascade
            .iter()
            .map(|&(center, width)| cascade_power(angle, center, width, framing.clock))
            .product();
        let corner = frequency / SOURCE_CORNER_HZ;
        let source = corner * corner / power_of(1.0 + corner * corner);
        // The chirp that plays a voiced frame colors it by its own spectrum, which the frame's filter makes up for.
        spectrum.voiced[point] += voicing * through_cascade * source / chirp_power_at(frequency);
        let through_parallel: f64 = parallel
            .iter()
            .zip(&bands)
            .map(|(&(center, width), band)| {
                band * parallel_power(angle, center, width, framing.clock)
            })
            .sum();
        spectrum.noise[point] +=
            aspiration * through_cascade + frication * (through_parallel + bands[BYPASS]);
    }
}

/// The frequency of a point of a spectrum, in Hz, at the middle of its band up to half the clock.
fn point_frequency(point: usize, clock: f64) -> f64 {
    (point as f64 + POINT_MIDDLE) / SPECTRUM_POINTS as f64 * clock / 2.0
}

/// An amplitude's power: its square.
fn power_of(amplitude: f64) -> f64 {
    amplitude * amplitude
}

/// A two-pole resonator's pole radius and angle at a clock.
fn poles(center: f64, width: f64, clock: f64) -> (f64, f64) {
    ((-PI * width / clock).exp(), TAU * center / clock)
}

/// The power, at an angle, of a two-pole resonator's denominator.
fn denominator_power(angle: f64, radius: f64, pole_angle: f64) -> f64 {
    let first = -2.0 * radius * pole_angle.cos();
    let second = radius * radius;
    let real = 1.0 + first * angle.cos() + second * (2.0 * angle).cos();
    let imaginary = first * angle.sin() + second * (2.0 * angle).sin();
    real * real + imaginary * imaginary
}

/// A cascade resonator's power at an angle, 1 at zero frequency, as Klatt's cascade is.
fn cascade_power(angle: f64, center: f64, width: f64, clock: f64) -> f64 {
    let (radius, pole_angle) = poles(center, width, clock);
    denominator_power(0.0, radius, pole_angle) / denominator_power(angle, radius, pole_angle)
}

/// A parallel resonator's power at an angle, 1 at its peak, as Klatt's parallel branch's amplitudes are.
fn parallel_power(angle: f64, center: f64, width: f64, clock: f64) -> f64 {
    let (radius, pole_angle) = poles(center, width, clock);
    denominator_power(pole_angle, radius, pole_angle) / denominator_power(angle, radius, pole_angle)
}

/// The autocorrelation R0 to R10 of a power spectrum given up to half the clock: its inverse cosine transform.
fn autocorrelation(spectrum: &[f64]) -> [f64; ORDER + 1] {
    let mut lags = [0.0; ORDER + 1];
    for (lag, value) in lags.iter_mut().enumerate() {
        *value = spectrum
            .iter()
            .enumerate()
            .map(|(point, power)| {
                let angle = PI * (point as f64 + POINT_MIDDLE) / spectrum.len() as f64;
                power * (angle * lag as f64).cos()
            })
            .sum::<f64>()
            / spectrum.len() as f64;
    }
    lags
}

/// The Levinson-Durbin recursion: the reflection coefficients of an autocorrelation, in the lattice's sign, and the
/// error left after the tenth, whose square root is the frame's gain; none for silence.
fn reflection_coefficients(lags: &[f64; ORDER + 1]) -> ([f64; ORDER], f64) {
    let mut coefficients = [0.0; ORDER];
    let mut predictor = [0.0; ORDER + 1];
    let mut error = lags[0];
    if error <= f64::MIN_POSITIVE {
        return (coefficients, 0.0);
    }
    for order in 1..=ORDER {
        let sum: f64 = (1..order).map(|lag| predictor[lag] * lags[order - lag]).sum();
        let reflection =
            (-(lags[order] + sum) / error).clamp(-1.0 + f64::EPSILON, 1.0 - f64::EPSILON);
        let previous = predictor;
        predictor[order] = reflection;
        for lag in 1..order {
            predictor[lag] = previous[lag] + reflection * previous[order - lag];
        }
        error *= 1.0 - reflection * reflection;
        coefficients[order - 1] = reflection;
    }
    (coefficients, error)
}

/// A frame rounded to the nearest entries of the chip's tables.
fn rounded(frame: ToyFrame) -> ToyFrame {
    let energy = nearest(&ENERGIES, frame.energy * LOUDEST_ENERGY) / LOUDEST_ENERGY;
    let mut coefficients = frame.coefficients;
    for (coefficient, table) in coefficients.iter_mut().zip(COEFFICIENTS) {
        *coefficient = nearest(table, *coefficient * TABLE_UNIT) / TABLE_UNIT;
    }
    ToyFrame { energy, coefficients, ..frame }
}

/// The entry of a table nearest a value.
fn nearest(table: &[i32], value: f64) -> f64 {
    let closest = table
        .iter()
        .min_by(|a, b| (f64::from(**a) - value).abs().total_cmp(&(f64::from(**b) - value).abs()));
    closest.map_or(0.0, |entry| f64::from(*entry))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAG_TOLERANCE: f64 = 1e-9;

    /// A one-pole spectrum's recursion gives its pole as the first coefficient, in the lattice's sign, and nothing
    /// after: R_k = a^k.
    #[test]
    fn a_one_pole_autocorrelation_gives_one_reflection_coefficient() {
        let pole = 0.8;
        let mut lags = [0.0; ORDER + 1];
        for (lag, value) in lags.iter_mut().enumerate() {
            *value = f64::powi(pole, lag as i32);
        }
        let (coefficients, error) = reflection_coefficients(&lags);
        assert!((coefficients[0] + pole).abs() < LAG_TOLERANCE);
        assert!(coefficients[1..].iter().all(|k| k.abs() < LAG_TOLERANCE));
        assert!((error - (1.0 - pole * pole)).abs() < LAG_TOLERANCE);
    }

    #[test]
    fn silence_has_no_gain() {
        let (_, error) = reflection_coefficients(&[0.0; ORDER + 1]);
        assert_eq!(error, 0.0);
    }

    #[test]
    fn rounding_lands_on_the_chips_tables() {
        let (energy, coefficient) = (0.5, 0.3);
        let frame = ToyFrame {
            energy,
            coefficients: [coefficient; ORDER],
            is_voiced: true,
            ..ToyFrame::default()
        };
        let rounded = rounded(frame);
        for (coefficient, table) in rounded.coefficients.iter().zip(COEFFICIENTS) {
            assert!(table.contains(&((coefficient * TABLE_UNIT).round() as i32)));
        }
        assert!(ENERGIES.contains(&((rounded.energy * LOUDEST_ENERGY).round() as i32)));
    }
}
