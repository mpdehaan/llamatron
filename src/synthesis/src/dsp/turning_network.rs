// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A network of sixteen long delay lines for a space far larger than a room, every junction lossless
//! (`../llamatron_designs/notes/synthesis/EFFECTS_RESEARCH.md`, 7.10): each line an all-pass in its normalized, rotating form and a
//! delay, eight of them read at a wandering place through an all-pass interpolator; the lines mixed by a Hadamard
//! matrix and then turned in eight pairs by wandering angles. Each line loses by its own decay gain, its highs by a
//! one-pole low-pass and its lows by a shelf, all worked out from its length (Jot and Chaigne, "Digital delay networks
//! for designing artificial reverberators", AES 1991). Holding glides every loss to none, stops the reads' wander and
//! closes the shimmer, so that the network keeps its sound for good while the pairs go on turning. A share of four
//! lines' sound may be replaced by a pitch-shifted copy of itself (shimmer), which moves energy and adds none.
//!
//! Nothing in it can grow: rotations, gains of at most one, filters that only cut, and a guard curve that is never
//! larger than what it takes. What remains, a moving read's small exchange of energy and a shifter's, is held by a
//! governor that, above a ceiling, closes the shimmer and then trims every gain, and only ever cuts. A sum that is not
//! finite starts the network again from rest.

use std::f64::consts::{LN_10, PI};

use super::delay_line::{DelayLine, ReadPoint, MOSTLY_LEFT};
use super::energy_tail::{EnergyAllpass, EnergyDelay, EnergyLine, EnergyNetwork, EnergySteps};
use super::pitch_shifter::PitchShifter;
use super::response::{fall_seconds, one_pole_low, LoopTrip, UNCHANGED};
use super::smoother::{GlidingValue, ALL_LEFT, SETTLED};
use super::wander::Wander;
use super::{flushed, Random, GOLDEN_GAMMA, HALF};

/// How many lines, how many pairs turn, and how many lines are read at a wandering place.
pub(crate) const LINES: usize = 16;
const PAIRS: usize = LINES / 2;
/// The shortest and longest line at full size, in seconds, spaced evenly in their logarithm.
const SHORTEST_SECONDS: f64 = 0.131;
const LONGEST_SECONDS: f64 = 0.409;
/// The largest size, by which every line's room is built.
pub(crate) const FULL_SIZE: f64 = 1.0;
/// Each line's all-pass, as a share of its delay, and its coefficient: about this much gives a soft, slowly building
/// attack (reverb.md 1.1).
const ALLPASS_SHARE: f64 = 0.22;
const ALLPASS_COEFFICIENT: f64 = 0.55;
/// The lines read at a wandering place, half of them on each side.
const MOVING: [bool; LINES] = [
    false, true, true, false, false, true, true, false, false, true, true, false, false, true,
    true, false,
];
/// The lines whose sound the shimmer shifts, two on each side.
const SHIFTED: [usize; 4] = [3, 6, 9, 12];
/// Where each line is heard from inside it, as a share of its delay, besides its end.
const INSIDE_SHARES: [f64; LINES] =
    [0.07, 0.19, 0.12, 0.24, 0.09, 0.16, 0.21, 0.11, 0.25, 0.08, 0.14, 0.2, 0.1, 0.23, 0.17, 0.13];
/// The signs each line is heard with on the left and the right: alike on eight lines and opposite on eight, so that
/// the sides are apart and their sum keeps half the lines whole.
const LEFT_SIGNS: [f64; LINES] =
    [1.0, -1.0, 1.0, 1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, -1.0, 1.0, -1.0, -1.0, 1.0, -1.0];
const RIGHT_SIGNS: [f64; LINES] =
    [1.0, 1.0, -1.0, 1.0, 1.0, -1.0, -1.0, 1.0, -1.0, 1.0, 1.0, -1.0, -1.0, 1.0, 1.0, -1.0];
/// What the Hadamard matrix of sixteen is scaled by, one over the root of sixteen, so that it is orthogonal.
const HADAMARD_SCALE: f64 = 0.25;
/// What the sound is fed into each line by: half the lines take each side.
const FEED: f64 = 0.25;
/// How many samples apart the gains, the angles and the reads' targets are worked out, the values between ramped.
const CONTROL: usize = 32;
/// How much longer the right side's grains are than the left's, as a share.
const GRAIN_SPREAD: f64 = 0.07;
/// How far a turning pair's angle wanders either way, in radians, and how far its own pace and each read's lies from
/// the set pace, as a share either way.
const TURN_RADIANS: f64 = PI / 2.0;
const PACE_SPREAD: f64 = 0.3;
/// How long holding and letting go take to glide, in seconds.
const HOLD_SECONDS: f64 = 0.05;
/// A reverb time is how long a sound takes to fall 60 dB: each line's gain is ten to the minus three of its delay over
/// the decay. The lows' decay against the middle's, and where they begin.
const DECAY_EXPONENT: f64 = -3.0;
const LOW_DECAY_RATIO: f64 = 0.8;
const LOW_HERTZ: f64 = 200.0;
/// The governor's ceiling, a line's mean square, which an ordinary tail stays far under; how far it cuts at each of its
/// steps while over it, and how slowly it gives back once well under it.
const CEILING: f64 = 4.0;
const UNDER_CEILING: f64 = 0.5;
const TRIM_STEP: f64 = 0.98;
const SHIMMER_STEP: f64 = 0.05;
const RECOVERY: f64 = 0.002;
/// The guard: exactly straight up to this level, then bending toward twice it.
const GUARD_LEVEL: f64 = 8.0;
/// Seeds: what separates each line's wander from the next, and the pairs' from the reads'.
const PAIR_SEEDS: u64 = 0x5EED_0F0A_1F00;
const READ_SEEDS: u64 = 0x5EED_0F4E_AD00;
const SHIFT_SEEDS: u64 = 0x5EED_0F51_F700;
/// The lines take the sides in turn, even lines the left and odd the right; the first prime.
const SIDES: usize = 2;
const FIRST_PRIME: usize = 2;

/// What the network is built from: its size, its decay, how much sooner the highs die, how far and fast it moves, and
/// the shimmer's share and its pitch shift, at a sample rate.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NetworkTuning {
    /// Every length's scale, from about a twentieth to one.
    pub(crate) size: f64,
    pub(crate) decay_seconds: f64,
    /// The highs' decay against the middle's, from a little over none to one.
    pub(crate) high_decay_ratio: f64,
    /// How far the wandering reads move, in seconds, and how quickly they and the pairs wander, in hertz.
    pub(crate) motion_seconds: f64,
    pub(crate) pace_hertz: f64,
    /// How much of the shifted lines' sound is replaced by its shifted copy, from 0 to 1, and the shift as ratios in
    /// series, each from a half to two.
    pub(crate) shimmer: f64,
    pub(crate) shift_ratios: Vec<f64>,
    /// The shifted copy's low-pass, which darkens each pass.
    pub(crate) shimmer_tone_hertz: f64,
    /// How long the shifter's grains are, the right side's a little longer than the left's.
    pub(crate) grain_seconds: f64,
}

/// An all-pass in its normalized form: what it takes and what it holds turned by one angle, whose sine is its
/// coefficient, so that it keeps every sample's energy (Gray and Markel's normalized lattice).
/// Its line is as long as the longest delay it may be given, so that an edit of its length reads on from the old one's.
pub(crate) struct RotatingAllpass {
    line: DelayLine,
    length: usize,
    read: ReadPoint,
    sine: f64,
    cosine: f64,
}

impl RotatingAllpass {
    /// An all-pass of a length in samples, in a line as long as the longest it may be given, and a coefficient under
    /// one.
    pub(crate) fn new(length: usize, longest: usize, coefficient: f64) -> RotatingAllpass {
        let length = length.max(1);
        RotatingAllpass {
            line: DelayLine::new(longest.max(length)),
            length,
            read: ReadPoint::new(length - 1),
            sine: coefficient,
            cosine: (1.0 - coefficient * coefficient).sqrt(),
        }
    }

    pub(crate) fn reset(&mut self) {
        self.line.reset();
    }

    /// Go on from what the all-pass an edit replaces holds, its read fading from the old length to its own as the
    /// edit's move, as much as is left of the old one's, runs out.
    pub(crate) fn carry(&mut self, from: &mut RotatingAllpass, left: f64) {
        self.line.carry(&mut from.line);
        self.read.glide_from(from.read, left);
    }

    /// One sample, with an edit's move left as given.
    #[inline]
    pub(crate) fn process(&mut self, input: f64, edit_left: f64) -> f64 {
        let held = self.read.at(&self.line, 0, edit_left);
        self.line.push(self.cosine * input + self.sine * held);
        self.cosine * held - self.sine * input
    }
}

/// A read at a wandering place, through a first-order all-pass interpolator, whose loss is none at any still place
/// (Laakso, Välimäki, Karjalainen and Laine, "Splitting the unit delay", 1996).
struct MovingRead {
    wander: Wander,
    now: InterpolatedRead,
    /// The read at the length an edit replaced, faded out as the edit's move runs out, so that a new length is not
    /// swept to through every length between.
    old: Option<InterpolatedRead>,
}

/// A read through the all-pass interpolator back from a line's end: the line's length it reads by, how far back it
/// reads now, in samples, how far each sample moves it toward the next control step's place, and what it last gave.
#[derive(Clone, Copy)]
struct InterpolatedRead {
    length: usize,
    place: f64,
    step: f64,
    last: f64,
}

/// One line: its all-pass, its delay as long as the line's longest, its length, its end and where it is heard from
/// inside, each read fading from where an edit found it, its read, and its losses.
struct NetworkLine {
    allpass: RotatingAllpass,
    delay: DelayLine,
    length: usize,
    end: ReadPoint,
    inside: ReadPoint,
    inside_length: usize,
    read: Option<MovingRead>,
    /// Its whole decay's exponent, the natural logarithm of its gain at the set decay, gliding from the one an edit
    /// replaced.
    exponent: GlidingValue,
    gain: f64,
    damping_pole: f64,
    low_cut: f64,
    damped: f64,
    low: f64,
}

/// One turning pair: its wander and its angle's cosine and sine, now and each sample's ramp.
struct TurningPair {
    wander: Wander,
    cosine: f64,
    sine: f64,
    cosine_step: f64,
    sine_step: f64,
}

/// A line's shifter, its ratios in series.
struct ShiftedLine {
    shifters: Vec<PitchShifter>,
}

pub(crate) struct TurningNetwork {
    lines: [NetworkLine; LINES],
    pairs: [TurningPair; PAIRS],
    shifted: Vec<ShiftedLine>,
    tuning: NetworkTuning,
    rate: f64,
    low_share: f64,
    /// How far the reads move at most, in samples, and the shimmer's share as set, each gliding from where an edit
    /// found it, a control step at a time, as much of the edit's move left as `edit_left` says: what the sound's own
    /// edit share gave at the last control step.
    depth: GlidingValue,
    shimmer_set: GlidingValue,
    edit_left: f64,
    /// How far it holds, from 0 to 1, and where it glides to.
    hold: f64,
    hold_target: f64,
    /// The governor's trims, of every gain and of the shimmer.
    trim: f64,
    shimmer_trim: f64,
    /// The shimmer's share now, and each sample's ramp to the next control step's.
    shimmer: f64,
    shimmer_step: f64,
    countdown: usize,
    energy: f64,
}

impl TurningNetwork {
    /// A network of a tuning, every line as long as its line at full size, so that an edit of its size reads on from
    /// the old one's sound.
    pub(crate) fn new(tuning: NetworkTuning, rate: f64) -> TurningNetwork {
        let lengths = line_lengths(tuning.size, rate);
        let longest = line_lengths(FULL_SIZE, rate);
        let depth = tuning.motion_seconds * rate;
        let exponent = exponent_of(tuning.decay_seconds, rate);
        let lines = std::array::from_fn(|index| {
            let length = LineLength { length: lengths[index], longest: longest[index] };
            NetworkLine::new(length, index, depth, exponent)
        });
        let pairs = std::array::from_fn(|index| TurningPair::new(index as u64, &tuning, rate));
        let shifted = SHIFTED
            .iter()
            .enumerate()
            .map(|(place, _)| ShiftedLine::new(&tuning, place, rate))
            .collect();
        let low_share = 1.0 - (-std::f64::consts::TAU * LOW_HERTZ / rate).exp();
        let mut network = TurningNetwork {
            lines,
            pairs,
            shifted,
            shimmer_set: GlidingValue::new(tuning.shimmer),
            tuning,
            rate,
            low_share,
            depth: GlidingValue::new(depth),
            edit_left: SETTLED,
            hold: 0.0,
            hold_target: 0.0,
            trim: 1.0,
            shimmer_trim: 1.0,
            shimmer: 0.0,
            shimmer_step: 0.0,
            countdown: 0,
            energy: 0.0,
        };
        network.seed(0);
        network.settle();
        network
    }

    /// How long after a click a frequency of it is 60 dB under its loudest, in seconds, round the lines as their losses
    /// now are and with no shimmer moving it: the click's energy followed for the first few trips round the lines, and
    /// from there, where more is left, the fall of a steady sine.
    pub(crate) fn tail_seconds(&self, hertz: f64) -> f64 {
        let shortest = self.lines.iter().map(|line| line.allpass.length).min().unwrap_or(1);
        let steps = EnergySteps::new(shortest, self.rate);
        let lines = self.lines.iter().map(|line| line.energy_line(hertz, steps, self)).collect();
        let mut network = EnergyNetwork { lines };
        let trips = self.lines.iter().map(|line| line.trip(hertz, self.low_share, self.rate));
        let steady = fall_seconds(trips, self.rate);
        steps.fallen_seconds(self.longest_trip(), steady, |fed| network.next_heard(|_| fed))
    }

    /// The longest a line's sound takes to come round, in samples, all-pass included.
    fn longest_trip(&self) -> usize {
        self.lines.iter().map(|line| line.length + line.allpass.length).max().unwrap_or(0)
    }

    /// The longest a line's sound takes to come round, in seconds, all-pass included.
    pub(crate) fn longest_trip_seconds(&self) -> f64 {
        self.longest_trip() as f64 / self.rate
    }

    /// Whether it holds its sound, or is on its way to holding it.
    pub(crate) fn is_holding(&self) -> bool {
        self.hold_target > 0.0 || self.hold > 0.0
    }

    /// Hold the sound it has for good, or let it go on dying away.
    pub(crate) fn set_hold(&mut self, holds: bool) {
        self.hold_target = if holds { 1.0 } else { 0.0 };
    }

    /// Draw every wander, every pace's spread and every shifter's grains from the instrument's number.
    pub(crate) fn seed(&mut self, number: u64) {
        let base = number.wrapping_mul(GOLDEN_GAMMA);
        for (index, pair) in self.pairs.iter_mut().enumerate() {
            pair.reseed(base ^ PAIR_SEEDS.wrapping_add(index as u64), &self.tuning, self.rate);
        }
        for (index, line) in self.lines.iter_mut().enumerate() {
            if let Some(read) = line.read.as_mut() {
                let seed = base ^ READ_SEEDS.wrapping_add(index as u64);
                read.wander = spread_wander(seed, self.tuning.pace_hertz, self.rate);
            }
        }
        for (index, line) in self.shifted.iter_mut().enumerate() {
            for (stage, shifter) in line.shifters.iter_mut().enumerate() {
                let place = (index * LINES + stage) as u64;
                shifter.seed(base ^ SHIFT_SEEDS.wrapping_add(place));
            }
        }
        self.settle();
    }

    /// Take over another network's sound and motion whole, so that a setting moved while it sounds, its size among
    /// them, makes no gap; the other is thrown away after. Each line's reads fade from the other's lengths to its own
    /// and its losses glide from the other's, as the edit's move, as much as is left of the other's, runs out; its
    /// turns and shimmer go on from where the other's stood and ramp from there, their depth and share gliding from
    /// the other's; its shifters go on where they shift alike.
    pub(crate) fn carry(&mut self, from: &mut TurningNetwork, left: f64) {
        for (line, old) in self.lines.iter_mut().zip(from.lines.iter_mut()) {
            line.carry(old, left);
        }
        for (pair, old) in self.pairs.iter_mut().zip(&from.pairs) {
            pair.wander.carry(&old.wander);
            (pair.cosine, pair.sine) = (old.cosine, old.sine);
            (pair.cosine_step, pair.sine_step) = (old.cosine_step, old.sine_step);
        }
        let shifts_alike = self.tuning.shift_ratios == from.tuning.shift_ratios
            && self.tuning.grain_seconds == from.tuning.grain_seconds;
        if shifts_alike {
            std::mem::swap(&mut self.shifted, &mut from.shifted);
        }
        self.hold = from.hold;
        self.trim = from.trim;
        self.shimmer_trim = from.shimmer_trim;
        (self.shimmer, self.shimmer_step) = (from.shimmer, from.shimmer_step);
        (self.countdown, self.energy) = (from.countdown, from.energy);
        self.depth.glide_from(from.depth, left);
        self.shimmer_set.glide_from(from.shimmer_set, left);
        self.edit_left = ALL_LEFT;
        let losses = self.losses(self.edit_left);
        for line in self.lines.iter_mut() {
            line.tune(losses);
        }
    }

    /// What its lines' losses stand at now, with an edit's move left as given.
    fn losses(&self, edit_left: f64) -> LineLosses {
        LineLosses {
            letting: 1.0 - self.hold,
            trim: self.trim,
            high_ratio: self.tuning.high_decay_ratio,
            edit_left,
        }
    }

    pub(crate) fn reset(&mut self) {
        for line in self.lines.iter_mut() {
            line.reset();
        }
        for line in self.shifted.iter_mut() {
            for shifter in line.shifters.iter_mut() {
                shifter.reset();
            }
        }
        self.trim = 1.0;
        self.shimmer_trim = 1.0;
        self.energy = 0.0;
    }

    /// One sample: each side's sound fed in, and what the network sounds on each side, with an edit's move left as
    /// the sound's edit share gives it.
    #[inline]
    pub(crate) fn process(&mut self, left: f64, right: f64, edit_left: f64) -> (f64, f64) {
        if self.countdown == 0 {
            self.edit_left = edit_left;
            self.control();
        }
        self.countdown -= 1;
        let mut values = [0.0; LINES];
        let (mut heard_left, mut heard_right) = (0.0, 0.0);
        for (index, line) in self.lines.iter_mut().enumerate() {
            let out = line.output(edit_left);
            let heard = out + line.inside.at(&line.delay, 0, edit_left);
            heard_left += heard * LEFT_SIGNS[index];
            heard_right += heard * RIGHT_SIGNS[index];
            self.energy += out * out;
            values[index] = line.damp(out, self.low_share);
        }
        mix_hadamard(&mut values);
        for (index, pair) in self.pairs.iter_mut().enumerate() {
            let (first, second) = (values[2 * index], values[2 * index + 1]);
            values[2 * index] = pair.cosine * first - pair.sine * second;
            values[2 * index + 1] = pair.sine * first + pair.cosine * second;
            pair.cosine += pair.cosine_step;
            pair.sine += pair.sine_step;
        }
        self.shimmer += self.shimmer_step;
        if self.shimmer > 0.0 {
            let (plain, moved) = ((1.0 - self.shimmer).max(0.0).sqrt(), self.shimmer.sqrt());
            for (place, line) in SHIFTED.iter().zip(self.shifted.iter_mut()) {
                values[*place] = plain * values[*place] + moved * line.process(values[*place]);
            }
        }
        for (index, line) in self.lines.iter_mut().enumerate() {
            let fed = if index.is_multiple_of(SIDES) { left } else { right };
            line.write(guarded(values[index] + fed * FEED), edit_left);
        }
        (heard_left, heard_right)
    }

    /// The work of a control step: the governor reads the energy, the hold glides, and the gains, the angles, the
    /// reads' places and the shimmer's share are worked out for the next step and ramped toward.
    fn control(&mut self) {
        self.countdown = CONTROL;
        let mean = self.energy / (LINES * CONTROL) as f64;
        self.energy = 0.0;
        if !mean.is_finite() {
            self.reset();
        }
        self.govern(mean);
        let glide = CONTROL as f64 / (HOLD_SECONDS * self.rate);
        self.hold = if self.hold < self.hold_target {
            (self.hold + glide).min(self.hold_target)
        } else {
            (self.hold - glide).max(self.hold_target)
        };
        self.ramp();
    }

    /// Above the ceiling, close the shimmer first and then trim every gain; well under it, give both back slowly.
    fn govern(&mut self, mean: f64) {
        if mean > CEILING {
            if self.shimmer_trim > 0.0 && self.tuning.shimmer > 0.0 {
                self.shimmer_trim = (self.shimmer_trim - SHIMMER_STEP).max(0.0);
            } else {
                self.trim *= TRIM_STEP;
            }
        } else if mean < CEILING * UNDER_CEILING {
            self.trim = (self.trim + RECOVERY).min(1.0);
            self.shimmer_trim = (self.shimmer_trim + RECOVERY).min(1.0);
        }
    }

    /// Work out the next control step's values and each sample's ramp toward them.
    fn ramp(&mut self) {
        let losses = self.losses(self.edit_left);
        let letting = losses.letting;
        let samples = CONTROL as f64;
        let depth = self.depth.value(self.edit_left);
        for line in self.lines.iter_mut() {
            line.tune(losses);
            if let Some(read) = line.read.as_mut() {
                read.wander.advance(samples * letting);
                read.aim(depth, samples, self.edit_left);
            }
        }
        for pair in self.pairs.iter_mut() {
            pair.wander.advance(samples);
            let angle = TURN_RADIANS * pair.wander.value();
            pair.cosine_step = (angle.cos() - pair.cosine) / samples;
            pair.sine_step = (angle.sin() - pair.sine) / samples;
        }
        let shimmer = self.shimmer_set.value(self.edit_left) * self.shimmer_trim * letting;
        self.shimmer_step = (shimmer - self.shimmer) / samples;
    }

    /// Stand at once where the ramps lead, as a network does when it is built.
    fn settle(&mut self) {
        let losses = self.losses(SETTLED);
        let letting = losses.letting;
        let depth = self.depth.value(SETTLED);
        for line in self.lines.iter_mut() {
            line.tune(losses);
            if let Some(read) = line.read.as_mut() {
                read.now.stand(depth, read.wander.value());
            }
        }
        for pair in self.pairs.iter_mut() {
            let angle = TURN_RADIANS * pair.wander.value();
            (pair.cosine, pair.sine) = (angle.cos(), angle.sin());
            (pair.cosine_step, pair.sine_step) = (0.0, 0.0);
        }
        self.shimmer = self.tuning.shimmer * self.shimmer_trim * letting;
        self.shimmer_step = 0.0;
    }
}

/// Each line's length in samples at a size: spaced evenly in their logarithm from the shortest to the longest, each
/// moved up to a prime, no two alike, so that no two lines' echoes meet for a long time.
fn line_lengths(size: f64, rate: f64) -> [usize; LINES] {
    let mut lengths = [0; LINES];
    let mut last = 0;
    for (index, length) in lengths.iter_mut().enumerate() {
        let share = index as f64 / (LINES - 1) as f64;
        let seconds = SHORTEST_SECONDS * (LONGEST_SECONDS / SHORTEST_SECONDS).powf(share) * size;
        let wanted = ((seconds * rate) as usize).max(last + 1);
        *length = next_prime(wanted);
        last = *length;
    }
    lengths
}

/// The smallest prime at least a number.
fn next_prime(from: usize) -> usize {
    let is_prime = |number: usize| {
        number >= FIRST_PRIME
            && (FIRST_PRIME..)
                .take_while(|divisor| divisor * divisor <= number)
                .all(|divisor| !number.is_multiple_of(divisor))
    };
    (from..).find(|number| is_prime(*number)).unwrap_or(from)
}

/// How far back a wandering read stands, in samples, for a wander from -1 to 1: from its line's end up to its depth
/// nearer, never nearer than the interpolator needs.
fn read_place(length: usize, depth: f64, wander: f64) -> f64 {
    let end = (length - 1) as f64;
    let nearest = (length / 2) as f64;
    (end - depth * HALF * (1.0 + wander)).max(nearest)
}

/// A wander at a pace, spread a little from it by its own seed.
fn spread_wander(seed: u64, pace: f64, rate: f64) -> Wander {
    let spread = Random::new(seed).between(1.0 - PACE_SPREAD, 1.0 + PACE_SPREAD);
    Wander::new(seed, pace * spread, rate)
}

/// The guard: straight up to its level, then bending toward twice it, never larger than what it takes.
#[inline]
fn guarded(value: f64) -> f64 {
    let size = value.abs();
    if size <= GUARD_LEVEL {
        return value;
    }
    let over = size - GUARD_LEVEL;
    value.signum() * (GUARD_LEVEL + over / (1.0 + over / GUARD_LEVEL))
}

/// Mix sixteen values into each other, every one into every one, losing nothing.
#[inline]
fn mix_hadamard(values: &mut [f64; LINES]) {
    let mut half = LINES / 2;
    while half > 0 {
        for index in 0..LINES {
            if index & half == 0 {
                let (first, second) = (values[index], values[index | half]);
                values[index] = first + second;
                values[index | half] = first - second;
            }
        }
        half /= 2;
    }
    for value in values.iter_mut() {
        *value *= HADAMARD_SCALE;
    }
}

/// What every line's losses are worked out from: the share it lets go (one dies away as set, none holds), the
/// governor's trim, the highs' decay ratio, and an edit's move left.
#[derive(Clone, Copy)]
struct LineLosses {
    letting: f64,
    trim: f64,
    high_ratio: f64,
    edit_left: f64,
}

/// A line's length at its size and at full size, in samples, its delay's room built for the longer.
#[derive(Clone, Copy)]
struct LineLength {
    length: usize,
    longest: usize,
}

impl NetworkLine {
    /// A line of a length, in its place, its read wandering up to a depth, at the exponent of a sample's trip.
    fn new(length: LineLength, index: usize, depth: f64, sample_exponent: f64) -> NetworkLine {
        let allpass_of = |length: usize| ((length as f64 * ALLPASS_SHARE) as usize).max(1);
        let allpass_length = allpass_of(length.length);
        let read = MOVING[index].then(|| MovingRead {
            wander: Wander::new(0, 0.0, 1.0),
            now: InterpolatedRead::new(length.length, depth, 0.0),
            old: None,
        });
        let inside = ((length.length as f64 * INSIDE_SHARES[index]) as usize).max(1);
        NetworkLine {
            allpass: RotatingAllpass::new(
                allpass_length,
                allpass_of(length.longest),
                ALLPASS_COEFFICIENT,
            ),
            delay: DelayLine::new(length.longest.max(length.length)),
            length: length.length,
            end: ReadPoint::new(length.length - 1),
            inside: ReadPoint::new(inside),
            inside_length: inside,
            read,
            exponent: GlidingValue::new(sample_exponent * (length.length + allpass_length) as f64),
            gain: 1.0,
            damping_pole: 0.0,
            low_cut: 0.0,
            damped: 0.0,
            low: 0.0,
        }
    }

    /// Go on from the line an edit replaces: its sound taken over, its end, inside and moving reads fading from the
    /// old one's lengths, and its losses gliding from the old one's, as the edit's move runs out.
    fn carry(&mut self, old: &mut NetworkLine, left: f64) {
        self.allpass.carry(&mut old.allpass, left);
        self.delay.carry(&mut old.delay);
        self.end.glide_from(old.end, left);
        self.inside.glide_from(old.inside, left);
        self.exponent.glide_from(old.exponent, left);
        if let (Some(read), Some(old_read)) = (self.read.as_mut(), old.read.as_ref()) {
            read.carry(old_read, left);
        }
        self.damped = old.damped;
        self.low = old.low;
    }

    fn reset(&mut self) {
        self.allpass.reset();
        self.delay.reset();
        self.damped = 0.0;
        self.low = 0.0;
        if let Some(read) = self.read.as_mut() {
            read.now.last = 0.0;
            read.old = None;
        }
    }

    /// Its losses as the network's stand: its gain from its trip at the decay, its highs' pole so that its gain at the
    /// top is the gain of a decay the highs' ratio long, and its lows' shelf likewise (EFFECTS_RESEARCH.md, 7.7).
    fn tune(&mut self, losses: LineLosses) {
        let exponent = self.exponent.value(losses.edit_left) * losses.letting;
        self.gain = exponent.exp() * losses.trim;
        let top = (exponent * (1.0 / losses.high_ratio - 1.0)).exp();
        self.damping_pole = (1.0 - top) / (1.0 + top);
        self.low_cut = 1.0 - (exponent * (1.0 / LOW_DECAY_RATIO - 1.0)).exp();
    }

    /// What comes out of the line's end, or its wandering place, with an edit's move left as given.
    #[inline]
    fn output(&mut self, edit_left: f64) -> f64 {
        match self.read.as_mut() {
            Some(read) => read.output(&self.delay, edit_left),
            None => self.end.at(&self.delay, 0, edit_left),
        }
    }

    /// How the energy of a frequency goes through the line, in steps.
    fn energy_line(&self, hertz: f64, steps: EnergySteps, network: &TurningNetwork) -> EnergyLine {
        EnergyLine {
            allpass: EnergyAllpass::new(steps.count(self.allpass.length), self.allpass.sine),
            delay: EnergyDelay::new(steps.count(self.length)),
            heard_at: vec![steps.count(self.length), steps.count(self.inside_length)],
            returned: self.trip(hertz, network.low_share, network.rate).response.norm_sqr(),
        }
    }

    /// A trip through the line of a steady sine of a frequency, its all-pass returning all of it.
    fn trip(&self, hertz: f64, low_share: f64, rate: f64) -> LoopTrip {
        let damped = one_pole_low(1.0 - self.damping_pole, hertz, rate) * self.gain;
        let shelved = UNCHANGED - one_pole_low(low_share, hertz, rate) * self.low_cut;
        LoopTrip { response: damped * shelved, samples: (self.length + self.allpass.length) as f64 }
    }

    /// What the line hands on: its highs damped, its gain, and its lows shelved.
    #[inline]
    fn damp(&mut self, out: f64, low_share: f64) -> f64 {
        self.damped = flushed(out + (self.damped - out) * self.damping_pole);
        let kept = self.damped * self.gain;
        self.low = flushed(self.low + (kept - self.low) * low_share);
        kept - self.low * self.low_cut
    }

    #[inline]
    fn write(&mut self, value: f64, edit_left: f64) {
        let spread = self.allpass.process(value, edit_left);
        self.delay.push(spread);
    }
}

impl MovingRead {
    /// Go on from the read an edit replaces: its wander carried; at the old one's length its read too, else the old
    /// read, the one it faded from where most of its move was left, fading out from where it stands.
    fn carry(&mut self, old: &MovingRead, left: f64) {
        self.wander.carry(&old.wander);
        let length = self.now.length;
        if old.now.length == length {
            self.now = old.now;
            self.old = old.old.filter(|_| left > MOSTLY_LEFT);
            return;
        }
        self.old = Some(old.old.filter(|_| left > MOSTLY_LEFT).unwrap_or(old.now));
    }

    /// Aim its reads at the next control step's places: its own at its depth and wander, and the old one, while an
    /// edit's move is left, at the same by the old length.
    fn aim(&mut self, depth: f64, samples: f64, edit_left: f64) {
        let wander = self.wander.value();
        self.now.aim(depth, wander, samples);
        if edit_left == SETTLED {
            self.old = None;
        }
        if let Some(old) = self.old.as_mut() {
            old.aim(depth, wander, samples);
        }
    }

    /// What it reads, faded from the old read as much as an edit's move is left.
    #[inline]
    fn output(&mut self, line: &DelayLine, edit_left: f64) -> f64 {
        let own = self.now.read(line);
        match self.old.as_mut() {
            Some(old) => own + (old.read(line) - own) * edit_left,
            None => own,
        }
    }
}

impl InterpolatedRead {
    /// A read by a line's length, standing where a depth and a wander place it.
    fn new(length: usize, depth: f64, wander: f64) -> InterpolatedRead {
        InterpolatedRead { length, place: read_place(length, depth, wander), step: 0.0, last: 0.0 }
    }

    /// Stand at once where a depth and a wander place it.
    fn stand(&mut self, depth: f64, wander: f64) {
        self.place = read_place(self.length, depth, wander);
        self.step = 0.0;
    }

    /// Move each sample toward where a depth and a wander place it, there in a number of samples.
    fn aim(&mut self, depth: f64, wander: f64, samples: f64) {
        self.step = (read_place(self.length, depth, wander) - self.place) / samples;
    }

    #[inline]
    fn read(&mut self, line: &DelayLine) -> f64 {
        self.place += self.step;
        let whole = self.place.floor() as usize - 1;
        let share = self.place - whole as f64;
        let coefficient = (1.0 - share) / (1.0 + share);
        let out = coefficient * line.at(whole) + line.at(whole + 1) - coefficient * self.last;
        self.last = flushed(out);
        self.last
    }
}

impl TurningPair {
    fn new(index: u64, tuning: &NetworkTuning, rate: f64) -> TurningPair {
        TurningPair {
            wander: spread_wander(PAIR_SEEDS.wrapping_add(index), tuning.pace_hertz, rate),
            cosine: 1.0,
            sine: 0.0,
            cosine_step: 0.0,
            sine_step: 0.0,
        }
    }

    fn reseed(&mut self, seed: u64, tuning: &NetworkTuning, rate: f64) {
        self.wander = spread_wander(seed, tuning.pace_hertz, rate);
    }
}

impl ShiftedLine {
    fn new(tuning: &NetworkTuning, place: usize, rate: f64) -> ShiftedLine {
        let longer = 1.0 + GRAIN_SPREAD * (place % SIDES) as f64;
        let shifters = tuning
            .shift_ratios
            .iter()
            .map(|ratio| {
                PitchShifter::new(
                    *ratio,
                    tuning.grain_seconds * longer,
                    tuning.shimmer_tone_hertz,
                    rate,
                )
            })
            .collect();
        ShiftedLine { shifters }
    }

    #[inline]
    fn process(&mut self, value: f64) -> f64 {
        self.shifters.iter_mut().fold(value, |sound, shifter| shifter.process(sound))
    }
}

/// The exponent of a sample's trip at a decay: the natural logarithm of ten to the minus three of a sample over the
/// decay, which a line's trip in samples multiplies.
fn exponent_of(decay_seconds: f64, rate: f64) -> f64 {
    DECAY_EXPONENT * LN_10 / rate / decay_seconds
}
