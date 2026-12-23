// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of Reverb 2 (../llamatron_designs/notes/synthesis/EFFECTS_RESEARCH.md, 7.7): early reflections, and a network of delays
//! that mix into each other, at a rate of its own.

use std::f64::consts::TAU;

use llamatron_core::editing::described::HasSettings;

use super::programs::{
    EarlyTap, Reverb2Structure, DENSE_PLATE, DIFFUSERS, EARLY_TAPS, LINES, PLATE, ROOM, STEREO_ROOM,
};
use super::settings::{HallDiffusion, Reverb2Effect, Reverb2Program};
use super::{
    DECAY, DENSE_DECAY, DIFFUSION, HALL_DECAY, HALL_POSITION, HALL_PRE_DELAY, HIGH_FACTOR,
    HIGH_ROLLOFF, LOW_FACTOR, LOW_ROLLOFF, POSITION, PRE_DELAY, PROGRAM,
};
use crate::dsp::delay_line::{DelayLine, ReadPoint};
use crate::dsp::energy_tail::{EnergyAllpass, EnergyDelay, EnergyLine, EnergyNetwork, EnergySteps};
use crate::dsp::resample::{Resampler, StereoPair};
use crate::dsp::response::{fall_seconds, one_pole_low, LoopTrip, UNCHANGED};
use crate::dsp::smoother::{EditShare, GlidingValue, SETTLED};
use crate::dsp::{flushed, Biquad, DECIBELS_A_DECADE, DECIBEL_BASE, MILLISECONDS_A_SECOND};
use crate::effects::pictures::{tail_picture, TailBounds};
use crate::pictures::Picture;

const INNER_RATE: f64 = 40_000.0;
const BAND_HERTZ: f64 = 16_000.0;
const BAND_QUALITY: f64 = 0.707;
const TENTHS: f64 = 10.0;
/// A reverb time is how long a sound takes to fall 60 dB.
const DECAY_EXPONENT: f64 = -3.0;
const BASE: f64 = 10.0;
/// How many steps of a factor double or halve a decay.
const FACTOR_STEPS: f64 = 4.0;
/// The network's words.
const WORD_TOP: f64 = 32_768.0;
const HEADROOM: f64 = 0.25;
/// What the mixing matrix of eight lines is scaled by.
const MIXING: f64 = 0.353_553_390_593_273_8;
const LONGEST_PRE_DELAY: f64 = 1.0;
const MOST_POSITION_HALL: f64 = 13.0;
const MOST_POSITION_ROOM: f64 = 6.0;
const PLATE_DIFFUSION: f64 = 0.7;
const ROOM_DIFFUSION: f64 = 0.65;
const ROOM_LOW_FACTOR: f64 = -1.0;
const ROOM_HIGH_FACTOR: f64 = -4.0;
const PLATE_LOW_FACTOR: f64 = -1.5;
const PLATE_HIGH_FACTOR: f64 = -2.5;
const ROOM_LOW_HERTZ: f64 = 200.0;
const ROOM_HIGH_HERTZ: f64 = 5_000.0;
const PLATE_HIGH_HERTZ: f64 = 6_500.0;
/// How much of the early reflections and of the tail are heard at the front and the back.
const EARLY_FADE: f64 = 0.85;
const LATE_FRONT: f64 = 0.2;
/// Each Diffusion's amount.
const LOW_DIFFUSION: f64 = 0.3;
const MEDIUM_DIFFUSION: f64 = 0.5;
const HIGH_DIFFUSION: f64 = 0.68;
/// The signs the lines are heard with on the left and the right.
const LEFT_SIGNS: [f64; LINES] = [1.0, -1.0, 1.0, 1.0, -1.0, 1.0, -1.0, -1.0];
const RIGHT_SIGNS: [f64; LINES] = [1.0, 1.0, -1.0, 1.0, 1.0, -1.0, -1.0, 1.0];

pub(crate) struct Reverb2 {
    resampler: Resampler,
    tank: Reverb2Tank,
    decay_seconds: f64,
    rate: f64,
}

/// What a program's settings come to.
struct ProgramValues {
    program: &'static Reverb2Structure,
    decay: f64,
    pre_delay: f64,
    diffusion: f64,
    early: f64,
    late: f64,
    low: DecayBand,
    high: DecayBand,
    input: TankInput,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TankInput {
    Mono,
    Stereo,
}

/// Where a band starts, and how its decay differs from the middle's.
#[derive(Clone, Copy)]
struct DecayBand {
    hertz: f64,
    factor: f64,
}

/// The reverb at its own rate.
struct Reverb2Tank {
    tuning: ProgramValues,
    band_left: Biquad,
    band_right: Biquad,
    pre_left: DelayLine,
    pre_right: DelayLine,
    pre_delay: ReadPoint,
    diffuse_left: [Reverb2AllPass; DIFFUSERS],
    diffuse_right: [Reverb2AllPass; DIFFUSERS],
    lines: [FeedbackDelay; LINES],
    /// What the early reflections and the tail are heard at, their program's level and the listener's place in it.
    early_level: GlidingValue,
    late_level: GlidingValue,
    /// How much of an edit's move is left, which its pre-delay, its levels and its lines' decays glide through.
    edit: EditShare,
}

struct Reverb2AllPass {
    line: DelayLine,
    length: usize,
}

/// One delay of the network, with how much of each band comes round.
struct FeedbackDelay {
    delay: DelayLine,
    length: usize,
    diffuser: Option<Reverb2AllPass>,
    /// Where the low and high bands start, as each one-pole's share of a sample, gliding from where an edit found it.
    low_share: GlidingValue,
    high_share: GlidingValue,
    /// How much of each band comes round, gliding from where an edit found it.
    low_gain: GlidingValue,
    middle_gain: GlidingValue,
    high_gain: GlidingValue,
    low: f64,
    under_high: f64,
}

impl ProgramValues {
    fn compiled(effect: &Reverb2Effect) -> ProgramValues {
        let of = |number: i64| number as f64;
        let position = |held: i64, most: f64| ((of(held) - 1.0) / most).clamp(0.0, 1.0);
        let placed = |back: f64| (1.0 - EARLY_FADE * back, LATE_FRONT + (1.0 - LATE_FRONT) * back);
        let in_room = |milliseconds: i64| of(milliseconds) / MILLISECONDS_A_SECOND;
        match effect.get(&PROGRAM) {
            Reverb2Program::Room => {
                let (early, late) = placed(position(effect.get(&POSITION), MOST_POSITION_ROOM));
                ProgramValues {
                    program: &ROOM,
                    decay: of(effect.get(&DECAY)) / TENTHS,
                    pre_delay: in_room(effect.get(&PRE_DELAY)),
                    diffusion: ROOM_DIFFUSION,
                    early,
                    late,
                    low: DecayBand { hertz: ROOM_LOW_HERTZ, factor: ROOM_LOW_FACTOR },
                    high: DecayBand { hertz: ROOM_HIGH_HERTZ, factor: ROOM_HIGH_FACTOR },
                    input: TankInput::Mono,
                }
            }
            Reverb2Program::Plate => {
                plate(&PLATE, of(effect.get(&DECAY)), in_room(effect.get(&PRE_DELAY)))
            }
            Reverb2Program::DensePlate => {
                plate(&DENSE_PLATE, of(effect.get(&DENSE_DECAY)), in_room(effect.get(&PRE_DELAY)))
            }
            Reverb2Program::StereoRoom => {
                let (early, late) =
                    placed(position(effect.get(&HALL_POSITION), MOST_POSITION_HALL));
                ProgramValues {
                    program: &STEREO_ROOM,
                    decay: of(effect.get(&HALL_DECAY)) / TENTHS,
                    pre_delay: in_room(effect.get(&HALL_PRE_DELAY)),
                    diffusion: diffusion_of(effect.get(&DIFFUSION)),
                    early,
                    late,
                    low: DecayBand {
                        hertz: of(effect.get(&LOW_ROLLOFF)),
                        factor: of(effect.get(&LOW_FACTOR)),
                    },
                    high: DecayBand {
                        hertz: of(effect.get(&HIGH_ROLLOFF)),
                        factor: of(effect.get(&HIGH_FACTOR)),
                    },
                    input: TankInput::Stereo,
                }
            }
        }
    }
}

fn plate(program: &'static Reverb2Structure, decay_tenths: f64, pre_delay: f64) -> ProgramValues {
    ProgramValues {
        program,
        decay: decay_tenths / TENTHS,
        pre_delay,
        diffusion: PLATE_DIFFUSION,
        early: 0.0,
        late: 1.0,
        low: DecayBand { hertz: ROOM_LOW_HERTZ, factor: PLATE_LOW_FACTOR },
        high: DecayBand { hertz: PLATE_HIGH_HERTZ, factor: PLATE_HIGH_FACTOR },
        input: TankInput::Mono,
    }
}

fn diffusion_of(diffusion: HallDiffusion) -> f64 {
    match diffusion {
        HallDiffusion::Low => LOW_DIFFUSION,
        HallDiffusion::Medium => MEDIUM_DIFFUSION,
        HallDiffusion::High => HIGH_DIFFUSION,
    }
}

/// The picture of a Reverb 2's tail: its pre-delay, then each frequency's fall round its lines.
pub(super) fn tail_of(effect: &Reverb2Effect) -> Picture {
    let tuning = ProgramValues::compiled(effect);
    let lines: [FeedbackDelay; LINES] =
        std::array::from_fn(|index| FeedbackDelay::new(&tuning, index));
    let bounds = TailBounds { begins: tuning.pre_delay, top_hertz: BAND_HERTZ };
    tail_picture(bounds, |hertz| tail_seconds(&tuning, &lines, hertz))
}

/// How long after a click a frequency of it is 60 dB under its loudest, in seconds.
fn tail_seconds(tuning: &ProgramValues, lines: &[FeedbackDelay; LINES], hertz: f64) -> f64 {
    let program = tuning.program;
    let spreads = lines.iter().filter_map(|line| line.diffuser.as_ref());
    let shortest = spreads.map(|diffuser| diffuser.length).chain(program.diffusers_left).min();
    let steps = EnergySteps::new(shortest.unwrap_or(1), INNER_RATE);
    let mut diffusers = [program.diffusers_left, program.diffusers_right]
        .map(|side| side.map(|samples| EnergyAllpass::new(steps.count(samples), tuning.diffusion)));
    let energy_line = |line: &FeedbackDelay| line.energy_line(hertz, steps, program.line_diffusion);
    let mut network = EnergyNetwork { lines: lines.iter().map(energy_line).collect() };
    let trips = || lines.iter().map(|line| line.trip(hertz));
    let longest = trips().map(|trip| trip.samples).fold(0.0, f64::max) as usize;
    steps.fallen_seconds(longest, fall_seconds(trips(), INNER_RATE), |click| {
        let through = |energy, diffuser: &mut EnergyAllpass| diffuser.process(energy);
        let fed: [f64; SIDES] =
            std::array::from_fn(|side| diffusers[side].iter_mut().fold(click, through));
        network.next_heard(|line| fed[line % SIDES])
    })
}

impl Reverb2 {
    /// Reverb 2 from its object, at a sample rate.
    pub(crate) fn compiled(effect: &Reverb2Effect, rate: f64) -> Reverb2 {
        let tuning = ProgramValues::compiled(effect);
        let decay_seconds = longest_decay(&tuning) + tuning.pre_delay;
        Reverb2 {
            resampler: Resampler::new(INNER_RATE, rate),
            tank: Reverb2Tank::new(tuning),
            decay_seconds,
            rate,
        }
    }

    pub(crate) fn tail_samples(&self) -> usize {
        (self.decay_seconds * self.rate) as usize
    }

    /// Go on from the Reverb 2 an edit replaces: its converters, which no setting moves, taken over whole, and its tank's
    /// sound, so that the tail rings on.
    pub(crate) fn carry(&mut self, from: &mut Reverb2) {
        std::mem::swap(&mut self.resampler, &mut from.resampler);
        self.tank.carry(&mut from.tank);
    }

    pub(crate) fn reset(&mut self) {
        self.resampler.reset();
        self.tank.reset();
    }

    #[inline]
    pub(crate) fn process(&mut self, input: StereoPair) -> StereoPair {
        let tank = &mut self.tank;
        self.resampler.process(input, |sides| tank.process(sides))
    }
}

/// The decay of a band whose factor is given.
fn factored(decay: f64, factor: f64) -> f64 {
    decay * (factor / FACTOR_STEPS).exp2()
}

fn longest_decay(tuning: &ProgramValues) -> f64 {
    let low = factored(tuning.decay, tuning.low.factor);
    tuning.decay.max(low)
}

impl Reverb2Tank {
    fn new(tuning: ProgramValues) -> Reverb2Tank {
        let program = tuning.program;
        let longest = (LONGEST_PRE_DELAY * INNER_RATE) as usize + longest_early(program);
        let all_passes = |lengths: [usize; DIFFUSERS]| lengths.map(Reverb2AllPass::new);
        let lines = std::array::from_fn(|index| FeedbackDelay::new(&tuning, index));
        let heard = DECIBEL_BASE.powf(program.heard_decibels / DECIBELS_A_DECADE);
        Reverb2Tank {
            early_level: GlidingValue::new(tuning.early * program.early_level * heard),
            late_level: GlidingValue::new(tuning.late * program.late_level * heard),
            band_left: Biquad::low_pass(BAND_HERTZ, BAND_QUALITY, INNER_RATE),
            band_right: Biquad::low_pass(BAND_HERTZ, BAND_QUALITY, INNER_RATE),
            pre_left: DelayLine::new(longest),
            pre_right: DelayLine::new(longest),
            pre_delay: ReadPoint::new((tuning.pre_delay * INNER_RATE) as usize),
            diffuse_left: all_passes(program.diffusers_left),
            diffuse_right: all_passes(program.diffusers_right),
            lines,
            tuning,
            edit: EditShare::settled(INNER_RATE),
        }
    }

    /// Go on from the tank an edit replaces where it runs the same program, its lines as long: every line's sound taken
    /// over, the other taking this one's, and every filter's state, each with this tank's own gains and times, its
    /// pre-delay, levels and decays gliding from where the other's stood.
    fn carry(&mut self, from: &mut Reverb2Tank) {
        if !std::ptr::eq(self.tuning.program, from.tuning.program) {
            return;
        }
        let left = from.edit.left();
        self.pre_delay.glide_from(from.pre_delay, left);
        self.early_level.glide_from(from.early_level, left);
        self.late_level.glide_from(from.late_level, left);
        self.edit.start();
        self.band_left.carry(&from.band_left);
        self.band_right.carry(&from.band_right);
        self.pre_left.carry(&mut from.pre_left);
        self.pre_right.carry(&mut from.pre_right);
        let diffusers = self.diffuse_left.iter_mut().chain(self.diffuse_right.iter_mut());
        let old_diffusers = from.diffuse_left.iter_mut().chain(from.diffuse_right.iter_mut());
        for (diffuser, old) in diffusers.zip(old_diffusers) {
            diffuser.line.carry(&mut old.line);
        }
        for (line, old) in self.lines.iter_mut().zip(from.lines.iter_mut()) {
            line.carry(old, left);
        }
    }

    fn reset(&mut self) {
        self.band_left.reset();
        self.band_right.reset();
        self.pre_left.reset();
        self.pre_right.reset();
        let diffusers = self.diffuse_left.iter_mut().chain(self.diffuse_right.iter_mut());
        for diffuser in diffusers {
            diffuser.line.reset();
        }
        for line in self.lines.iter_mut() {
            line.reset();
        }
    }

    #[inline]
    fn process(&mut self, input: StereoPair) -> StereoPair {
        let taken = match self.tuning.input {
            TankInput::Stereo => input,
            TankInput::Mono => {
                let middle = (input.left + input.right) / 2.0;
                StereoPair { left: middle, right: middle }
            }
        };
        self.pre_left.push(word_of(self.band_left.process(taken.left) * HEADROOM));
        self.pre_right.push(word_of(self.band_right.process(taken.right) * HEADROOM));
        let left = if self.edit.is_moving() { self.edit.next_left() } else { SETTLED };
        let early = self.early(left);
        let late = self.late(left);
        let early_level = self.early_level.value(left);
        let late_level = self.late_level.value(left);
        StereoPair {
            left: (early.left * early_level + late.left * late_level) / HEADROOM,
            right: (early.right * early_level + late.right * late_level) / HEADROOM,
        }
    }

    #[inline]
    fn early(&self, edit_left: f64) -> StereoPair {
        if self.early_level.is_zero() {
            return StereoPair::default();
        }
        let program = self.tuning.program;
        let left = self.tapped(&self.pre_left, &program.early_left, edit_left);
        let right = self.tapped(&self.pre_right, &program.early_right, edit_left);
        StereoPair {
            left: left + right * program.early_crossing,
            right: right + left * program.early_crossing,
        }
    }

    #[inline]
    fn tapped(&self, line: &DelayLine, taps: &[EarlyTap; EARLY_TAPS], edit_left: f64) -> f64 {
        let mut sum = 0.0;
        for tap in taps {
            sum += self.pre_delay.at(line, tap.delay, edit_left) * tap.level;
        }
        sum
    }

    #[inline]
    fn late(&mut self, edit_left: f64) -> StereoPair {
        let diffusion = self.tuning.diffusion;
        let mut left = self.pre_delay.at(&self.pre_left, 0, edit_left);
        let mut right = self.pre_delay.at(&self.pre_right, 0, edit_left);
        for diffuser in self.diffuse_left.iter_mut() {
            left = diffuser.process(left, diffusion);
        }
        for diffuser in self.diffuse_right.iter_mut() {
            right = diffuser.process(right, diffusion);
        }
        let mut outs: [f64; LINES] =
            std::array::from_fn(|index| self.lines[index].output(edit_left));
        let mut heard = StereoPair::default();
        for (index, out) in outs.iter().enumerate() {
            heard.left += out * LEFT_SIGNS[index];
            heard.right += out * RIGHT_SIGNS[index];
        }
        mix_hadamard(&mut outs);
        let line_diffusion = self.tuning.program.line_diffusion;
        for (index, line) in self.lines.iter_mut().enumerate() {
            let fed = if index % SIDES == 0 { left } else { right };
            line.push(outs[index] * MIXING + fed, line_diffusion);
        }
        heard
    }
}

const SIDES: usize = 2;

/// Mix the lines into each other, losing nothing.
#[inline]
fn mix_hadamard(values: &mut [f64; LINES]) {
    let mut half = LINES / SIDES;
    while half > 0 {
        for index in 0..LINES {
            if index & half == 0 {
                let (first, second) = (values[index], values[index | half]);
                values[index] = first + second;
                values[index | half] = first - second;
            }
        }
        half /= SIDES;
    }
}

fn longest_early(program: &Reverb2Structure) -> usize {
    let taps = program.early_left.iter().chain(&program.early_right);
    taps.map(|tap| tap.delay).max().unwrap_or(0)
}

/// A sample as the network's words hold it.
#[inline]
fn word_of(sample: f64) -> f64 {
    (sample * WORD_TOP).trunc().clamp(-WORD_TOP, WORD_TOP - 1.0) / WORD_TOP
}

impl Reverb2AllPass {
    fn new(length: usize) -> Reverb2AllPass {
        Reverb2AllPass { line: DelayLine::new(length), length }
    }

    #[inline]
    fn process(&mut self, input: f64, gain: f64) -> f64 {
        let delayed = self.line.at(self.length - 1);
        let stored = input - delayed * gain;
        self.line.push(word_of(stored));
        delayed + stored * gain
    }
}

impl FeedbackDelay {
    fn new(tuning: &ProgramValues, index: usize) -> FeedbackDelay {
        let length = tuning.program.lines[index];
        let diffuser = tuning.program.line_diffusers[index];
        let seconds = (length + diffuser) as f64 / INNER_RATE;
        let gain = |decay: f64| BASE.powf(DECAY_EXPONENT * seconds / decay);
        let share = |hertz: f64| 1.0 - (-TAU * hertz / INNER_RATE).exp();
        FeedbackDelay {
            delay: DelayLine::new(length),
            length,
            diffuser: (diffuser > 0).then(|| Reverb2AllPass::new(diffuser)),
            low_share: GlidingValue::new(share(tuning.low.hertz)),
            high_share: GlidingValue::new(share(tuning.high.hertz)),
            low_gain: GlidingValue::new(gain(factored(tuning.decay, tuning.low.factor))),
            middle_gain: GlidingValue::new(gain(tuning.decay)),
            high_gain: GlidingValue::new(gain(factored(tuning.decay, tuning.high.factor))),
            low: 0.0,
            under_high: 0.0,
        }
    }

    /// Go on from the feedback line an edit replaces: its sound, its diffuser's and its bands' states, and its bands'
    /// starts and gains gliding from where the other's stood, with as much of its edit's move left as given.
    fn carry(&mut self, from: &mut FeedbackDelay, left: f64) {
        self.low_share.glide_from(from.low_share, left);
        self.high_share.glide_from(from.high_share, left);
        self.low_gain.glide_from(from.low_gain, left);
        self.middle_gain.glide_from(from.middle_gain, left);
        self.high_gain.glide_from(from.high_gain, left);
        self.delay.carry(&mut from.delay);
        self.low = from.low;
        self.under_high = from.under_high;
        if let (Some(diffuser), Some(old)) = (self.diffuser.as_mut(), from.diffuser.as_mut()) {
            diffuser.line.carry(&mut old.line);
        }
    }

    fn reset(&mut self) {
        self.delay.reset();
        self.low = 0.0;
        self.under_high = 0.0;
        if let Some(diffuser) = self.diffuser.as_mut() {
            diffuser.line.reset();
        }
    }

    /// A trip through the line of a steady sine of a frequency, its diffuser returning all of it.
    fn trip(&self, hertz: f64) -> LoopTrip {
        let under = |share: &GlidingValue| one_pole_low(share.value(SETTLED), hertz, INNER_RATE);
        let (low, under_high) = (under(&self.low_share), under(&self.high_share));
        let response = low * self.low_gain.value(SETTLED)
            + (under_high - low) * self.middle_gain.value(SETTLED)
            + (UNCHANGED - under_high) * self.high_gain.value(SETTLED);
        let spread = self.diffuser.as_ref().map_or(0, |diffuser| diffuser.length);
        LoopTrip { response, samples: (self.length + spread) as f64 }
    }

    /// How a frequency's energy goes through the line, in steps, its diffuser of a diffusion where it has one.
    fn energy_line(&self, hertz: f64, steps: EnergySteps, diffusion: f64) -> EnergyLine {
        let (spread, coefficient) =
            self.diffuser.as_ref().map_or((1, 1.0), |diffuser| (diffuser.length, diffusion));
        EnergyLine {
            allpass: EnergyAllpass::new(steps.count(spread), coefficient),
            delay: EnergyDelay::new(steps.count(self.length)),
            heard_at: vec![steps.count(self.length)],
            returned: self.trip(hertz).response.norm_sqr(),
        }
    }

    /// What comes out of the line, each band fallen by its own decay, with an edit's move left as given.
    #[inline]
    fn output(&mut self, edit_left: f64) -> f64 {
        let out = self.delay.at(self.length - 1);
        let low_share = self.low_share.value(edit_left);
        let high_share = self.high_share.value(edit_left);
        self.low = flushed(self.low + (out - self.low) * low_share);
        self.under_high = flushed(self.under_high + (out - self.under_high) * high_share);
        let high = out - self.under_high;
        let middle = self.under_high - self.low;
        self.low * self.low_gain.value(edit_left)
            + middle * self.middle_gain.value(edit_left)
            + high * self.high_gain.value(edit_left)
    }

    #[inline]
    fn push(&mut self, input: f64, diffusion: f64) {
        let spread = match self.diffuser.as_mut() {
            Some(diffuser) => diffuser.process(input, diffusion),
            None => input,
        };
        self.delay.push(word_of(spread));
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;
    use llamatron_core::editing::edited::SavedObject;

    use super::*;
    use crate::dsp::testing::{decibels, plucked_level, rms, sine, RATE, SECOND, TENTH_SECOND};
    use crate::effects::reverb2::constants;
    use crate::effects::{REVERB_NOTES_DECIBELS, REVERB_NOTES_NEAR};

    /// A tone in the band whose decay is the one set.
    const MIDDLE_HERTZ: f64 = 1_000.0;
    const PROGRAMS: [&str; 4] =
        [constants::STEREO_ROOM, constants::ROOM, constants::PLATE, constants::DENSE_PLATE];

    /// Reverb 2 as a set holds it: every program's decay the seconds given, the listener in the middle, the roll-offs
    /// at their usual corners with no factor, and the stereo room's pre-delay a millisecond.
    fn reverb(program: &str, decay: f64) -> Reverb2 {
        let mut spec = vec![(Data::from(constants::PROGRAM), Data::from(program))];
        let tenths = (decay * TENTHS).round() as i64;
        for key in [constants::HALL_DECAY, constants::DECAY, constants::DENSE_DECAY] {
            spec.push((key.into(), Data::whole(tenths)));
        }
        let (middle, low_hertz, high_hertz, no_factor, a_millisecond) = (7, 250, 5_000, 0, 1);
        for (key, value) in [
            (constants::HALL_POSITION, middle),
            (constants::POSITION, middle),
            (constants::LOW_ROLLOFF, low_hertz),
            (constants::LOW_FACTOR, no_factor),
            (constants::HIGH_ROLLOFF, high_hertz),
            (constants::HIGH_FACTOR, no_factor),
            (constants::HALL_PRE_DELAY, a_millisecond),
        ] {
            spec.push((key.into(), Data::whole(value)));
        }
        Reverb2::compiled(&Reverb2Effect::from_data(&Data::Map(spec)), RATE)
    }

    /// What it plays after a click, on each side.
    fn clicked(program: &str, decay: f64, seconds: usize) -> (Vec<f32>, Vec<f32>) {
        let mut reverb = reverb(program, decay);
        let (mut left, mut right) = (Vec::new(), Vec::new());
        for place in 0..seconds * SECOND {
            let sample =
                if place < TENTH_SECOND / SIDES { sine(MIDDLE_HERTZ, 1.0, place) } else { 0.0 };
            let sides = StereoPair { left: sample, right: sample };
            let out = reverb.process(sides);
            left.push(out.left as f32);
            right.push(out.right as f32);
        }
        (left, right)
    }

    #[test]
    fn every_program_falls_by_its_decay() {
        let (decay, seconds) = (2.0, 3);
        for program in PROGRAMS {
            let (left, _) = clicked(program, decay, seconds);
            let level = |from: usize| decibels(rms(&left[from..from + TENTH_SECOND]));
            let fallen = level(SECOND / SIDES) - level(SECOND + SECOND / SIDES);
            // Half of 60 dB in half the decay, more or less for what the highs lose.
            let (least, most) = (20.0, 48.0);
            assert!((least..most).contains(&fallen), "{program}: {fallen:.1} dB a second");
        }
    }

    /// Every program, as a new Reverb 2 stands with it chosen, plays short plucked notes at the reverbs' one level, so
    /// that a Mix means the same amount of reverb whichever program is chosen.
    #[test]
    fn every_program_plays_plucked_notes_at_the_reverbs_one_level() {
        for program in PROGRAMS {
            let spec = Data::map_of(vec![(constants::PROGRAM, Data::text(program))]);
            let mut reverb = Reverb2::compiled(&Reverb2Effect::from_data(&spec), RATE);
            let level = plucked_level(|sides| reverb.process(sides));
            assert!(
                (level - REVERB_NOTES_DECIBELS).abs() < REVERB_NOTES_NEAR,
                "{program}: {level:.1} dB"
            );
        }
    }

    #[test]
    fn every_program_is_stereo_and_dies_away() {
        let (decay, seconds) = (0.5, 3);
        for program in PROGRAMS {
            let (left, right) = clicked(program, decay, seconds);
            let apart: Vec<f32> = left.iter().zip(&right).map(|(a, b)| a - b).collect();
            let share = 0.3;
            assert!(rms(&apart) > rms(&left) * share, "{program}");
            let last = &left[left.len() - TENTH_SECOND..];
            let silent = 0.000_1;
            assert!(rms(last) < silent, "{program}: {}", rms(last));
        }
    }
}
