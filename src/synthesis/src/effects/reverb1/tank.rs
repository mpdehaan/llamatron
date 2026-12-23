// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tank: two halves in a figure of eight, each fed the other's end.

use super::arithmetic::{
    thirty_seconds, word_of, Allotment, LowPass, Memory, Region, Triangle, ONE,
};
use super::machine_settings::Reverb1Values;
use super::programs::{HalfLengths, Input, Reverb1Structure, DIFFUSERS, HALVES, TAPS};
use super::INNER_RATE;
use crate::dsp::delay_line::ReadPoint;
use crate::dsp::energy_tail::{EnergyAllpass, EnergyDelay, EnergySteps};
use crate::dsp::response::{fall_seconds, LoopTrip, Response};
use crate::dsp::smoother::{EditShare, GlidingValue};

/// How many of the tank's words glide at an edit: its diffusion and its near and far gains.
const GLIDED: usize = 3;

/// How far a first all-pass's end moves, in samples and in thirty-seconds of one.
const REACH: usize = 9;
const MODE_DEPTH: i32 = 256;
const MODE_PERIODS: [i32; HALVES] = [17_393, 23_039];
/// How much of each side's sound goes into the tank, and out of each place it is heard from.
const FEED: i32 = 24;
const HEARD: f64 = 0.9;
/// A reverb time is how long a sound takes to fall 60 dB.
const DECAY_EXPONENT: f64 = -3.0;
const BASE: f64 = 10.0;
/// How far the second all-passes' diffusion falls for a quiet sound, the level of a whole diffusion, and the level's fall.
const OPTIMUM_FALL: i32 = 10;
const WHOLE_LEVEL: i32 = 4_096;
const LEVEL_FALL: i32 = 12;

/// How an all-pass spreads a sound now: its gain, and how far its end is moved, each in thirty-seconds.
#[derive(Clone, Copy)]
struct Diffusion {
    gain: i32,
    moved: i32,
}

impl Diffusion {
    fn still(gain: i32) -> Diffusion {
        Diffusion { gain, moved: 0 }
    }
}

#[derive(Clone, Copy)]
struct Reverb1AllPass {
    region: Region,
}

impl Reverb1AllPass {
    /// A word through it, its end moved by thirty-seconds of a sample.
    #[inline]
    fn process(&self, memory: &mut Memory, input: i32, diffusion: Diffusion) -> i32 {
        let delayed = match diffusion.moved {
            0 => memory.read(self.region, self.region.length),
            moved => memory.read_between(self.region, self.region.length, moved),
        };
        let stored = word_of(input * ONE - delayed * diffusion.gain);
        memory.write(self.region, stored);
        word_of(delayed * ONE + stored * diffusion.gain)
    }
}

struct Half {
    first_all_pass: Reverb1AllPass,
    first_delay: Region,
    second_all_pass: Reverb1AllPass,
    second_delay: Region,
    crossover: LowPass,
    treble: LowPass,
    bass_gain: i32,
    mid_gain: i32,
    wander: Triangle,
}

impl Half {
    fn new(lengths: &HalfLengths, allotment: &mut Allotment, settings: &Reverb1Values) -> Half {
        Half {
            first_all_pass: Reverb1AllPass {
                region: allotment.region(lengths.first_all_pass, REACH),
            },
            first_delay: allotment.region(lengths.first_delay, 0),
            second_all_pass: Reverb1AllPass {
                region: allotment.region(lengths.second_all_pass, 0),
            },
            second_delay: allotment.region(lengths.second_delay, 0),
            crossover: LowPass::new(settings.crossover),
            treble: LowPass::new(settings.treble),
            bass_gain: ONE,
            mid_gain: ONE,
            wander: Triangle::new(MODE_PERIODS[0]),
        }
    }

    #[inline]
    fn end(&self, memory: &Memory) -> i32 {
        memory.read(self.second_delay, self.second_delay.length)
    }

    #[inline]
    fn process(&mut self, memory: &mut Memory, input: i32, spread: Spread) {
        let moved = match spread.mode_depth {
            0 => 0,
            depth => self.wander.next(depth),
        };
        let first_diffusion = Diffusion { gain: spread.first, moved };
        let first = self.first_all_pass.process(memory, input, first_diffusion);
        memory.write(self.first_delay, first);
        let delayed = memory.read(self.first_delay, self.first_delay.length);
        let treble = self.treble.process(delayed);
        let bass = self.crossover.process(treble);
        let fallen = word_of(bass * self.bass_gain + (treble - bass) * self.mid_gain);
        let second = self.second_all_pass.process(memory, fallen, Diffusion::still(spread.second));
        memory.write(self.second_delay, second);
    }
}

/// How the tank spreads a sound now.
#[derive(Clone, Copy)]
struct Spread {
    first: i32,
    second: i32,
    mode_depth: i32,
}

pub(super) struct Reverb1Tank {
    program: &'static Reverb1Structure,
    memory: Memory,
    pre_delays: [Region; HALVES],
    pre_delay: ReadPoint,
    diffusers: [[Reverb1AllPass; DIFFUSERS]; HALVES],
    diffusion: i32,
    halves: [Half; HALVES],
    near_gain: i32,
    far_gain: i32,
    /// The diffusion and the near and far gains as set, gliding from where an edit found them: the words above follow
    /// them, rounded, a sample at a time, while the edit's move runs out.
    set: [GlidingValue; GLIDED],
    edit: EditShare,
    mode_depth: i32,
    follows_level: bool,
    level: i32,
}

impl Reverb1Tank {
    pub(super) fn new(program: &'static Reverb1Structure, settings: &Reverb1Values) -> Reverb1Tank {
        let mut allotment = Allotment::default();
        let first_pre_delay = allotment.region(super::LONGEST_PRE_DELAY, 0);
        let second_pre_delay = match program.input {
            Input::Averaged => first_pre_delay,
            Input::Stereo => allotment.region(super::LONGEST_PRE_DELAY, 0),
        };
        let diffusers = program.diffusers.map(|lengths| {
            lengths.map(|length| Reverb1AllPass { region: allotment.region(length, 0) })
        });
        let mut halves = std::array::from_fn(|index| {
            Half::new(&program.halves[index], &mut allotment, settings)
        });
        set_gains(&mut halves, program, settings);
        let near_gain = thirty_seconds((1.0 - settings.depth) * HEARD);
        let far_gain = thirty_seconds(settings.depth * HEARD);
        let set =
            [settings.diffusion, near_gain, far_gain].map(|word| GlidingValue::new(word as f64));
        Reverb1Tank {
            set,
            edit: EditShare::settled(INNER_RATE),
            program,
            memory: Memory::new(),
            pre_delays: [first_pre_delay, second_pre_delay],
            pre_delay: ReadPoint::new(settings.pre_delay),
            diffusers,
            diffusion: settings.diffusion,
            halves,
            near_gain,
            far_gain,
            mode_depth: if settings.enhances_modes { MODE_DEPTH } else { 0 },
            follows_level: settings.follows_level,
            level: 0,
        }
    }

    /// Go on from the tank an edit replaces where it runs the same program, its memory laid out alike: the memory's
    /// words taken over, the other taking this one's, to be thrown away, and each half's filters and wander and the
    /// level followed where they stood, so that the tail rings on in the edited settings, the pre-delay's read fading
    /// from where the other's read.
    pub(super) fn carry(&mut self, from: &mut Reverb1Tank) {
        if !std::ptr::eq(self.program, from.program) {
            return;
        }
        let left = from.edit.left();
        for (value, old) in self.set.iter_mut().zip(from.set) {
            value.glide_from(old, left);
        }
        self.pre_delay.glide_from(from.pre_delay, left);
        self.edit.start();
        std::mem::swap(&mut self.memory, &mut from.memory);
        self.level = from.level;
        for (half, old) in self.halves.iter_mut().zip(&from.halves) {
            half.crossover.carry(&old.crossover);
            half.treble.carry(&old.treble);
            half.wander.carry(&old.wander);
        }
    }

    pub(super) fn reset(&mut self) {
        self.memory.reset();
        self.level = 0;
        for half in self.halves.iter_mut() {
            half.crossover.reset();
            half.treble.reset();
        }
    }

    #[inline]
    pub(super) fn process(&mut self, input: [i32; HALVES]) -> [i32; HALVES] {
        if self.edit.is_moving() {
            let left = self.edit.next_left();
            let [diffusion, near, far] = self.set.map(|value| value.value(left).round() as i32);
            (self.diffusion, self.near_gain, self.far_gain) = (diffusion, near, far);
        }
        self.memory.advance();
        let fed = self.fed(input);
        let spread = self.spread(fed);
        let ends = [self.halves[0].end(&self.memory), self.halves[1].end(&self.memory)];
        for (index, half) in self.halves.iter_mut().enumerate() {
            let crossed = ends[HALVES - 1 - index];
            let sum = word_of(fed[index] * FEED + crossed * ONE);
            half.process(&mut self.memory, sum, spread);
        }
        [self.heard(0), self.heard(1)]
    }

    /// Each side's sound after its pre-delay and its diffusers.
    #[inline]
    fn fed(&mut self, input: [i32; HALVES]) -> [i32; HALVES] {
        let memory = &mut self.memory;
        let left = self.edit.left();
        match self.program.input {
            Input::Averaged => {
                let middle = word_of((input[0] + input[1]) * (ONE / 2));
                memory.write(self.pre_delays[0], middle);
            }
            Input::Stereo => {
                memory.write(self.pre_delays[0], input[0]);
                memory.write(self.pre_delays[1], input[1]);
            }
        }
        let mut fed = [0; HALVES];
        for (index, side) in fed.iter_mut().enumerate() {
            let read = |ago: usize| f64::from(memory.read(self.pre_delays[index], ago));
            let mut word = self.pre_delay.blended(left, read).round() as i32;
            for diffuser in &self.diffusers[index] {
                word = diffuser.process(memory, word, Diffusion::still(self.diffusion));
            }
            *side = word;
        }
        fed
    }

    #[inline]
    fn spread(&mut self, fed: [i32; HALVES]) -> Spread {
        let heard = fed[0].abs().max(fed[1].abs());
        self.level = heard.max(self.level - (self.level >> LEVEL_FALL) - 1).max(0);
        let quiet = match self.follows_level {
            true => OPTIMUM_FALL * (WHOLE_LEVEL - self.level.min(WHOLE_LEVEL)) / WHOLE_LEVEL,
            false => 0,
        };
        Spread {
            first: self.program.first_diffusion,
            second: self.program.second_diffusion - quiet,
            mode_depth: self.mode_depth,
        }
    }

    /// What a side hears: its own half with one sign and the other half with both.
    #[inline]
    fn heard(&self, side: usize) -> i32 {
        let own = &self.halves[side];
        let other = &self.halves[HALVES - 1 - side];
        let program = self.program;
        let tap = |region: Region, share: f64| {
            self.memory.read(region, (region.length as f64 * share) as usize)
        };
        let mut sum = 0;
        for index in 0..TAPS {
            let sign = if index == 1 { -1 } else { 1 };
            let near = tap(own.first_delay, program.near[index])
                + sign * tap(other.first_delay, program.near[TAPS - 1 - index]);
            let far = tap(own.second_delay, program.far[index])
                - sign * tap(other.second_delay, program.far[TAPS - 1 - index]);
            sum += near * self.near_gain + far * self.far_gain;
        }
        word_of(sum)
    }
}

impl Half {
    /// What a trip through the half returns of a steady sine of a frequency, its all-passes left out, which return all.
    fn trip_response(&self, hertz: f64) -> Response {
        let bass = self.crossover.response(hertz);
        let (bass_gain, mid_gain) = (share_of(self.bass_gain), share_of(self.mid_gain));
        self.treble.response(hertz) * (bass * (bass_gain - mid_gain) + mid_gain)
    }
}

/// How a frequency's energy goes through one half: its all-passes and delays, where each delay is heard, and the share
/// that its filters leave.
struct EnergyHalf {
    first_allpass: EnergyAllpass,
    first_delay: EnergyDelay,
    second_allpass: EnergyAllpass,
    second_delay: EnergyDelay,
    near: [usize; TAPS],
    far: [usize; TAPS],
    returned: f64,
}

impl EnergyHalf {
    /// The energy heard from the half, its near and its far places each at a share.
    fn heard(&self, near_share: f64, far_share: f64) -> f64 {
        let near: f64 = self.near.iter().map(|steps| self.first_delay.ago(*steps)).sum();
        let far: f64 = self.far.iter().map(|steps| self.second_delay.ago(*steps)).sum();
        near * near_share + far * far_share
    }

    /// Takes a step's energy in.
    fn push(&mut self, energy: f64) {
        let fallen = self.first_delay.end() * self.returned;
        self.first_delay.push(self.first_allpass.process(energy));
        self.second_delay.push(self.second_allpass.process(fallen));
    }
}

/// A word that is a share of a whole, as one.
fn share_of(word: i32) -> f64 {
    f64::from(word) / f64::from(ONE)
}

impl Reverb1Tank {
    /// How long after a click a frequency of it is 60 dB under its loudest, in seconds.
    pub(super) fn tail_seconds(&self, hertz: f64) -> f64 {
        let lengths = &self.program.halves;
        let shortest = lengths.iter().map(HalfLengths::shortest_allpass).min().unwrap_or(1);
        let steps = EnergySteps::new(shortest, INNER_RATE);
        let mut diffusers = self.program.diffusers.map(|side| {
            side.map(|samples| EnergyAllpass::new(steps.count(samples), share_of(self.diffusion)))
        });
        let mut halves: [EnergyHalf; HALVES] =
            std::array::from_fn(|index| self.energy_half(index, hertz, steps));
        let energy_share = |gain: i32| share_of(gain) * share_of(gain);
        let (near, far) = (energy_share(self.near_gain), energy_share(self.far_gain));
        let trip = lengths.iter().map(HalfLengths::total).sum();
        steps.fallen_seconds(trip, self.fall_seconds(hertz), |click| {
            let ends = [halves[0].second_delay.end(), halves[1].second_delay.end()];
            let heard = halves.iter().map(|half| half.heard(near, far)).sum();
            for (index, half) in halves.iter_mut().enumerate() {
                let through = |energy, diffuser: &mut EnergyAllpass| diffuser.process(energy);
                let fed = diffusers[index].iter_mut().fold(click, through);
                half.push(fed + ends[HALVES - 1 - index]);
            }
            heard
        })
    }

    /// How a frequency's energy goes through a half, in steps.
    fn energy_half(&self, index: usize, hertz: f64, steps: EnergySteps) -> EnergyHalf {
        let (program, lengths) = (self.program, &self.program.halves[index]);
        let taps = |shares: [f64; TAPS], length: usize| {
            shares.map(|share| steps.count((length as f64 * share) as usize))
        };
        let allpass = |samples: usize, diffusion: i32| {
            EnergyAllpass::new(steps.count(samples), share_of(diffusion))
        };
        EnergyHalf {
            first_allpass: allpass(lengths.first_all_pass, program.first_diffusion),
            first_delay: EnergyDelay::new(steps.count(lengths.first_delay)),
            second_allpass: allpass(lengths.second_all_pass, program.second_diffusion),
            second_delay: EnergyDelay::new(steps.count(lengths.second_delay)),
            near: taps(program.near, lengths.first_delay),
            far: taps(program.far, lengths.second_delay),
            returned: self.halves[index].trip_response(hertz).norm_sqr(),
        }
    }

    /// How long a steady sine of a frequency takes to fall 60 dB round the tank, in seconds.
    fn fall_seconds(&self, hertz: f64) -> f64 {
        let trips = self.halves.iter().zip(&self.program.halves).map(|(half, lengths)| LoopTrip {
            response: half.trip_response(hertz),
            samples: lengths.total() as f64,
        });
        fall_seconds(trips, INNER_RATE)
    }
}

/// Give the halves the gains whose product, once round, is nearest each band's decay.
fn set_gains(halves: &mut [Half; HALVES], program: &Reverb1Structure, settings: &Reverb1Values) {
    let round = program.halves.iter().map(HalfLengths::total).sum::<usize>() as f64;
    let once = |seconds: f64| BASE.powf(DECAY_EXPONENT * round / (INNER_RATE * seconds));
    let bass = nearest_pair(once(settings.bass_seconds));
    let mid = nearest_pair(once(settings.mid_seconds));
    for (index, half) in halves.iter_mut().enumerate() {
        half.bass_gain = bass[index];
        half.mid_gain = mid[index];
        half.wander = Triangle::new(MODE_PERIODS[index]);
    }
}

impl HalfLengths {
    fn total(&self) -> usize {
        self.first_all_pass + self.first_delay + self.second_all_pass + self.second_delay
    }

    fn shortest_allpass(&self) -> usize {
        self.first_all_pass.min(self.second_all_pass)
    }
}

fn nearest_pair(gain: f64) -> [i32; HALVES] {
    let whole = (ONE * ONE) as f64;
    let mut nearest = [1, 1];
    let mut least = f64::MAX;
    for first in 1..ONE {
        for second in first..=ONE {
            let apart = (f64::from(first * second) / whole - gain).abs();
            if apart < least {
                least = apart;
                nearest = [first, second];
            }
        }
    }
    nearest
}

#[cfg(test)]
mod tests {
    use super::super::arithmetic::WORDS;
    use super::super::programs::PROGRAMS;
    use super::*;

    #[test]
    fn every_program_fits_the_memory() {
        for program in &PROGRAMS {
            let tank = Reverb1Tank::new(program, &Reverb1Values::for_a_test());
            let used = tank.halves[1].second_delay.end();
            assert!(used <= WORDS, "{}: {used}", program.name);
        }
    }

    #[test]
    fn every_program_reaches_the_longest_decay() {
        let longest = 70.0;
        for program in &PROGRAMS {
            let round = program.halves.iter().map(HalfLengths::total).sum::<usize>() as f64;
            let gain = f64::from(ONE - 1) / f64::from(ONE);
            let reached = DECAY_EXPONENT * round / (INNER_RATE * gain.log10());
            assert!(reached > longest, "{}: {reached}", program.name);
        }
    }
}
