// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of the wow and flutter (.claude/notes/synthesis/TAPE.md, 7): a delay whose length each turning part moves.

use std::f64::consts::{FRAC_PI_4, PI, TAU};

use rmpv::Value;

use super::names;
use crate::dsp::delay_line::DelayLine;
use crate::dsp::resample::Sides;
use crate::dsp::Random;
use crate::protocol::values::{is_on, number, word};

/// How many times a second each part turns.
struct Machine {
    reel: f64,
    roller: f64,
    capstan: f64,
    /// The belt's turns a second, and its share of the wow.
    belt: f64,
    belt_share: f64,
}

const STUDIO_REEL: Machine = Machine {
    reel: 0.67,
    roller: 2.43,
    capstan: 4.85,
    belt: 1.0,
    belt_share: 0.0,
};
const HOME_REEL: Machine = Machine {
    reel: 0.6,
    roller: 2.0,
    capstan: 7.6,
    belt: 1.0,
    belt_share: 0.0,
};
const CASSETTE: Machine = Machine {
    reel: 0.5,
    roller: 1.5,
    capstan: 6.3,
    belt: 0.9,
    belt_share: 0.1,
};
const PORTABLE: Machine = Machine {
    reel: 0.45,
    roller: 1.9,
    capstan: 7.6,
    belt: 1.1,
    belt_share: 0.4,
};

/// The most the pitch moves, as a share of it.
const MOST_WOW: f64 = 0.03;
/// Wow at 5 is a sixth of the most.
const WOW_CURVE: f64 = 2.585;
const MOST_FLUTTER: f64 = 0.01;
const FLUTTER_CURVE: f64 = 2.0;
const REEL_SHARE: f64 = 0.65;
const ROLLER_SHARE: f64 = 0.35;
const SETTING_TOP: f64 = 10.0;

/// The capstan's measured wave: its turn and the next two harmonics.
// After AnalogTapeModel's FlutterProcess, Jatin Chowdhury, GPL-3.0.
const CAPSTAN_WAVES: usize = 3;
// The measured levels are 230, 80 and 99, divided by 687 so that their pitch bends add up to one.
const CAPSTAN_LEVELS: [f64; CAPSTAN_WAVES] = [230.0 / 687.0, 80.0 / 687.0, 99.0 / 687.0];
const CAPSTAN_PHASES: [f64; CAPSTAN_WAVES] = [0.0, 13.0 * FRAC_PI_4, -PI / 10.0];

/// How much slower and faster an uneven turn may be.
// After Airwindows' Flutter2, Chris Johnson, MIT: each turn takes a length of its own.
const MOST_UNEVEN: f64 = 0.65;
/// The drift's pull back to its middle, its smoothing, and how far it reaches.
// The process is AnalogTapeModel's OHProcess, after Michael Hampton's ZetaCarinaeModules, GPL-3.0.
const DRIFT_PULL: f64 = 0.6;
const DRIFT_SMOOTHING_HERTZ: f64 = 0.5;
const MOST_DRIFT_SECONDS: f64 = 0.006;
const DRIFT_REACH: f64 = 2.5;
const LONGEST_SECONDS: f64 = 0.12;
const MARGIN_SECONDS: f64 = 0.0005;
const LEFT_SEED: u64 = 51;
const RIGHT_SEED: u64 = 87;
const SEED_STEP: u64 = 1009;
/// How many samples the drift is worked out once for.
const DRIFT_SAMPLES: usize = 32;
const FULL_TURN: f64 = 1.0;

pub struct WowFlutter {
    left: Transport,
    right: Transport,
    stereo: bool,
}

/// A tape going past a head.
struct Transport {
    line: DelayLine,
    reel: Wheel,
    roller: Wheel,
    belt: Wheel,
    capstan: Wheel,
    drift: Drift,
    /// The delay that everything moves around, in samples.
    middle: f64,
    random: Random,
    rate: f64,
}

/// A part that turns, and how far it moves the delay, in samples.
struct Wheel {
    turns_a_second: f64,
    reach: f64,
    uneven: f64,
    turn: f64,
    pace: f64,
}

struct Drift {
    reach: f64,
    value: f64,
    smoothed: f64,
    target: f64,
    until_moved: usize,
}

/// The settings, from 0 to 1.
struct Amounts {
    wow: f64,
    flutter: f64,
    uneven: f64,
    drift: f64,
}

impl WowFlutter {
    pub fn compiled(spec: &Value, rate: f64) -> WowFlutter {
        let share = |key: &str| (number(spec, key, 0.0) / SETTING_TOP).clamp(0.0, 1.0);
        let machine = match word(spec, names::MACHINE, names::CASSETTE) {
            names::STUDIO_REEL => &STUDIO_REEL,
            names::HOME_REEL => &HOME_REEL,
            names::PORTABLE => &PORTABLE,
            _ => &CASSETTE,
        };
        let amounts = Amounts {
            wow: MOST_WOW * share(names::WOW).powf(WOW_CURVE),
            flutter: MOST_FLUTTER * share(names::FLUTTER).powf(FLUTTER_CURVE),
            uneven: share(names::UNEVEN) * MOST_UNEVEN,
            drift: share(names::DRIFT),
        };
        WowFlutter {
            left: Transport::new(machine, &amounts, rate),
            right: Transport::new(machine, &amounts, rate),
            stereo: is_on(spec, names::STEREO),
        }
    }

    pub fn seed(&mut self, number: u64) {
        self.left.seed(LEFT_SEED + number * SEED_STEP);
        let right = if self.stereo { RIGHT_SEED } else { LEFT_SEED };
        self.right.seed(right + number * SEED_STEP);
    }

    pub fn is_stereo(&self) -> bool {
        self.stereo
    }

    pub fn reset(&mut self) {
        self.left.line.reset();
        self.right.line.reset();
    }

    #[inline]
    pub fn process(&mut self, input: f64) -> f64 {
        self.left.process(input)
    }

    #[inline]
    pub fn process_sides(&mut self, input: Sides) -> Sides {
        Sides {
            left: self.left.process(input.left),
            right: self.right.process(input.right),
        }
    }
}

impl Transport {
    fn new(machine: &Machine, amounts: &Amounts, rate: f64) -> Transport {
        let wheel = |turns: f64, deviation: f64| Wheel {
            turns_a_second: turns,
            // A delay that swings this far bends the pitch by the deviation.
            reach: deviation / (TAU * turns) * rate,
            uneven: amounts.uneven,
            turn: 0.0,
            pace: 1.0,
        };
        let steady = 1.0 - machine.belt_share;
        let reel = wheel(machine.reel, amounts.wow * REEL_SHARE * steady);
        let roller = wheel(machine.roller, amounts.wow * ROLLER_SHARE * steady);
        let belt = wheel(machine.belt, amounts.wow * machine.belt_share);
        let capstan = wheel(machine.capstan, amounts.flutter);
        let drift = Drift {
            reach: amounts.drift * MOST_DRIFT_SECONDS * rate,
            value: 0.0,
            smoothed: 0.0,
            target: 0.0,
            until_moved: 0,
        };
        let farthest = reel.reach + roller.reach + belt.reach + capstan.reach + drift.reach;
        let mut transport = Transport {
            line: DelayLine::new((LONGEST_SECONDS * rate) as usize),
            reel,
            roller,
            belt,
            capstan,
            drift,
            middle: farthest + MARGIN_SECONDS * rate,
            random: Random::new(LEFT_SEED),
            rate,
        };
        transport.seed(LEFT_SEED);
        transport
    }

    fn seed(&mut self, seed: u64) {
        self.random = Random::new(seed);
        let wheels = [
            &mut self.reel,
            &mut self.roller,
            &mut self.belt,
            &mut self.capstan,
        ];
        for wheel in wheels {
            wheel.turn = self.random.uniform();
        }
    }

    #[inline]
    fn process(&mut self, input: f64) -> f64 {
        self.line.push(input);
        let mut delay = self.middle;
        delay += self.reel.sway(&mut self.random, self.rate);
        delay += self.roller.sway(&mut self.random, self.rate);
        delay += self.belt.sway(&mut self.random, self.rate);
        self.capstan.advance(&mut self.random, self.rate);
        delay += self.capstan.measured_wave();
        delay += self.drift.next(&mut self.random, self.rate);
        self.line.read(delay)
    }
}

impl Wheel {
    /// Turn a sample's worth. Each turn may take a length of its own.
    #[inline]
    fn advance(&mut self, random: &mut Random, rate: f64) {
        self.turn += self.turns_a_second * self.pace / rate;
        if self.turn >= FULL_TURN {
            self.turn -= FULL_TURN;
            self.pace = 1.0 + self.uneven * random.between(-1.0, 1.0);
        }
    }

    #[inline]
    fn sway(&mut self, random: &mut Random, rate: f64) -> f64 {
        if self.reach == 0.0 {
            return 0.0;
        }
        self.advance(random, rate);
        self.reach * (TAU * self.turn).sin()
    }

    #[inline]
    fn measured_wave(&self) -> f64 {
        if self.reach == 0.0 {
            return 0.0;
        }
        let mut sum = 0.0;
        for wave in 0..CAPSTAN_WAVES {
            let harmonic = (wave + 1) as f64;
            let phase = TAU * self.turn * harmonic + CAPSTAN_PHASES[wave];
            sum += CAPSTAN_LEVELS[wave] * phase.cos();
        }
        self.reach * sum
    }
}

impl Drift {
    /// A wander that is always pulled back, smoothed so that the pitch never jumps.
    #[inline]
    fn next(&mut self, random: &mut Random, rate: f64) -> f64 {
        if self.reach == 0.0 {
            return 0.0;
        }
        if self.until_moved == 0 {
            self.until_moved = DRIFT_SAMPLES;
            let passed = DRIFT_SAMPLES as f64 / rate;
            self.value += (2.0 * DRIFT_PULL * passed).sqrt() * random.normal();
            self.value -= DRIFT_PULL * self.value * passed;
            let share = 1.0 - (-TAU * DRIFT_SMOOTHING_HERTZ * passed).exp();
            self.target += (self.value - self.target) * share;
        }
        self.until_moved -= 1;
        self.smoothed += (self.target - self.smoothed) / DRIFT_SAMPLES as f64;
        (self.smoothed / DRIFT_REACH).clamp(-1.0, 1.0) * self.reach
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::{sine, RATE, SECOND};

    const TONE_HERTZ: f64 = 1_000.0;
    const HEARD_SECONDS: usize = 6;

    /// The most the pitch is bent, as a share of it.
    fn bend(pairs: &[(&str, f64)], machine: &str) -> f64 {
        let mut spec = vec![(Value::from(names::MACHINE), Value::from(machine))];
        for (key, value) in pairs {
            spec.push(((*key).into(), (*value).into()));
        }
        let mut effect = WowFlutter::compiled(&Value::Map(spec), RATE);
        effect.seed(0);
        let samples: Vec<f64> = (0..HEARD_SECONDS * SECOND)
            .map(|place| effect.process(sine(TONE_HERTZ, 1.0, place)))
            .collect();
        let mut last: Option<f64> = None;
        let mut most: f64 = 0.0;
        let settled = &samples[SECOND..];
        for (place, pair) in settled.windows(llamatron_names::units::PAIR).enumerate() {
            if pair[0] < 0.0 && pair[1] >= 0.0 {
                let exact = place as f64 + pair[0] / (pair[0] - pair[1]);
                if let Some(last) = last {
                    let hertz = RATE / (exact - last);
                    most = most.max((hertz / TONE_HERTZ - 1.0).abs());
                }
                last = Some(exact);
            }
        }
        most
    }

    #[test]
    fn wow_is_as_deep_on_every_machine() {
        let full = [(names::WOW, SETTING_TOP)];
        for machine in [
            names::STUDIO_REEL,
            names::HOME_REEL,
            names::CASSETTE,
            names::PORTABLE,
        ] {
            let bent = bend(&full, machine);
            let (least, most) = (0.018, 0.036);
            assert!((least..most).contains(&bent), "{machine}: {bent}");
        }
    }

    #[test]
    fn nothing_moves_at_zero_and_every_amount_moves_the_pitch() {
        let still = 0.0005;
        assert!(bend(&[], names::CASSETTE) < still);
        let half = 5.0;
        for key in [names::WOW, names::FLUTTER, names::DRIFT] {
            assert!(bend(&[(key, half)], names::CASSETTE) > still, "{key}");
        }
    }
}
