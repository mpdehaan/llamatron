// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of the rotary speaker (.claude/notes/synthesis/EFFECTS_RESEARCH.md, 6): each rotor is a source that moves
//! toward and away from each microphone, and points at it and away.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use rmpv::Value;

use super::names;
use crate::dsp::delay_line::DelayLine;
use crate::dsp::resample::Sides;
use crate::dsp::saturation::SmoothTanh;
use crate::dsp::{Biquad, DECIBELS_A_DECADE, DECIBEL_BASE};
use crate::protocol::values::{number, word};

const SPEED_OF_SOUND: f64 = 340.0;
const CROSSOVER_HERTZ: f64 = 800.0;
const SPLIT_SECTIONS: usize = 4;
/// The Qs of an eighth-order Linkwitz-Riley pair, steep so that the two rotors share few tones.
const SPLIT_QUALITIES: [f64; SPLIT_SECTIONS] = [0.541_196_1, 1.306_563, 0.541_196_1, 1.306_563];
/// Below this the drum is too small to aim the sound.
const AIMED_HERTZ: f64 = 200.0;
const SECONDS_A_MINUTE: f64 = 60.0;

/// A rotor's speeds and inertia.
// After setBfree's b_whirl/whirl.c, GPL-2.0-or-later.
struct RotorSpec {
    slow_rpm: f64,
    fast_rpm: f64,
    speed_up_seconds: f64,
    slow_down_seconds: f64,
    radius: f64,
    /// Which way it turns.
    turn: f64,
    /// The reflections' extra delays, in samples at the rate they were measured at.
    reflections: [f64; REFLECTIONS],
}

impl RotorSpec {
    fn turns_a_second(&self, speed: Speed) -> f64 {
        match speed {
            Speed::Stop => 0.0,
            Speed::Slow => self.slow_rpm / SECONDS_A_MINUTE,
            Speed::Fast => self.fast_rpm / SECONDS_A_MINUTE,
        }
    }
}

/// How near its speed, in turns a second, a rotor has reached it.
const SETTLED_TURNS: f64 = 0.02;
const REFLECTIONS: usize = 4;
const REFLECTION_RATE: f64 = 22_100.0;
const HORN: RotorSpec = RotorSpec {
    slow_rpm: 40.32,
    fast_rpm: 423.36,
    speed_up_seconds: 0.161,
    slow_down_seconds: 0.321,
    radius: 0.192,
    turn: 1.0,
    reflections: [12.0, 53.0, 106.0, 116.0],
};
const DRUM: RotorSpec = RotorSpec {
    slow_rpm: 36.0,
    fast_rpm: 357.3,
    speed_up_seconds: 4.127,
    slow_down_seconds: 1.371,
    radius: 0.22,
    turn: -1.0,
    reflections: [36.0, 79.0, 116.0, 123.0],
};
/// How loud each reflection is, and how far round the cabinet it sees the rotor from.
// Together they stay under the direct sound of a rotor turned away, so that no tone is ever cancelled.
const REFLECTION_LEVELS: [f64; REFLECTIONS] = [0.07, 0.055, 0.04, 0.03];
const REFLECTION_ANGLES: [f64; REFLECTIONS] = [FRAC_PI_2, PI, -FRAC_PI_2, PI];
const REFLECTION_HERTZ: f64 = 3_500.0;

/// How a rotor's sound changes as it turns away: its level, and how dull it is.
struct Aim {
    away_level: f64,
    away_hertz: f64,
}
const HORN_AIM: Aim = Aim {
    away_level: 0.36,
    away_hertz: 2_500.0,
};
const DRUM_AIM: Aim = Aim {
    away_level: 0.5,
    away_hertz: 900.0,
};

const NEAREST_METERS: f64 = 0.35;
const FARTHEST_METERS: f64 = 3.5;
const SETTING_TOP: f64 = 10.0;
/// The balance's reach, in decibels, and the widest angle of each microphone.
const BALANCE_DECIBELS: f64 = 12.0;
const WIDEST: f64 = FRAC_PI_2;
/// How hard the amplifier is pushed at full volume, and its lean.
const MOST_DRIVE: f64 = 14.0;
const LEAST_DRIVE: f64 = 0.4;
const LEAN: f64 = 0.18;
const FAST_FROM: f64 = 64.0;
const LONGEST_SECONDS: f64 = 0.02;
/// The shortest path, in samples, which leaves room to read between samples.
const LEAST_DELAY: f64 = 2.0;
/// How many samples the geometry is worked out once for.
const CONTROL_SAMPLES: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Speed {
    Stop,
    Slow,
    Fast,
}

impl Speed {
    fn named(name: &str) -> Speed {
        match name {
            names::STOP => Speed::Stop,
            names::FAST => Speed::Fast,
            _ => Speed::Slow,
        }
    }
}

pub struct Rotary {
    speed: Speed,
    cc: Option<usize>,
    speed_at_zero: Speed,
    amplifier: Amplifier,
    crossover: Split,
    aimed: Split,
    /// What the drum is too small to aim, as late as the drum's own sound is.
    around: DelayLine,
    around_delay: f64,
    horn: Rotor,
    drum: Rotor,
    horn_level: f64,
    drum_level: f64,
}

/// A steep split into two bands that add up flat.
struct Split {
    low: [Biquad; SPLIT_SECTIONS],
    high: [Biquad; SPLIT_SECTIONS],
}

struct Bands {
    low: f64,
    high: f64,
}

impl Split {
    fn new(hertz: f64, rate: f64) -> Split {
        Split {
            low: SPLIT_QUALITIES.map(|quality| Biquad::low_pass(hertz, quality, rate)),
            high: SPLIT_QUALITIES.map(|quality| Biquad::high_pass(hertz, quality, rate)),
        }
    }

    fn reset(&mut self) {
        for filter in self.low.iter_mut().chain(self.high.iter_mut()) {
            filter.reset();
        }
    }

    #[inline]
    fn process(&mut self, input: f64) -> Bands {
        let mut bands = Bands {
            low: input,
            high: input,
        };
        for (low, high) in self.low.iter_mut().zip(self.high.iter_mut()) {
            bands.low = low.process(bands.low);
            bands.high = high.process(bands.high);
        }
        bands
    }
}

struct Amplifier {
    drive: f64,
    saturation: SmoothTanh,
}

/// Where a microphone stands, as an angle from straight ahead.
#[derive(Clone, Copy)]
struct Microphones {
    distance: f64,
    angle: f64,
}

/// What one path to a microphone is like now, and how it changes a sample.
#[derive(Clone, Copy, Default)]
struct Path {
    delay: f64,
    delay_step: f64,
    level: f64,
    level_step: f64,
}

/// A microphone's hearing of one rotor.
struct Hearing {
    angle: f64,
    direct: Path,
    /// How bright the direct sound is, from dull to whole.
    brightness: f64,
    reflected: [Path; REFLECTIONS],
    dull: f64,
    dark: f64,
}

struct Rotor {
    spec: &'static RotorSpec,
    aim: &'static Aim,
    distance: f64,
    line: DelayLine,
    angle: f64,
    turns_a_second: f64,
    until_worked_out: usize,
    left: Hearing,
    right: Hearing,
    dull_share: f64,
    dark_share: f64,
    rate: f64,
}

impl Rotary {
    pub fn compiled(spec: &Value, rate: f64) -> Rotary {
        let share = |key: &str| number(spec, key, 0.0) / SETTING_TOP;
        let distance = NEAREST_METERS
            * (FARTHEST_METERS / NEAREST_METERS).powf(share(names::DISTANCE).clamp(0.0, 1.0));
        let microphones = Microphones {
            distance,
            angle: share(names::WIDTH).clamp(0.0, 1.0) * WIDEST,
        };
        let cc = number(spec, names::SPEED_CC, 0.0) as usize;
        let balance = share(names::BALANCE) * BALANCE_DECIBELS / 2.0;
        let volume = share(names::VOLUME).clamp(0.0, 1.0);
        let speed = match cc {
            0 => Speed::named(word(spec, names::SPEED, names::SLOW)),
            _ => Speed::Slow,
        };
        let mut horn = Rotor::new(&HORN, &HORN_AIM, microphones, rate);
        let mut drum = Rotor::new(&DRUM, &DRUM_AIM, microphones, rate);
        horn.turns_a_second = HORN.turns_a_second(speed);
        drum.turns_a_second = DRUM.turns_a_second(speed);
        Rotary {
            speed,
            cc: (cc != 0).then_some(cc),
            speed_at_zero: Speed::named(word(spec, names::CC_AT_ZERO, names::SLOW)),
            amplifier: Amplifier {
                drive: LEAST_DRIVE + (MOST_DRIVE - LEAST_DRIVE) * volume * volume,
                saturation: SmoothTanh::default(),
            },
            crossover: Split::new(CROSSOVER_HERTZ, rate),
            aimed: Split::new(AIMED_HERTZ, rate),
            around: DelayLine::new((LONGEST_SECONDS * rate) as usize),
            around_delay: DRUM.radius / SPEED_OF_SOUND * rate + LEAST_DELAY,
            horn,
            drum,
            horn_level: DECIBEL_BASE.powf(balance / DECIBELS_A_DECADE),
            drum_level: DECIBEL_BASE.powf(-balance / DECIBELS_A_DECADE),
        }
    }

    pub fn set_control(&mut self, number: usize, value: f64) {
        if self.cc != Some(number) {
            return;
        }
        self.speed = if value >= FAST_FROM {
            Speed::Fast
        } else if value >= 1.0 {
            Speed::Slow
        } else {
            self.speed_at_zero
        };
    }

    /// Go on turning from where another's rotors are, as an edit swaps an instrument's sound.
    pub fn carry(&mut self, from: &Rotary) {
        if self.cc.is_some() && self.cc == from.cc {
            self.speed = from.speed;
        }
        self.horn.carry(&from.horn);
        self.drum.carry(&from.drum);
    }

    /// How many samples the rotors take to reach their speed, so that they go on changing speed in silence.
    pub fn tail_samples(&self) -> usize {
        let settling = |rotor: &Rotor| rotor.settling_seconds(self.speed) * rotor.rate;
        settling(&self.horn).max(settling(&self.drum)) as usize
    }

    pub fn reset(&mut self) {
        self.crossover.reset();
        self.aimed.reset();
        self.around.reset();
        self.horn.reset();
        self.drum.reset();
    }

    #[inline]
    pub fn process(&mut self, input: Sides) -> Sides {
        let amplified = self.amplifier.process((input.left + input.right) / 2.0);
        let halves = self.crossover.process(amplified);
        let bass = self.aimed.process(halves.low);
        self.around.push(bass.low);
        let around = self.around.read(self.around_delay);
        let horn = self.horn.process(halves.high, self.speed);
        let drum = self.drum.process(bass.high, self.speed);
        Sides {
            left: horn.left * self.horn_level + (drum.left + around) * self.drum_level,
            right: horn.right * self.horn_level + (drum.right + around) * self.drum_level,
        }
    }
}

impl Amplifier {
    #[inline]
    fn process(&mut self, input: f64) -> f64 {
        let pushed = self.saturation.process(input * self.drive + LEAN) - LEAN.tanh();
        pushed * (1.0 + self.drive * self.drive).sqrt() / self.drive
    }
}

impl Rotor {
    fn new(
        spec: &'static RotorSpec,
        aim: &'static Aim,
        microphones: Microphones,
        rate: f64,
    ) -> Rotor {
        let mut rotor = Rotor {
            spec,
            aim,
            distance: microphones.distance,
            line: DelayLine::new((LONGEST_SECONDS * rate) as usize),
            angle: 0.0,
            turns_a_second: spec.slow_rpm / SECONDS_A_MINUTE,
            until_worked_out: 0,
            left: Hearing::new(-microphones.angle),
            right: Hearing::new(microphones.angle),
            dull_share: one_pole_share(aim.away_hertz, rate),
            dark_share: one_pole_share(REFLECTION_HERTZ, rate),
            rate,
        };
        rotor.settle();
        rotor
    }

    fn reset(&mut self) {
        self.line.reset();
        for hearing in [&mut self.left, &mut self.right] {
            hearing.dull = 0.0;
            hearing.dark = 0.0;
        }
    }

    /// Put each path where it is, with nothing to move from.
    fn settle(&mut self) {
        self.work_out();
        for hearing in [&mut self.left, &mut self.right] {
            hearing.direct.settle();
            for path in hearing.reflected.iter_mut() {
                path.settle();
            }
        }
    }

    #[inline]
    fn process(&mut self, input: f64, speed: Speed) -> Sides {
        if self.until_worked_out == 0 {
            self.turn(speed);
            self.work_out();
            self.until_worked_out = CONTROL_SAMPLES;
        }
        self.until_worked_out -= 1;
        self.line.push(input);
        Sides {
            left: self.left.hear(&self.line, self.dull_share, self.dark_share),
            right: self
                .right
                .hear(&self.line, self.dull_share, self.dark_share),
        }
    }

    /// The time constant of a change toward a speed.
    fn seconds_to_change(&self, target: f64) -> f64 {
        if target > self.turns_a_second {
            self.spec.speed_up_seconds
        } else {
            self.spec.slow_down_seconds
        }
    }

    fn settling_seconds(&self, speed: Speed) -> f64 {
        let target = self.spec.turns_a_second(speed);
        let apart = (target - self.turns_a_second).abs().max(SETTLED_TURNS);
        self.seconds_to_change(target) * (apart / SETTLED_TURNS).ln()
    }

    fn carry(&mut self, from: &Rotor) {
        self.angle = from.angle;
        self.turns_a_second = from.turns_a_second;
        self.settle();
    }

    /// Turn the rotor, which takes its time to change speed.
    fn turn(&mut self, speed: Speed) {
        let target = self.spec.turns_a_second(speed);
        let seconds = self.seconds_to_change(target);
        let passed = CONTROL_SAMPLES as f64 / self.rate;
        self.turns_a_second += (target - self.turns_a_second) * (1.0 - (-passed / seconds).exp());
        if (target - self.turns_a_second).abs() < SETTLED_TURNS {
            self.turns_a_second = target;
        }
        self.angle += self.spec.turn * TAU * self.turns_a_second * passed;
        self.angle %= TAU;
    }

    fn work_out(&mut self) {
        let scene = Scene {
            spec: self.spec,
            aim: self.aim,
            distance: self.distance,
            angle: self.angle,
            rate: self.rate,
        };
        self.left.work_out(&scene);
        self.right.work_out(&scene);
    }
}

/// Where a rotor is now.
struct Scene {
    spec: &'static RotorSpec,
    aim: &'static Aim,
    distance: f64,
    angle: f64,
    rate: f64,
}

impl Scene {
    /// How far the rotor's mouth is from a microphone at an angle.
    fn distance_to(&self, angle: f64) -> f64 {
        let (distance, radius) = (self.distance, self.spec.radius);
        let apart = 2.0 * distance * radius * (self.angle - angle).cos();
        (distance * distance + radius * radius - apart).sqrt()
    }

    /// How squarely the mouth faces a microphone at an angle, from 0 to 1.
    fn facing(&self, angle: f64) -> f64 {
        (1.0 + (self.angle - angle).cos()) / 2.0
    }

    /// The delay to a microphone, in samples, without what is the same all the way round.
    fn delay_to(&self, angle: f64) -> f64 {
        let nearest = self.distance - self.spec.radius;
        (self.distance_to(angle) - nearest) / SPEED_OF_SOUND * self.rate + LEAST_DELAY
    }

    /// The level at a microphone, against one at the cabinet's middle.
    fn level_at(&self, angle: f64) -> f64 {
        let aimed = self.aim.away_level + (1.0 - self.aim.away_level) * self.facing(angle);
        aimed * self.distance / self.distance_to(angle)
    }
}

impl Hearing {
    fn new(angle: f64) -> Hearing {
        Hearing {
            angle,
            direct: Path::default(),
            brightness: 1.0,
            reflected: [Path::default(); REFLECTIONS],
            dull: 0.0,
            dark: 0.0,
        }
    }

    fn work_out(&mut self, scene: &Scene) {
        self.direct
            .head_for(scene.delay_to(self.angle), scene.level_at(self.angle));
        self.brightness = scene.facing(self.angle);
        for (index, path) in self.reflected.iter_mut().enumerate() {
            let angle = self.angle + REFLECTION_ANGLES[index];
            let extra = scene.spec.reflections[index] * scene.rate / REFLECTION_RATE;
            let level = scene.level_at(angle) * REFLECTION_LEVELS[index];
            path.head_for(scene.delay_to(angle) + extra, level);
        }
    }

    #[inline]
    fn hear(&mut self, line: &DelayLine, dull_share: f64, dark_share: f64) -> f64 {
        let direct = self.direct.read(line);
        self.dull += (direct - self.dull) * dull_share;
        let aimed = self.dull + (direct - self.dull) * self.brightness;
        let mut reflected = 0.0;
        for path in self.reflected.iter_mut() {
            reflected += path.read(line);
        }
        self.dark += (reflected - self.dark) * dark_share;
        aimed + self.dark
    }
}

impl Path {
    fn head_for(&mut self, delay: f64, level: f64) {
        self.delay_step = (delay - self.delay) / CONTROL_SAMPLES as f64;
        self.level_step = (level - self.level) / CONTROL_SAMPLES as f64;
    }

    fn settle(&mut self) {
        self.delay += self.delay_step * CONTROL_SAMPLES as f64;
        self.level += self.level_step * CONTROL_SAMPLES as f64;
        self.delay_step = 0.0;
        self.level_step = 0.0;
    }

    #[inline]
    fn read(&mut self, line: &DelayLine) -> f64 {
        self.delay += self.delay_step;
        self.level += self.level_step;
        line.read(self.delay) * self.level
    }
}

fn one_pole_share(hertz: f64, rate: f64) -> f64 {
    1.0 - (-TAU * hertz / rate).exp()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::{decibels, rms, sine, RATE, SECOND, TENTH_SECOND};

    const TONE_HERTZ: f64 = 2_000.0;
    const TONES: [f64; 6] = [300.0, 440.0, 600.0, 1_200.0, 2_000.0, 3_000.0];

    fn rotary(pairs: &[(&str, Value)]) -> Rotary {
        let (distance, width) = (4.0, 7.0);
        let mut spec = vec![
            (Value::from(names::VOLUME), Value::from(1.0)),
            (names::DISTANCE.into(), Value::from(distance)),
            (names::WIDTH.into(), Value::from(width)),
        ];
        for (key, value) in pairs {
            spec.push(((*key).into(), value.clone()));
        }
        Rotary::compiled(&Value::Map(spec), RATE)
    }

    fn played(rotary: &mut Rotary, seconds: usize) -> (Vec<f32>, Vec<f32>) {
        let (mut left, mut right) = (Vec::new(), Vec::new());
        let half = 0.5;
        for place in 0..seconds * SECOND {
            let sample = sine(TONE_HERTZ, half, place);
            let sides = Sides {
                left: sample,
                right: sample,
            };
            let out = rotary.process(sides);
            left.push(out.left as f32);
            right.push(out.right as f32);
        }
        (left, right)
    }

    #[test]
    fn a_stopped_cabinet_is_still_from_the_start() {
        let mut rotary = rotary(&[(names::SPEED, names::STOP.into())]);
        let (left, _) = played(&mut rotary, 1);
        let (early, late) = (
            &left[TENTH_SECOND..TENTH_SECOND + TENTH_SECOND],
            &left[SECOND - TENTH_SECOND..],
        );
        let moved = decibels(rms(early) / rms(late));
        let still = 0.05;
        assert!(moved.abs() < still, "{moved}");
    }

    #[test]
    fn rotors_stopped_while_turning_coast_to_rest_within_the_tail() {
        let turning = rotary(&[(names::SPEED, names::FAST.into())]);
        let mut stopped = rotary(&[(names::SPEED, names::STOP.into())]);
        stopped.carry(&turning);
        assert!(stopped.drum.turns_a_second > 1.0);
        let tail = stopped.tail_samples();
        for _ in 0..tail + SECOND {
            let _ = stopped.process(Sides::default());
        }
        assert_eq!(stopped.horn.turns_a_second, 0.0);
        assert_eq!(stopped.drum.turns_a_second, 0.0);
        assert_eq!(stopped.tail_samples(), 0);
    }

    #[test]
    fn the_horn_takes_less_time_to_speed_up_than_the_drum() {
        let slow = rotary(&[]);
        let mut rotary = rotary(&[(names::SPEED, names::FAST.into())]);
        rotary.carry(&slow);
        let _ = played(&mut rotary, 1);
        let reached = |rotor: &Rotor| rotor.turns_a_second * SECONDS_A_MINUTE / rotor.spec.fast_rpm;
        let (nearly_there, not_yet) = (0.95, 0.5);
        assert!(reached(&rotary.horn) > nearly_there);
        assert!(reached(&rotary.drum) < not_yet);
    }

    #[test]
    fn it_bends_the_pitch_by_the_speed_of_the_horns_mouth() {
        let mut rotary = rotary(&[(names::SPEED, names::FAST.into())]);
        let _ = played(&mut rotary, 1);
        // A delay that grows by a share of a sample a sample lowers the pitch by that share.
        let mut most_bent: f64 = 0.0;
        for _ in 0..SECOND {
            let _ = rotary.process(Sides::default());
            most_bent = most_bent.max(rotary.horn.left.direct.delay_step.abs());
        }
        let (least, most) = (0.02, 0.028);
        assert!((least..most).contains(&most_bent), "{most_bent}");
    }

    /// The quietest and the loudest a held tone gets as the rotors turn, in decibels.
    fn range_of_tone(hertz: f64) -> f64 {
        let mut rotary = rotary(&[]);
        let seconds = 3;
        let piece = 1_200;
        let half = 0.5;
        let left: Vec<f32> = (0..seconds * SECOND)
            .map(|place| sine(hertz, half, place))
            .map(|sample| {
                let sides = Sides {
                    left: sample,
                    right: sample,
                };
                rotary.process(sides).left as f32
            })
            .collect();
        let levels = left[TENTH_SECOND..]
            .chunks_exact(piece)
            .map(|chunk| decibels(rms(chunk)));
        let (mut least, mut most) = (f64::MAX, f64::MIN);
        for level in levels {
            least = least.min(level);
            most = most.max(level);
        }
        most - least
    }

    #[test]
    fn no_tone_away_from_the_crossover_is_cancelled_as_the_rotors_turn() {
        let deepest = 24.0;
        for hertz in TONES {
            let range = range_of_tone(hertz);
            assert!(range < deepest, "{hertz} Hz moves {range:.1} dB");
        }
    }

    #[test]
    fn its_two_sides_differ_and_stay_bounded() {
        let mut rotary = rotary(&[]);
        let (left, right) = played(&mut rotary, 1);
        let apart: Vec<f32> = left.iter().zip(&right).map(|(a, b)| a - b).collect();
        let (least, loudest) = (0.05, 2.0);
        assert!(rms(&apart) > least);
        assert!(left.iter().all(|sample| sample.abs() < loudest));
    }

    #[test]
    fn a_cc_picks_the_speed_once_one_arrives() {
        let (wheel, other) = (1, 7);
        let mut rotary = rotary(&[
            (names::SPEED, names::FAST.into()),
            (names::SPEED_CC, Value::from(wheel as f64)),
            (names::CC_AT_ZERO, names::STOP.into()),
        ]);
        assert_eq!(rotary.speed, Speed::Slow);
        let (top, middle) = (127.0, 63.0);
        rotary.set_control(other, top);
        assert_eq!(rotary.speed, Speed::Slow);
        rotary.set_control(wheel, FAST_FROM);
        assert_eq!(rotary.speed, Speed::Fast);
        rotary.set_control(wheel, middle);
        assert_eq!(rotary.speed, Speed::Slow);
        rotary.set_control(wheel, 0.0);
        assert_eq!(rotary.speed, Speed::Stop);
    }
}
