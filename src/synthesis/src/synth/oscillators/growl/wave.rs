// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One of Growl's oscillators: a falling ramp reset by a latch, its pitch tracking sharp at the bottom and flat at the
//! top, and its five waves made from that one ramp, as the circuit makes them: the saw itself, the triangle a diode
//! rectifier's, uneven by Uneven and dipping at every reset, and three pulses of fixed width a comparator's, wider at
//! high pitch, all at one height (`.claude/notes/synthesis/ENGINES_RESEARCH.md`, section 18).
// The circuit read from an open-hardware clone's schematic (CC-BY-SA 3.0, read for its facts only) and published
// measurements of three original units; the corrections are the program's polyBLEP and polyBLAMP (`dsp/blep.rs`); the
// model and the implementation are our own.

use crate::dsp::blep::{wide_blamp, wide_blep, JUMP};
use crate::dsp::HALF;

/// How long the latch takes to reset the ramp, in seconds: what makes the top of the range flat and the pulses wider
/// up high, and how long the triangle's dip at each reset lasts.
const RESET_SECONDS: f64 = 3e-6;
/// The current that leaks into the ramp's capacitor, in hertz of ramp: what makes the bottom of the range sharp.
const LEAK_HERTZ: f64 = 0.29;
/// The pitch the circuit is tuned at, in hertz, where the tracking is exact.
const TUNED_HERTZ: f64 = 440.0;
/// Where the triangle's knee rounds its corners with Uneven at none, as a share of the ramp's half swing: a diode's
/// softness on a large swing.
const LEAST_KNEE: f64 = 0.03;
/// At full Uneven: the rectifier's dead zone, the ramp's offset at it, and how far the lower half's gain falls short,
/// each as a share of the ramp's half swing (`ENGINES_RESEARCH.md` 18, the triangle's table).
const MOST_DEAD_ZONE: f64 = 0.4;
const MOST_OFFSET: f64 = 0.13;
const MOST_SHORTFALL: f64 = 0.4;
/// How many samples the knee must span to round a corner by itself, past which a corner needs no correction.
const KNEE_SAMPLES: f64 = 2.0;
/// A ramp's slope against its phase, its half swing of one crossed in half a cycle.
const RAMP_SLOPE: f64 = 2.0;

/// The share of a cycle each pulse is high at low pitch, as the measured units' medians: the square, the pulse and the
/// narrow pulse.
const SQUARE_WIDTH: f64 = 0.45;
const PULSE_WIDTH: f64 = 0.2;
const NARROW_WIDTH: f64 = 0.088;

/// The five waves the wave switch offers, each a pulse's width where it is one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GrowlWave {
    Triangle,
    Saw,
    Square,
    Pulse,
    Narrow,
}

impl GrowlWave {
    /// The share of a cycle a pulse is high at low pitch; none for a wave that is not a pulse.
    fn width(self) -> Option<f64> {
        match self {
            GrowlWave::Square => Some(SQUARE_WIDTH),
            GrowlWave::Pulse => Some(PULSE_WIDTH),
            GrowlWave::Narrow => Some(NARROW_WIDTH),
            GrowlWave::Triangle | GrowlWave::Saw => None,
        }
    }
}

/// A pitch in hertz as the circuit plays it: the leak raising a low note, the reset's time lowering a high one, tuned
/// exact at 440 Hz.
pub(crate) fn tracked_hertz(hertz: f64) -> f64 {
    hertz * tracking(hertz) / tracking(TUNED_HERTZ)
}

/// The circuit's frequency against the asked one, at a frequency.
fn tracking(hertz: f64) -> f64 {
    let leaked = hertz / (1.0 - LEAK_HERTZ / hertz).max(f64::EPSILON);
    1.0 / (1.0 / leaked + RESET_SECONDS) / hertz
}

/// The triangle's rectifier as Uneven bends it: its dead zone, the ramp's offset at it, its lower half's gain and its
/// knee, and what makes its output span the saw's height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GrowlRectifier {
    dead_zone: f64,
    offset: f64,
    lower_gain: f64,
    knee: f64,
    lowest: f64,
    scale: f64,
}

impl GrowlRectifier {
    /// The rectifier at an Uneven from 0 to 1.
    pub(crate) fn new(uneven: f64) -> GrowlRectifier {
        let uneven = uneven.clamp(0.0, 1.0);
        let mut rectifier = GrowlRectifier {
            dead_zone: MOST_DEAD_ZONE * uneven,
            offset: MOST_OFFSET * uneven,
            lower_gain: 1.0 - MOST_SHORTFALL * uneven,
            knee: LEAST_KNEE.max(MOST_DEAD_ZONE * uneven * HALF),
            lowest: 0.0,
            scale: 1.0,
        };
        let ends = [rectifier.raw(1.0), rectifier.raw(-1.0)];
        let (lowest, highest) = (rectifier.raw(-rectifier.offset), ends[0].max(ends[1]));
        rectifier.lowest = lowest;
        rectifier.scale = JUMP / (highest - lowest);
        rectifier
    }

    /// The rectified ramp at a ramp's value, before it is set to the saw's height.
    #[inline]
    fn raw(&self, ramp: f64) -> f64 {
        let shifted = ramp + self.offset;
        let past = shifted.abs() - self.dead_zone;
        let rounded = HALF * (past + (past * past + self.knee * self.knee).sqrt());
        if shifted >= 0.0 {
            rounded
        } else {
            self.lower_gain * rounded
        }
    }

    /// The triangle at a ramp's value, from -1 to 1.
    #[inline]
    fn at(&self, ramp: f64) -> f64 {
        (self.raw(ramp) - self.lowest) * self.scale - 1.0
    }
}

/// What a wave takes at one sample: its phase in the cycle, its step a sample, and the share of a cycle the reset takes.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GrowlPhase {
    pub(crate) place: f64,
    pub(crate) step: f64,
    pub(crate) reset: f64,
}

impl GrowlPhase {
    /// A phase moving at a frequency in hertz at a sample rate.
    pub(crate) fn new(place: f64, hertz: f64, rate: f64) -> GrowlPhase {
        GrowlPhase { place, step: hertz / rate, reset: RESET_SECONDS * hertz }
    }
}

/// A wave at a phase, from -1 to 1 at the saw's height, its triangle by a rectifier.
#[inline]
pub(crate) fn wave(kind: GrowlWave, phase: GrowlPhase, rectifier: &GrowlRectifier) -> f64 {
    let GrowlPhase { place, step, reset } = phase;
    match kind {
        GrowlWave::Saw => 1.0 - JUMP * place + wide_blep(place, step),
        GrowlWave::Triangle => triangle(phase, rectifier),
        GrowlWave::Square | GrowlWave::Pulse | GrowlWave::Narrow => {
            // The ramp rises back through the reset, half of which it spends past the comparator's level.
            let width = kind.width().unwrap_or(HALF) + HALF * reset;
            let level = if place < width { 1.0 } else { -1.0 };
            level + wide_blep(place, step) - wide_blep((place - width).rem_euclid(1.0), step)
        }
    }
}

/// The triangle: the falling ramp rectified, its step at the reset and its corners band-limited, and the dip the reset
/// sweeps through it, a pulse a fraction of a sample wide whose area alone is heard.
#[inline]
fn triangle(phase: GrowlPhase, rectifier: &GrowlRectifier) -> f64 {
    let GrowlPhase { place, step, reset } = phase;
    let ramp = 1.0 - JUMP * place;
    let (top, bottom) = (rectifier.at(1.0), rectifier.at(-1.0));
    let jump = top - bottom;
    let mut value = rectifier.at(ramp) + HALF * jump * wide_blep(place, step);
    // The knee rounds a corner by itself where it spans more samples than the correction's reach.
    let knee_samples = rectifier.knee / (RAMP_SLOPE * step.max(f64::EPSILON));
    let sharpness = (1.0 - knee_samples / KNEE_SAMPLES).clamp(0.0, 1.0);
    if sharpness > 0.0 {
        let scale = rectifier.scale * RAMP_SLOPE;
        let corner = |at: f64| (place - (1.0 - at) / JUMP).rem_euclid(1.0);
        let upper = rectifier.dead_zone - rectifier.offset;
        let lower = -rectifier.dead_zone - rectifier.offset;
        value += sharpness * wide_blamp(corner(upper), step, scale);
        value += sharpness * wide_blamp(corner(lower), step, scale * rectifier.lower_gain);
    }
    // The dip falls to the bottom and climbs back within the reset, as much as a pulse of its depth half as long.
    let (dip, width) = (top + 1.0, HALF * reset);
    let inside = if place < width { 1.0 } else { 0.0 };
    let edges = wide_blep(place, step) - wide_blep((place - width).rem_euclid(1.0), step);
    value - dip * (inside + HALF * edges)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::spectrum::harmonic_decibels;
    use crate::dsp::testing::{RATE, SECOND};
    use crate::dsp::CENTS_AN_OCTAVE;

    /// A wave played for a second at a pitch, its phase moving as the circuit's does.
    fn played(kind: GrowlWave, hertz: f64, uneven: f64) -> Vec<f32> {
        let rectifier = GrowlRectifier::new(uneven);
        let mut place = 0.0;
        (0..SECOND)
            .map(|_| {
                let out = wave(kind, GrowlPhase::new(place, hertz, RATE), &rectifier);
                place = (place + hertz / RATE).fract();
                out as f32
            })
            .collect()
    }

    /// The tracking as the research measured it: sharp at the bottom, flat at the top, exact at 440 Hz.
    #[test]
    fn a_growl_oscillator_tracks_sharp_low_and_flat_high() {
        let cents = |hertz: f64| CENTS_AN_OCTAVE * (tracked_hertz(hertz) / hertz).log2();
        let (lowest, tuned, highest) = (22.0, TUNED_HERTZ, 5274.0);
        let (sharp_low, sharp_high, flat_low, flat_high, exact) = (20.0, 28.0, -32.0, -22.0, 1e-9);
        assert!((sharp_low..sharp_high).contains(&cents(lowest)), "{:.1} ct", cents(lowest));
        assert!(cents(tuned).abs() < exact);
        assert!((flat_low..flat_high).contains(&cents(highest)), "{:.1} ct", cents(highest));
    }

    /// Uneven bends the triangle: at none its second harmonic stays under -35 dB, at 30% it nears -20 dB.
    #[test]
    fn uneven_gives_the_triangle_its_second_harmonic() {
        let (note, second, clean, heard) = (220, 2, -33.0, -26.0);
        let at = |uneven: f64| {
            harmonic_decibels(
                &played(GrowlWave::Triangle, note as f64, uneven),
                SECOND,
                note,
                second,
            )
        };
        let starting_uneven = 0.3;
        let (matched, starting) = (at(0.0), at(starting_uneven));
        assert!(matched < clean, "at none: {matched:.1} dB");
        assert!(starting > heard, "at 30%: {starting:.1} dB");
    }

    /// Uneven moves nothing but the triangle: every other wave is the same sample for sample at none and at full.
    #[test]
    fn uneven_changes_only_the_triangle() {
        let hertz = 220.0;
        for kind in [GrowlWave::Saw, GrowlWave::Square, GrowlWave::Pulse, GrowlWave::Narrow] {
            assert_eq!(played(kind, hertz, 0.0), played(kind, hertz, 1.0), "{kind:?}");
        }
    }

    /// The Square is no true square: its second harmonic stands about 16 dB down.
    #[test]
    fn the_square_carries_a_second_harmonic() {
        let (note, second, expected, within) = (110, 2, -16.0, 2.0);
        let out = played(GrowlWave::Square, note as f64, 0.0);
        let found = harmonic_decibels(&out, SECOND, note, second);
        assert!((found - expected).abs() < within, "{found:.1} dB");
    }

    /// The pulses widen at high pitch, the reset's time counted as high: the Narrow pulse's mean rises with pitch.
    #[test]
    fn the_narrow_pulse_widens_at_high_pitch() {
        let mean = |hertz: f64| {
            let out = played(GrowlWave::Narrow, hertz, 0.0);
            out.iter().map(|sample| f64::from(*sample)).sum::<f64>() / out.len() as f64
        };
        let (low, high, wider) = (220.0, 3520.0, 0.003);
        let width = |hertz: f64| HALF * (mean(hertz) + 1.0);
        assert!(width(high) - width(low) > wider, "{:.4} against {:.4}", width(high), width(low));
    }
}
