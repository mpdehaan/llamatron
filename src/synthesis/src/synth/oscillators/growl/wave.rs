// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One of Growl's oscillators: a falling ramp reset by a latch, its pitch tracking sharp at the bottom and flat at the
//! top, and its five waves made from that one ramp as the circuit's slow op-amps pass it: the saw climbing back after
//! each reset at its buffer's slew, the triangle a diode rectifier's of that saw, uneven by Uneven and dipping through
//! each climb, and three pulses of fixed width a comparator's whose edges slew, wider at high pitch and short of full
//! height where a pulse is briefer than an edge, all at one height; each oscillator's own parts, its widths, its
//! rectifier and its tracking, spread from the next one's as two circuits' are
//! (`../llamatron_designs/notes/synthesis/ENGINES_RESEARCH.md`, section 18).
// The circuit read from an open-hardware schematic (CC-BY-SA 3.0, read for its facts only) and published
// measurements of the circuit; the corrections are the program's polyBLAMP (`dsp/blep.rs`); the model and
// the implementation are our own.

use super::super::{frequency_of, A_FREQUENCY, MIDDLE_A};
use crate::dsp::blep::{wide_blamp, JUMP};
use crate::dsp::{signed_draw, CENTS_AN_OCTAVE, GOLDEN_GAMMA, HALF};

/// How long the latch takes to reset the ramp, in seconds: what makes the top of the range flat.
const RESET_SECONDS: f64 = 3e-6;
/// How long the saw's buffer takes to climb its whole swing back after a reset, and the comparator its whole swing at a
/// pulse's edge, in seconds: a 1970s op-amp's slew of about 0.3 V a microsecond over 10 V and over 26 V, which two fits
/// of published recordings, the saw's reset softened as by a 12 kHz pole and the pulses' edges by 5.5 kHz,
/// both give (3725 A).
const SAW_SLEW_SECONDS: f64 = 33e-6;
const EDGE_SLEW_SECONDS: f64 = 80e-6;
/// The current that leaks into the ramp's capacitor, in hertz of ramp: what makes the bottom of the range sharp.
const LEAK_HERTZ: f64 = 0.29;
/// How far each oscillator's own parts stand from the circuit's: its leak, its reset and its rectifier's dead zone,
/// offset and shortfall each within a fifth either way of their values, and its scale off by up to 2 cents an octave
/// either way from A 440, where each is tuned, so that with the leak's spread a unit's lowest notes stand about 10 to
/// 38 cents sharp, as the published measurements' 7 to 39 over three units (3728 A).
const PART_SPREAD: f64 = 0.2;
const MOST_SCALE_CENTS: f64 = 2.0;
/// Each pulse's width as the published measurements of three units give it: the median, the narrowest and the widest.
const SQUARE_WIDTHS: WidthRange = WidthRange { median: 0.45, least: 0.425, most: 0.495 };
const PULSE_WIDTHS: WidthRange = WidthRange { median: 0.2, least: 0.19, most: 0.21 };
const NARROW_WIDTHS: WidthRange = WidthRange { median: 0.088, least: 0.08, most: 0.09 };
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
/// The rectifier's corners, one at each edge of its dead zone.
const CORNERS: usize = 2;
/// How many points of a cycle a wave's steady level is read from.
const LEVEL_POINTS: usize = 512;

/// The five waves the wave switch offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GrowlWave {
    Triangle,
    Saw,
    Square,
    Pulse,
    Narrow,
}

/// The widths one pulse takes over many units: their median, and the narrowest and widest.
#[derive(Clone, Copy)]
struct WidthRange {
    median: f64,
    least: f64,
    most: f64,
}

impl WidthRange {
    /// One unit's width by a draw from -1 to 1: the median at none, the narrowest at -1 and the widest at 1.
    fn width(self, draw: f64) -> f64 {
        let side = if draw < 0.0 { self.median - self.least } else { self.most - self.median };
        self.median + draw * side
    }
}

/// The share of a cycle each of one oscillator's pulses is high at low pitch: the square, the pulse and the narrow
/// pulse.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GrowlWidths {
    square: f64,
    pulse: f64,
    narrow: f64,
}

impl GrowlWidths {
    /// The share of a cycle a wave is high at low pitch; none for a wave that is not a pulse.
    fn of(&self, kind: GrowlWave) -> Option<f64> {
        match kind {
            GrowlWave::Square => Some(self.square),
            GrowlWave::Pulse => Some(self.pulse),
            GrowlWave::Narrow => Some(self.narrow),
            GrowlWave::Triangle | GrowlWave::Saw => None,
        }
    }
}

/// How far one oscillator's rectifier stands from the circuit's at any Uneven: its dead zone, offset and shortfall,
/// each as a multiple of Uneven's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GrowlRectifierSpread {
    dead_zone: f64,
    offset: f64,
    shortfall: f64,
}

/// One oscillator's tracking: the current that leaks into its ramp's capacitor, in hertz of ramp; how long its latch
/// takes to reset, in seconds; how far its scale stands off, in cents an octave from A 440; and its frequency against
/// the asked one at A 440, where it is tuned exact.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GrowlTracking {
    leak_hertz: f64,
    reset_seconds: f64,
    scale_cents: f64,
    tuned: f64,
}

impl GrowlTracking {
    /// An oscillator's tracking by its leak, its reset and its scale's error.
    fn new(leak_hertz: f64, reset_seconds: f64, scale_cents: f64) -> GrowlTracking {
        let mut tracking = GrowlTracking { leak_hertz, reset_seconds, scale_cents, tuned: 1.0 };
        tracking.tuned = tracking.ratio(A_FREQUENCY);
        tracking
    }

    /// A pitch, as a MIDI number, in hertz as the oscillator plays it: its scale off by its error an octave, the leak
    /// raising a low note and the reset's time lowering a high one, tuned exact at A 440.
    #[inline]
    pub(crate) fn hertz(&self, pitch: f64) -> f64 {
        let stretch = self.scale_cents * (pitch - MIDDLE_A) / CENTS_AN_OCTAVE;
        let hertz = frequency_of(pitch + stretch);
        hertz * self.ratio(hertz) / self.tuned
    }

    /// The circuit's frequency against the asked one, at a frequency.
    #[inline]
    fn ratio(&self, hertz: f64) -> f64 {
        let leaked = hertz / (1.0 - self.leak_hertz / hertz).max(f64::EPSILON);
        1.0 / (1.0 / leaked + self.reset_seconds) / hertz
    }
}

/// One oscillator's own parts, drawn once for its instrument and its play, as no two circuits' are alike: its pulses'
/// widths, its rectifier's spread and its tracking.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GrowlOscillatorUnit {
    widths: GrowlWidths,
    spread: GrowlRectifierSpread,
    pub(crate) tracking: GrowlTracking,
}

impl GrowlOscillatorUnit {
    /// An oscillator's parts drawn from a seed of its own.
    pub(crate) fn seeded(seed: u64) -> GrowlOscillatorUnit {
        let mut state = seed.wrapping_mul(GOLDEN_GAMMA) | 1;
        let mut draw = || signed_draw(&mut state, GOLDEN_GAMMA);
        let mut spread = || 1.0 + PART_SPREAD * draw();
        let leak_hertz = LEAK_HERTZ * spread();
        let reset_seconds = RESET_SECONDS * spread();
        let spread =
            GrowlRectifierSpread { dead_zone: spread(), offset: spread(), shortfall: spread() };
        let widths = GrowlWidths {
            square: SQUARE_WIDTHS.width(draw()),
            pulse: PULSE_WIDTHS.width(draw()),
            narrow: NARROW_WIDTHS.width(draw()),
        };
        let tracking = GrowlTracking::new(leak_hertz, reset_seconds, MOST_SCALE_CENTS * draw());
        GrowlOscillatorUnit { widths, spread, tracking }
    }

    /// Its waves' shape at an Uneven from 0 to 1.
    pub(crate) fn shape(&self, uneven: f64) -> GrowlShape {
        GrowlShape { rectifier: GrowlRectifier::new(uneven, &self.spread), widths: self.widths }
    }
}

/// What shapes one oscillator's waves: its triangle's rectifier and its pulses' widths.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GrowlShape {
    rectifier: GrowlRectifier,
    widths: GrowlWidths,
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
    /// The rectifier at an Uneven from 0 to 1, as one oscillator's parts spread it.
    fn new(uneven: f64, spread: &GrowlRectifierSpread) -> GrowlRectifier {
        let uneven = uneven.clamp(0.0, 1.0);
        let dead_zone = MOST_DEAD_ZONE * uneven * spread.dead_zone;
        let mut rectifier = GrowlRectifier {
            dead_zone,
            offset: MOST_OFFSET * uneven * spread.offset,
            lower_gain: 1.0 - MOST_SHORTFALL * uneven * spread.shortfall,
            knee: LEAST_KNEE.max(dead_zone * HALF),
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

    /// How fast the triangle moves against the ramp at a ramp's value.
    #[inline]
    fn slope(&self, ramp: f64) -> f64 {
        let shifted = ramp + self.offset;
        let past = shifted.abs() - self.dead_zone;
        let rounding = HALF * (1.0 + past / (past * past + self.knee * self.knee).sqrt());
        let side = if shifted >= 0.0 { 1.0 } else { -self.lower_gain };
        self.scale * side * rounding
    }

    /// Its two corners, each the ramp's value there and how much the triangle's slope turns at it against the ramp's:
    /// the upper and the lower edge of the dead zone.
    #[inline]
    fn corners(&self) -> [(f64, f64); CORNERS] {
        [
            (self.dead_zone - self.offset, self.scale),
            (-self.dead_zone - self.offset, self.scale * self.lower_gain),
        ]
    }

    /// How much of a corner's correction a ramp moving at a slope a cycle needs at a step: none where the knee rounds
    /// the corner by itself, spanning more samples than the correction reaches.
    #[inline]
    fn sharpness(&self, slope: f64, step: f64) -> f64 {
        let knee_samples = self.knee / (slope * step).max(f64::EPSILON);
        (1.0 - knee_samples / KNEE_SAMPLES).clamp(0.0, 1.0)
    }
}

/// What a wave takes at one sample: its phase in the cycle, its step a sample, and the shares of a cycle the saw's
/// buffer takes to climb its whole swing and the comparator to swing an edge.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GrowlPhase {
    pub(crate) place: f64,
    pub(crate) step: f64,
    slew: f64,
    edge: f64,
}

impl GrowlPhase {
    /// A phase moving at a frequency in hertz at a sample rate.
    pub(crate) fn new(place: f64, hertz: f64, rate: f64) -> GrowlPhase {
        GrowlPhase {
            place,
            step: hertz / rate,
            slew: (SAW_SLEW_SECONDS * hertz).max(f64::EPSILON),
            edge: (EDGE_SLEW_SECONDS * hertz).max(f64::EPSILON),
        }
    }
}

/// The saw as its buffer passes it: falling with the core's ramp, and after each reset climbing back from the bottom
/// at the buffer's slew until it meets the ramp falling again.
#[derive(Clone, Copy, Debug)]
struct SlewedRamp {
    /// How fast it climbs, a cycle, and the share of the cycle the climb lasts.
    rise: f64,
    climb: f64,
}

impl SlewedRamp {
    /// The ramp at a slew's share of a cycle: the climb, -1 + rise p, meets the fall, 1 - 2p, at p = 2 / (rise + 2).
    #[inline]
    fn new(slew: f64) -> SlewedRamp {
        let rise = JUMP / slew;
        SlewedRamp { rise, climb: JUMP / (rise + RAMP_SLOPE) }
    }

    /// Its value at a place in the cycle, from -1 to 1.
    #[inline]
    fn at(&self, place: f64) -> f64 {
        if place < self.climb {
            self.rise * place - 1.0
        } else {
            1.0 - RAMP_SLOPE * place
        }
    }

    /// Its top, where the climb meets the fall.
    #[inline]
    fn top(&self) -> f64 {
        1.0 - RAMP_SLOPE * self.climb
    }

    /// How far its slope turns, a cycle, at either end of the climb.
    #[inline]
    fn turn(&self) -> f64 {
        self.rise + RAMP_SLOPE
    }
}

/// How far a place stands past a corner, within one cycle.
#[inline]
fn past_corner(place: f64, corner: f64) -> f64 {
    (place - corner).rem_euclid(1.0)
}

/// A wave at a phase, from -1 to 1 at the saw's height, in an oscillator's shape.
#[inline]
pub(crate) fn wave(kind: GrowlWave, phase: GrowlPhase, shape: &GrowlShape) -> f64 {
    let ramp = SlewedRamp::new(phase.slew);
    match kind {
        GrowlWave::Saw => saw(phase, &ramp),
        GrowlWave::Triangle => triangle(phase, &ramp, &shape.rectifier),
        GrowlWave::Square | GrowlWave::Pulse | GrowlWave::Narrow => {
            // The ramp climbs back through the reset, half of which it spends past the comparator's level.
            let width = (shape.widths.of(kind).unwrap_or(HALF) + HALF * ramp.climb).min(HALF);
            pulse(phase, width)
        }
    }
}

/// A wave's steady level at a pitch: its average over a cycle, to which its coupling capacitor is charged.
pub(crate) fn steady_level(kind: GrowlWave, phase: GrowlPhase, shape: &GrowlShape) -> f64 {
    let at = |point: usize| {
        let place = point as f64 / LEVEL_POINTS as f64;
        wave(kind, GrowlPhase { place, step: 0.0, ..phase }, shape)
    };
    (0..LEVEL_POINTS).map(at).sum::<f64>() / LEVEL_POINTS as f64
}

/// The saw: the buffered ramp, its climb's two corners band-limited.
#[inline]
fn saw(phase: GrowlPhase, ramp: &SlewedRamp) -> f64 {
    let GrowlPhase { place, step, .. } = phase;
    let turn = ramp.turn();
    ramp.at(place) + wide_blamp(place, step, turn)
        - wide_blamp(past_corner(place, ramp.climb), step, turn)
}

/// A pulse high for a share of the cycle, each edge slewing at the comparator's rate and band-limited at its two
/// corners, stopping short of full height where it is high for less time than an edge takes.
#[inline]
fn pulse(phase: GrowlPhase, width: f64) -> f64 {
    let GrowlPhase { place, step, edge, .. } = phase;
    let slope = JUMP / edge;
    let climb = width.min(edge);
    let top = slope * climb - 1.0;
    let naive = if place < climb {
        slope * place - 1.0
    } else if place < width {
        top
    } else if place < width + climb {
        top - slope * (place - width)
    } else {
        -1.0
    };
    let corner = |at: f64| wide_blamp(past_corner(place, at), step, slope);
    naive + corner(0.0) - corner(climb) - corner(width) + corner(width + climb)
}

/// The triangle: the buffered ramp rectified, so that it dips to its bottom and back through each climb; the climb's
/// two corners carried through the rectifier's slope, and its own two corners where the climb and the fall meet them,
/// each band-limited.
#[inline]
fn triangle(phase: GrowlPhase, ramp: &SlewedRamp, rectifier: &GrowlRectifier) -> f64 {
    let GrowlPhase { place, step, .. } = phase;
    let turn = ramp.turn();
    let mut value = rectifier.at(ramp.at(place));
    value += wide_blamp(place, step, rectifier.slope(-1.0) * turn);
    value -= wide_blamp(past_corner(place, ramp.climb), step, rectifier.slope(ramp.top()) * turn);
    for (corner, bend) in rectifier.corners() {
        if corner >= ramp.top() {
            continue;
        }
        let on_climb = (corner + 1.0) / ramp.rise;
        let on_fall = (1.0 - corner) / RAMP_SLOPE;
        let climbing = rectifier.sharpness(ramp.rise, step) * bend * ramp.rise;
        let falling = rectifier.sharpness(RAMP_SLOPE, step) * bend * RAMP_SLOPE;
        value += wide_blamp(past_corner(place, on_climb), step, climbing);
        value += wide_blamp(past_corner(place, on_fall), step, falling);
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::spectrum::harmonic_decibels;
    use crate::dsp::testing::{RATE, SECOND};

    /// The circuit's own parts, with no spread: every oscillator's median.
    const UNSPREAD: GrowlRectifierSpread =
        GrowlRectifierSpread { dead_zone: 1.0, offset: 1.0, shortfall: 1.0 };
    const MEDIAN_WIDTHS: GrowlWidths = GrowlWidths {
        square: SQUARE_WIDTHS.median,
        pulse: PULSE_WIDTHS.median,
        narrow: NARROW_WIDTHS.median,
    };

    /// The circuit's waves at an Uneven, with no spread.
    fn unspread_shape(uneven: f64) -> GrowlShape {
        GrowlShape { rectifier: GrowlRectifier::new(uneven, &UNSPREAD), widths: MEDIAN_WIDTHS }
    }

    /// A wave played for a second at a pitch, its phase moving as the circuit's does.
    fn played(kind: GrowlWave, hertz: f64, uneven: f64) -> Vec<f32> {
        let shape = unspread_shape(uneven);
        let mut place = 0.0;
        (0..SECOND)
            .map(|_| {
                let out = wave(kind, GrowlPhase::new(place, hertz, RATE), &shape);
                place = (place + hertz / RATE).fract();
                out as f32
            })
            .collect()
    }

    /// The average of a second of samples.
    fn mean(samples: &[f32]) -> f64 {
        samples.iter().map(|sample| f64::from(*sample)).sum::<f64>() / samples.len() as f64
    }

    /// The notes the tracking is read at, F0 at 22 Hz and E8 at 5.3 kHz, as MIDI numbers.
    const LOWEST_NOTE: f64 = 17.0;
    const HIGHEST_NOTE: f64 = 112.0;

    /// How far an oscillator plays a note off its equal-tempered frequency, in cents.
    fn cents_off(tracking: &GrowlTracking, pitch: f64) -> f64 {
        CENTS_AN_OCTAVE * (tracking.hertz(pitch) / frequency_of(pitch)).log2()
    }

    /// The tracking as the research measured it: sharp at the bottom, flat at the top, exact at 440 Hz.
    #[test]
    fn a_growl_oscillator_tracks_sharp_low_and_flat_high() {
        let tracking = GrowlTracking::new(LEAK_HERTZ, RESET_SECONDS, 0.0);
        let (sharp_low, sharp_high, flat_low, flat_high, exact) = (20.0, 28.0, -32.0, -22.0, 1e-9);
        let (lowest, highest) =
            (cents_off(&tracking, LOWEST_NOTE), cents_off(&tracking, HIGHEST_NOTE));
        assert!((sharp_low..sharp_high).contains(&lowest), "{lowest:.1} ct");
        assert!(cents_off(&tracking, MIDDLE_A).abs() < exact);
        assert!((flat_low..flat_high).contains(&highest), "{highest:.1} ct");
    }

    /// How many units' draws are read.
    const UNITS: u64 = 1000;

    /// Every unit's parts stand within the circuit's spread: each pulse's width within the three measured units'
    /// range, its lowest note 9 to 39 cents sharp, its highest 13 to 43 cents flat, and every unit exact at A 440;
    /// and the draws reach across the range, not one point of it.
    #[test]
    fn every_growl_units_parts_stand_within_the_circuits_spread() {
        let (sharp_low, sharp_high, flat_low, flat_high, exact) = (9.0, 39.0, -43.0, -13.0, 1e-9);
        let units: Vec<GrowlOscillatorUnit> = (0..UNITS).map(GrowlOscillatorUnit::seeded).collect();
        let ranges = [
            (SQUARE_WIDTHS, GrowlWave::Square),
            (PULSE_WIDTHS, GrowlWave::Pulse),
            (NARROW_WIDTHS, GrowlWave::Narrow),
        ];
        for (range, kind) in ranges {
            let widths: Vec<f64> = units.iter().filter_map(|unit| unit.widths.of(kind)).collect();
            let (least, most) = widths.iter().fold((f64::MAX, f64::MIN), |(least, most), width| {
                (least.min(*width), most.max(*width))
            });
            assert!(least >= range.least && most <= range.most, "{kind:?}: {least} to {most}");
            let reach = HALF * (range.most - range.least);
            assert!(most - least > reach, "{kind:?}: {least} to {most}");
        }
        for unit in &units {
            let (lowest, highest) =
                (cents_off(&unit.tracking, LOWEST_NOTE), cents_off(&unit.tracking, HIGHEST_NOTE));
            assert!((sharp_low..sharp_high).contains(&lowest), "{lowest:.1} ct");
            assert!((flat_low..flat_high).contains(&highest), "{highest:.1} ct");
            assert!(cents_off(&unit.tracking, MIDDLE_A).abs() < exact);
        }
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

    /// The pulses widen at high pitch, the buffer's climb counted half as high: the Narrow pulse's mean rises from
    /// 220 Hz to 1 kHz, where its edges still reach full height.
    #[test]
    fn the_narrow_pulse_widens_at_high_pitch() {
        let (low, high, wider) = (220.0, 1000.0, 0.003);
        let width = |hertz: f64| HALF * (mean(&played(GrowlWave::Narrow, hertz, 0.0)) + 1.0);
        assert!(width(high) - width(low) > wider, "{:.4} against {:.4}", width(high), width(low));
    }

    /// Each wave's steady level, to which its coupling is charged at a note's start, is its average as it plays: within
    /// a hundredth, at a low note and a high one, at no Uneven and at full.
    #[test]
    fn each_waves_steady_level_is_its_average() {
        let (within, notes, unevens) = (0.01, [110.0, 2000.0], [0.0, 1.0]);
        let waves = [
            GrowlWave::Triangle,
            GrowlWave::Saw,
            GrowlWave::Square,
            GrowlWave::Pulse,
            GrowlWave::Narrow,
        ];
        let cases = waves.into_iter().flat_map(|kind| {
            notes.into_iter().flat_map(move |hertz| unevens.map(|uneven| (kind, hertz, uneven)))
        });
        for (kind, hertz, uneven) in cases {
            let shape = unspread_shape(uneven);
            let level = steady_level(kind, GrowlPhase::new(0.0, hertz, RATE), &shape);
            let heard = mean(&played(kind, hertz, uneven));
            assert!(
                (level - heard).abs() < within,
                "{kind:?} at {hertz} Hz: {level} against {heard}"
            );
        }
    }
}
