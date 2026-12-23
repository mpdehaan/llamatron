// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A tape going past a head (../llamatron_designs/notes/synthesis/TAPE.md, 7): a delay whose length each turning part moves.

use std::f64::consts::{FRAC_2_PI, FRAC_PI_4, PI, TAU};

use crate::dsp::delay_line::{DelayLine, MOSTLY_LEFT};
use crate::dsp::resample::StereoPair;
use crate::dsp::smoother::EditShare;
use crate::dsp::{Biquad, Random};

/// How many times a second each part turns.
pub(crate) struct TransportRates {
    reel: f64,
    roller: f64,
    capstan: f64,
    /// The belt's turns a second, and its share of the wow.
    belt: f64,
    belt_share: f64,
}

pub(crate) static STUDIO_REEL: TransportRates =
    TransportRates { reel: 0.67, roller: 2.43, capstan: 4.85, belt: 1.0, belt_share: 0.0 };
pub(crate) static HOME_REEL: TransportRates =
    TransportRates { reel: 0.6, roller: 2.0, capstan: 7.6, belt: 1.0, belt_share: 0.0 };
pub(crate) static CASSETTE: TransportRates =
    TransportRates { reel: 0.5, roller: 1.5, capstan: 6.3, belt: 0.9, belt_share: 0.1 };
pub(crate) static PORTABLE: TransportRates =
    TransportRates { reel: 0.45, roller: 1.9, capstan: 7.6, belt: 1.1, belt_share: 0.4 };

/// The most the pitch moves, as a share of it.
const MOST_WOW: f64 = 0.03;
/// Wow at 5 is a sixth of the most.
const WOW_CURVE: f64 = 2.585;
const MOST_FLUTTER: f64 = 0.01;
const FLUTTER_CURVE: f64 = 2.0;
const REEL_SHARE: f64 = 0.65;
const ROLLER_SHARE: f64 = 0.35;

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
/// The scrape's band, how far its noise bends the pitch, and the furthest the noise goes against its usual level.
const SCRAPE_HERTZ: f64 = 65.0;
const SCRAPE_QUALITY: f64 = 0.5;
const MOST_SCRAPE: f64 = 0.012;
const SCRAPE_CURVE: f64 = 1.5;
const SCRAPE_PEAK: f64 = 3.0;
/// The level of even noise, from -1 to 1.
const NOISE_LEVEL: f64 = 0.577;
/// A catch: how often one comes at the most, how long the tape sticks and then runs to make it up, and the most it bends
/// the pitch.
const MOST_CATCHES_A_SECOND: f64 = 2.5;
const STICK_SECONDS: f64 = 0.03;
const SLIP_SECONDS: f64 = 0.09;
const MOST_CATCH: f64 = 0.06;
/// How much of its size a catch may lack.
const CATCH_SPREAD: f64 = 0.6;
/// How much of a turn the right side's wheels are from the left's.
const RIGHT_TURN: f64 = 0.03;
const SCRAPE_SEED: u64 = 23;
const LEFT_SEED: u64 = 51;
const RIGHT_SEED: u64 = 87;
const SEED_STEP: u64 = 1009;
/// How many samples the drift is worked out once for.
const DRIFT_SAMPLES: usize = 32;
const FULL_TURN: f64 = 1.0;

/// A tape going past a head.
struct TapePath {
    line: DelayLine,
    reel: Wheel,
    roller: Wheel,
    belt: Wheel,
    capstan: Wheel,
    drift: SpeedWander,
    scrape: Scrape,
    catches: StickSlip,
    /// The delay that everything moves around, in samples.
    middle: f64,
    random: Random,
    rate: f64,
    /// Whether the tape plays what comes in as it comes, nothing moving it, which a Tape with no wow and no flutter
    /// does, its line still filled so that a movement an edit starts has the tape behind it to read.
    passing: Passing,
    /// Where the delay last stood, and where an edit found the delay it replaced, which the read blends from as the
    /// edit's move runs out; a delay of none is the sound as it comes.
    last_delay: f64,
    from_delay: f64,
    edit: EditShare,
}

/// Whether a transport nothing moves plays the sound as it comes, or as late as its least delay.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Passing {
    WhenStill,
    Never,
}

/// The delay that is no delay: the sound as it comes in.
const AS_IT_COMES: f64 = 0.0;

/// A part that turns, and how far it moves the delay, in samples.
struct Wheel {
    turns_a_second: f64,
    reach: f64,
    uneven: f64,
    turn: f64,
    /// How much of a turn ahead it is heard from.
    lead: f64,
    pace: f64,
}

struct SpeedWander {
    reach: f64,
    value: f64,
    smoothed: f64,
    target: f64,
    until_moved: usize,
}

/// The tape trembling against the head.
struct Scrape {
    reach: f64,
    /// What brings the band's noise to its usual level.
    gain: f64,
    band: Biquad,
    random: Random,
}

/// The tape sticking for a moment and slipping free.
struct StickSlip {
    /// The share of samples one begins at.
    chance: f64,
    reach: f64,
    size: f64,
    seconds: f64,
}

/// How much of each kind of movement there is, from 0 to 1.
#[derive(Clone, Copy, Default)]
pub(crate) struct MotionAmounts {
    pub(crate) wow: f64,
    pub(crate) flutter: f64,
    pub(crate) uneven: f64,
    pub(crate) drift: f64,
    pub(crate) scrape: f64,
    pub(crate) catches: f64,
}

/// Both sides of a tape going past its heads.
pub(crate) struct Transports {
    left: TapePath,
    right: TapePath,
}

/// Whether the two sides of a tape move a little apart.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sway {
    Alike,
    Apart,
}

impl Transports {
    pub(crate) fn new(
        machine: &TransportRates,
        movement: &MotionAmounts,
        passing: Passing,
        rate: f64,
    ) -> Transports {
        let still = movement.wow == 0.0
            && movement.flutter == 0.0
            && movement.uneven == 0.0
            && movement.drift == 0.0
            && movement.scrape == 0.0
            && movement.catches == 0.0;
        let passing = if still { passing } else { Passing::Never };
        Transports {
            left: TapePath::new(machine, movement, passing, rate),
            right: TapePath::new(machine, movement, passing, rate),
        }
    }

    pub(crate) fn seed(&mut self, number: u64, sway: Sway) {
        let step = number * SEED_STEP;
        self.left.seed(LEFT_SEED + step);
        self.right.seed(LEFT_SEED + step);
        // Both sides pass one capstan, so they move together but for a little of it and the scrape.
        if sway == Sway::Apart {
            self.right.lead_wheels(RIGHT_TURN);
            self.right.scrape.random = Random::new(RIGHT_SEED + step);
        }
    }

    pub(crate) fn reset(&mut self) {
        self.left.line.reset();
        self.right.line.reset();
    }

    /// Go on from the transports an edit replaces, each side from where its tape, its wheels and its wander stood.
    pub(crate) fn carry(&mut self, from: &mut Transports) {
        self.left.carry(&mut from.left);
        self.right.carry(&mut from.right);
    }

    /// Copy the tape other transports hold, each side as long as this one's.
    pub(crate) fn copy_lines(&mut self, from: &Transports) {
        self.left.line.copy(&from.left.line);
        self.right.line.copy(&from.right.line);
    }

    /// One side, as a mono sound plays.
    #[inline]
    pub(crate) fn process(&mut self, input: f64) -> f64 {
        self.left.process(input)
    }

    #[inline]
    pub(crate) fn process_sides(&mut self, input: StereoPair) -> StereoPair {
        StereoPair { left: self.left.process(input.left), right: self.right.process(input.right) }
    }
}

/// How far a moving tape bends the pitch over a number of moments at a rate, each as the ratio of the pitch heard to
/// the pitch recorded: one less how far the head's delay moves in a sample.
pub(crate) fn pitch_ratios(
    machine: &TransportRates,
    movement: &MotionAmounts,
    rate: f64,
    count: usize,
) -> Vec<f64> {
    let mut path = TapePath::new(machine, movement, Passing::Never, rate);
    let mut last = path.delay();
    let ratio = |_| {
        let delay = path.delay();
        let moved = delay - last;
        last = delay;
        1.0 - moved
    };
    (0..count).map(ratio).collect()
}

impl TapePath {
    fn new(
        machine: &TransportRates,
        movement: &MotionAmounts,
        passing: Passing,
        rate: f64,
    ) -> TapePath {
        let wow = MOST_WOW * movement.wow.powf(WOW_CURVE);
        let flutter = MOST_FLUTTER * movement.flutter.powf(FLUTTER_CURVE);
        let wheel = |turns: f64, deviation: f64| Wheel {
            turns_a_second: turns,
            // A delay that swings this far bends the pitch by the deviation.
            reach: deviation / (TAU * turns) * rate,
            uneven: movement.uneven * MOST_UNEVEN,
            turn: 0.0,
            lead: 0.0,
            pace: 1.0,
        };
        let steady = 1.0 - machine.belt_share;
        let reel = wheel(machine.reel, wow * REEL_SHARE * steady);
        let roller = wheel(machine.roller, wow * ROLLER_SHARE * steady);
        let belt = wheel(machine.belt, wow * machine.belt_share);
        let capstan = wheel(machine.capstan, flutter);
        let drift = SpeedWander {
            reach: movement.drift * MOST_DRIFT_SECONDS * rate,
            value: 0.0,
            smoothed: 0.0,
            target: 0.0,
            until_moved: 0,
        };
        let scrape = Scrape::new(MOST_SCRAPE * movement.scrape.powf(SCRAPE_CURVE), rate);
        let catches = StickSlip::new(movement.catches, rate);
        let wheels = reel.reach + roller.reach + belt.reach + capstan.reach;
        let farthest = wheels + drift.reach + scrape.farthest();
        let mut transport = TapePath {
            line: DelayLine::new((LONGEST_SECONDS * rate) as usize),
            reel,
            roller,
            belt,
            capstan,
            drift,
            scrape,
            catches,
            middle: farthest + MARGIN_SECONDS * rate,
            random: Random::new(LEFT_SEED),
            rate,
            passing,
            last_delay: AS_IT_COMES,
            from_delay: AS_IT_COMES,
            edit: EditShare::settled(rate),
        };
        transport.seed(LEFT_SEED);
        transport
    }

    /// Go on from the path an edit replaces: the tape on it, where each wheel has turned to, the speed's wander, the
    /// scrape's band and draws, a catch under way and the path's own draws; how far each moves the tape is the edit's,
    /// and the read blends from where the other's delay stood as the edit's move runs out.
    fn carry(&mut self, from: &mut TapePath) {
        let mostly_old = from.edit.left() > MOSTLY_LEFT;
        self.from_delay = if mostly_old { from.from_delay } else { from.last_delay };
        self.edit.start();
        self.line.carry(&mut from.line);
        let wheels = [&mut self.reel, &mut self.roller, &mut self.belt, &mut self.capstan];
        let old_wheels = [&from.reel, &from.roller, &from.belt, &from.capstan];
        for (wheel, old) in wheels.into_iter().zip(old_wheels) {
            wheel.turn = old.turn;
        }
        let SpeedWander { value, smoothed, target, until_moved, .. } = from.drift;
        (self.drift.value, self.drift.smoothed) = (value, smoothed);
        (self.drift.target, self.drift.until_moved) = (target, until_moved);
        self.scrape.band.carry(&from.scrape.band);
        self.scrape.random = from.scrape.random.clone();
        (self.catches.size, self.catches.seconds) = (from.catches.size, from.catches.seconds);
        self.random = from.random.clone();
    }

    fn seed(&mut self, seed: u64) {
        self.random = Random::new(seed);
        self.scrape.random = Random::new(seed + SCRAPE_SEED);
        let wheels = [&mut self.reel, &mut self.roller, &mut self.belt, &mut self.capstan];
        for wheel in wheels {
            wheel.turn = self.random.uniform();
        }
    }

    fn lead_wheels(&mut self, lead: f64) {
        let wheels = [&mut self.reel, &mut self.roller, &mut self.belt, &mut self.capstan];
        for wheel in wheels {
            wheel.lead = lead;
        }
    }

    #[inline]
    fn process(&mut self, input: f64) -> f64 {
        self.line.push(input);
        let delay = if self.passing == Passing::WhenStill { AS_IT_COMES } else { self.delay() };
        let own = self.heard_at(delay, input);
        self.last_delay = delay;
        if !self.edit.is_moving() {
            return own;
        }
        let left = self.edit.next_left();
        own + (self.heard_at(self.from_delay, input) - own) * left
    }

    /// What the head plays with the tape a delay behind, the sound as it comes at a delay of none.
    #[inline]
    fn heard_at(&self, delay: f64, input: f64) -> f64 {
        if delay == AS_IT_COMES {
            input
        } else {
            self.line.read(delay)
        }
    }

    /// Where the tape now stands behind the head, every turning part moving it, in samples.
    #[inline]
    fn delay(&mut self) -> f64 {
        let mut delay = self.middle;
        delay += self.reel.sway(&mut self.random, self.rate);
        delay += self.roller.sway(&mut self.random, self.rate);
        delay += self.belt.sway(&mut self.random, self.rate);
        self.capstan.advance(&mut self.random, self.rate);
        delay += self.capstan.measured_wave();
        delay += self.drift.next(&mut self.random, self.rate);
        delay += self.scrape.next();
        delay += self.catches.next(&mut self.random, self.rate);
        delay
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
        self.reach * (TAU * (self.turn + self.lead)).sin()
    }

    #[inline]
    fn measured_wave(&self) -> f64 {
        if self.reach == 0.0 {
            return 0.0;
        }
        let mut sum = 0.0;
        for wave in 0..CAPSTAN_WAVES {
            let harmonic = (wave + 1) as f64;
            let phase = TAU * (self.turn + self.lead) * harmonic + CAPSTAN_PHASES[wave];
            sum += CAPSTAN_LEVELS[wave] * phase.cos();
        }
        self.reach * sum
    }
}

impl Scrape {
    fn new(deviation: f64, rate: f64) -> Scrape {
        // The band's share of the noise's power, which its width over the rate's half gives.
        let width = SCRAPE_HERTZ / SCRAPE_QUALITY * PI / 2.0;
        let level = NOISE_LEVEL * (2.0 * width / rate).sqrt();
        Scrape {
            reach: deviation / (TAU * SCRAPE_HERTZ) * rate,
            gain: 1.0 / level,
            band: Biquad::band_pass(SCRAPE_HERTZ, SCRAPE_QUALITY, rate),
            random: Random::new(SCRAPE_SEED),
        }
    }

    /// The furthest it moves the delay, in samples.
    fn farthest(&self) -> f64 {
        self.reach * SCRAPE_PEAK
    }

    #[inline]
    fn next(&mut self) -> f64 {
        if self.reach == 0.0 {
            return 0.0;
        }
        let noise = self.band.process(self.random.between(-1.0, 1.0)) * self.gain;
        self.reach * noise.clamp(-SCRAPE_PEAK, SCRAPE_PEAK)
    }
}

impl StickSlip {
    fn new(amount: f64, rate: f64) -> StickSlip {
        StickSlip {
            chance: amount * MOST_CATCHES_A_SECOND / rate,
            // A rise of half a cosine this high bends the pitch by the most at its middle.
            reach: amount * MOST_CATCH * STICK_SECONDS * FRAC_2_PI * rate,
            size: 0.0,
            seconds: STICK_SECONDS + SLIP_SECONDS,
        }
    }

    #[inline]
    fn next(&mut self, random: &mut Random, rate: f64) -> f64 {
        if self.reach == 0.0 {
            return 0.0;
        }
        self.seconds += 1.0 / rate;
        if self.seconds < STICK_SECONDS {
            return self.size * (1.0 - (PI * self.seconds / STICK_SECONDS).cos()) / 2.0;
        }
        let slipped = (self.seconds - STICK_SECONDS) / SLIP_SECONDS;
        if slipped < 1.0 {
            return self.size * (1.0 + (PI * slipped).cos()) / 2.0;
        }
        if random.uniform() < self.chance {
            self.seconds = 0.0;
            self.size = self.reach * (1.0 - CATCH_SPREAD * random.uniform());
        }
        0.0
    }
}

impl SpeedWander {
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
