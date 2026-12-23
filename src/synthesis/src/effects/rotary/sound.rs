// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of the rotary speaker (../llamatron_designs/notes/synthesis/EFFECTS_RESEARCH.md, 6): each rotor is a source that moves
//! toward and away from each microphone, and points at it and away.

use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, TAU};

use llamatron_core::editing::described::HasSettings;

use super::settings::RotaryEffect;
use super::{constants, ACCELERATION, BALANCE, DISTANCE, DRIVE, DRUM_SPEED, SPEED, WIDTH};
use crate::dsp::delay_line::DelayLine;
use crate::dsp::oversample::Halfband;
use crate::dsp::resample::StereoPair;
use crate::dsp::saturation::{AntialiasedCurve, SmoothTanh, SOFT_LIMIT};
use crate::dsp::smoother::{Smoother, GLIDE_SECONDS};
use crate::dsp::{Biquad, Random, DECIBELS_A_DECADE, DECIBEL_BASE, PERCENT};

const SPEED_OF_SOUND: f64 = 340.0;
/// The cabinet's passive crossover, 12 dB an octave, so that the octave round it comes from both rotors at once, each
/// turning at its own speed and its own way.
const CROSSOVER_HERTZ: f64 = 800.0;
const SPLIT_SECTIONS: usize = 1;
/// A second-order Linkwitz-Riley pair: each half a Q of a half, the high half's polarity reversed, so that the two
/// add up flat where they overlap instead of digging a notch at the crossover.
const SPLIT_QUALITIES: [f64; SPLIT_SECTIONS] = [0.5];
/// Below this the drum is too small to aim the sound.
const AIMED_HERTZ: f64 = 200.0;

/// A peak of the horn's own voice: its center, its Q and its lift in decibels.
struct Resonance {
    hertz: f64,
    quality: f64,
    decibels: f64,
}

/// The horn's own voice, llamatron's own figures after the shape the measured horn's average response has (Smith,
/// Serafin, Abel and Berners, DAFx 2002, its Figure 12): little below about 500 Hz, a band of peaks from 1 to 4 kHz, a
/// steep fall above about 6 kHz, which keeps an overdriven amplifier's harmonics from fizzing.
const HORN_LOW_CUT_HERTZ: f64 = 500.0;
const HORN_RESONANCES: [Resonance; 3] = [
    Resonance { hertz: 1_200.0, quality: 2.0, decibels: 4.0 },
    Resonance { hertz: 2_400.0, quality: 2.5, decibels: 3.0 },
    Resonance { hertz: 3_600.0, quality: 3.0, decibels: 2.0 },
];
const HORN_TOP_HERTZ: f64 = 6_000.0;
/// The Qs of a fourth-order Butterworth low pass, the horn's steep top.
const HORN_TOP_QUALITIES: [f64; 2] = [0.541_196_1, 1.306_563];
/// The woofer's own top, and the cabinet's box resonance under it.
const WOOFER_TOP_HERTZ: f64 = 1_000.0;
const BOX_RESONANCE: Resonance = Resonance { hertz: 100.0, quality: 1.5, decibels: 2.5 };
const SECONDS_A_MINUTE: f64 = 60.0;

/// A rotor's speeds and inertia.
// After setBfree's b_whirl/whirl.c, GPL-2.0-or-later.
struct RotorSpec {
    slow_rpm: f64,
    fast_rpm: f64,
    speed_up_seconds: f64,
    slow_down_seconds: f64,
    /// The most its speed changes in a second, in turns a second, as its motor's torque against its inertia allows,
    /// so that a speed-up starts as a straight ramp, its belt slipping, before it settles; and how long it takes to
    /// coast to a stop on friction alone, longer than a slow-down, where the slow motor brakes.
    torque: f64,
    coast_seconds: f64,
    radius: f64,
    /// The radius its Doppler moves by: the horn's mouth's own, a drum's a quarter of its own, since a drum's sound
    /// leaves the whole port and barely bends in pitch.
    doppler_radius: f64,
    /// How its direct sound is read from its delay: the horn's finely, since its high tones move fast; the drum's by
    /// the cubic, which is true enough for its low ones.
    direct_read: DirectRead,
    /// Which way it turns.
    turn: f64,
    /// The reflections' extra delays, in samples at the rate they were measured at.
    reflections: [f64; REFLECTIONS],
    /// How loud each reflection is, -8 to -14 dB under the direct sound. The horn's are loud, since its many copies at
    /// their own Doppler phases are where the cabinet's chorus comes from (Smith et al., DAFx 2002); the drum's are at
    /// the quiet end, since at the bass's long wavelengths they only pull its two sides apart.
    reflection_levels: [f64; REFLECTIONS],
}

impl RotorSpec {
    fn turns_a_second(&self, speed: RotorSpeed) -> f64 {
        match speed {
            RotorSpeed::Stop => 0.0,
            RotorSpeed::Slow => self.slow_rpm / SECONDS_A_MINUTE,
            RotorSpeed::Fast => self.fast_rpm / SECONDS_A_MINUTE,
        }
    }
}

/// How near its speed, in turns a second, a rotor has reached it.
const SETTLED_TURNS: f64 = 0.02;
/// The speed a stopping rotor creeps at, in turns a second, until it comes to rest facing forward between the
/// microphones, as a braked cabinet's horn does, so that a stop never leaves the sound dull.
const CREEP_TURNS: f64 = 0.25;
const REST_ANGLE: f64 = 0.0;
/// Each rotor a unit of its own, seeded by the instrument: its speeds off the book's by up to a share, a slow wander of
/// its speed of about half a percent, stepped at the control rate, and a once-a-turn ripple of a belt's seam or a
/// rotor slightly out of balance, stronger while it changes speed.
const SPEED_SPREAD: f64 = 0.02;
const WANDER_STEP: f64 = 0.0005;
const WANDER_PULL: f64 = 0.002;
const RIPPLE: f64 = 0.01;
/// How far Acceleration moves the rotors' times, as a power of this ratio from its middle: four times quicker at its
/// top, four times slower at its bottom.
const ACCELERATION_REACH: f64 = 4.0;
/// Acceleration's middle, as a share of its range, where the rotors keep their own times.
const ACCELERATION_MIDDLE: f64 = 0.5;
const REFLECTIONS: usize = 4;
const REFLECTION_RATE: f64 = 22_100.0;
const HORN: RotorSpec = RotorSpec {
    slow_rpm: 40.32,
    fast_rpm: 423.36,
    speed_up_seconds: 0.161,
    slow_down_seconds: 0.321,
    torque: 20.0,
    coast_seconds: 1.2,
    radius: 0.192,
    doppler_radius: 0.192,
    direct_read: DirectRead::Fine,
    turn: 1.0,
    reflections: [12.0, 53.0, 106.0, 116.0],
    reflection_levels: [0.4, 0.3, 0.25, 0.2],
};
const DRUM: RotorSpec = RotorSpec {
    slow_rpm: 36.0,
    fast_rpm: 357.3,
    speed_up_seconds: 4.127,
    slow_down_seconds: 1.371,
    torque: 0.9,
    coast_seconds: 5.0,
    radius: 0.22,
    doppler_radius: 0.055,
    direct_read: DirectRead::Cubic,
    turn: -1.0,
    reflections: [36.0, 79.0, 116.0, 123.0],
    reflection_levels: [0.2; REFLECTIONS],
};
/// The reflections see the rotor from uneven angles, 70, 155, 205 and 290 degrees, so that their pitch movements
/// spread apart, each through a one-pole of its own, darker for the longer paths.
const REFLECTION_ANGLES: [f64; REFLECTIONS] = [1.221_730_5, 2.705_260_3, 3.577_924_9, 5.061_454_8];
const REFLECTION_HERTZ: [f64; REFLECTIONS] = [4_000.0, 3_000.0, 2_400.0, 1_800.0];
/// How much of the direct path's Doppler swing a reflection has, an image standing farther off.
const IMAGE_SWING: f64 = 0.7;
/// How much of the reflections and the cabinet's diffuse sound the microphones hear, from the nearest Distance to the
/// farthest: near is dry and throbbing, far is wide and calm.
const NEAR_REFLECTED: f64 = 0.6;
const FAR_REFLECTED: f64 = 1.2;
const NEAR_DIFFUSE: f64 = 0.15;
const FAR_DIFFUSE: f64 = 0.6;
/// The cabinet's own small diffuse box: four short lines of mutually prime lengths, in milliseconds, mixed by a
/// lossless matrix, decaying in this many seconds, each darkened by a one-pole.
const BOX_LINES: usize = 4;
const BOX_MILLISECONDS: [f64; BOX_LINES] = [2.3, 3.7, 5.9, 8.3];
const BOX_DECAY_SECONDS: f64 = 0.09;
const BOX_DAMPING_HERTZ: f64 = 5_000.0;
/// Under this the box is too small to hold a diffuse sound, its modes too few, so its feed has no bass.
const BOX_LOWEST_HERTZ: f64 = 400.0;
const BASS_STEPS: usize = 2;
const SIDES: usize = 2;
const LEFT: usize = 0;
const RIGHT: usize = 1;
const MILLISECONDS_A_SECOND: f64 = 1_000.0;
/// Sixty decibels, the fall a decay time measures.
const DECAY_DECIBELS: f64 = 60.0;

/// How a rotor's sound changes as it turns away: its level, and how dull it is.
/// The level is its floor plus the rest by how squarely it faces, raised to a power, so that a horn's level is a bump
/// once a turn on a quiet floor, as the measured horn's is (Smith et al., DAFx 2002, Figure 8), not a sine; its
/// brightness narrows by a higher power, so that its highs fall away faster than its lows as it turns, as its beam
/// narrows with pitch. A drum, too large a mouth for its wavelengths, throbs: a wide lobe, darker as it turns away.
struct RotorDirectivity {
    away_level: f64,
    level_power: i32,
    away_hertz: f64,
    brightness_power: i32,
}
const HORN_AIM: RotorDirectivity =
    RotorDirectivity { away_level: 0.4, level_power: 2, away_hertz: 2_500.0, brightness_power: 4 };
const DRUM_AIM: RotorDirectivity =
    RotorDirectivity { away_level: 0.55, level_power: 1, away_hertz: 400.0, brightness_power: 1 };
/// The share of the horn's sound that leaks from its driver straight out, turned with nothing, about 20 dB down, which
/// keeps something steady in the image while the horn faces away.
const HORN_LEAK: f64 = 0.1;

const NEAREST_METERS: f64 = 0.35;
const FARTHEST_METERS: f64 = 3.5;
/// The balance's reach, in decibels, and the widest angle of each microphone.
const BALANCE_DECIBELS: f64 = 12.0;
const WIDEST: f64 = FRAC_PI_2;
/// The drum's microphones' angle as a share of the horn's.
const DRUM_WIDTH_SHARE: f64 = 1.0 / 3.0;
/// How hard the amplifier is pushed at full volume, and its lean.
const MOST_DRIVE: f64 = 14.0;
const LEAST_DRIVE: f64 = 0.4;
const LEAN: f64 = 0.18;
/// The share of the drive, as a power, the preamp takes; the push-pull stage takes the rest.
const PREAMP_SHARE: f64 = 0.7;
/// The amplifier's curves run at this many times the rate, so that their harmonics fold back far less.
const OVERSAMPLING: f64 = 2.0;
/// The tilt between the stages: a coupling capacitor's gentle loss of the lows, a share of them under this.
const TILT_HERTZ: f64 = 300.0;
const TILT_DEPTH: f64 = 0.2;
/// The supply's sag: it loads in this time as the output stays loud and recovers in this one, lowering the push-pull
/// stage's headroom by up to 2 dB (one less ten to the minus a tenth).
const SAG_RISE_SECONDS: f64 = 0.03;
const SAG_FALL_SECONDS: f64 = 0.1;
const SAG_DEPTH: f64 = 0.205_671_8;
/// The output transformer's low cut, which rises by up to this share of itself when the supply is loaded.
const TRANSFORMER_HERTZ: f64 = 40.0;
const TRANSFORMER_RISE: f64 = 1.0;
const SLOW_FROM: f64 = 1.0 / 3.0;
const FAST_FROM: f64 = 2.0 / 3.0;
const LONGEST_SECONDS: f64 = 0.02;
/// The shortest path, in samples, which leaves room for the fine read's three newer samples.
const LEAST_DELAY: f64 = 3.0;
/// How long the microphones take to glide to a new Distance or Width, longer than a level's glide, so that the paths'
/// delays change slowly enough that a moved setting bends no pitch.
const GEOMETRY_GLIDE_SECONDS: f64 = 0.05;
/// How many samples the geometry is worked out once for.
const CONTROL_SAMPLES: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RotorSpeed {
    Stop,
    Slow,
    Fast,
}

/// How a rotor's direct sound is read between the delay's samples.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum DirectRead {
    Fine,
    Cubic,
}

/// What the drum's speed does: the horn's, slow whatever the horn does, or stopped.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum DrumSpeed {
    WithHorn,
    Slow,
    Stopped,
}

impl DrumSpeed {
    /// The drum's speed when the horn's is the one given.
    fn of(self, horn: RotorSpeed) -> RotorSpeed {
        match self {
            DrumSpeed::WithHorn => horn,
            DrumSpeed::Slow => RotorSpeed::Slow,
            DrumSpeed::Stopped => RotorSpeed::Stop,
        }
    }
}

impl RotorSpeed {
    /// The speed at a place from 0 to 1, which is cut into three equal regions.
    fn at(place: f64) -> RotorSpeed {
        if place < SLOW_FROM {
            RotorSpeed::Stop
        } else if place < FAST_FROM {
            RotorSpeed::Slow
        } else {
            RotorSpeed::Fast
        }
    }
}

pub(crate) struct Rotary {
    speed: RotorSpeed,
    drum_speed: DrumSpeed,
    /// The setting's place, from 0 to 1, before anything moves it.
    set_place: f64,
    amplifier: Amplifier,
    crossover: Crossover,
    horn_voice: DriverResponse,
    woofer_voice: DriverResponse,
    aimed: Crossover,
    /// What the drum is too small to aim, as late as the drum's own sound is.
    around: DelayLine,
    around_delay: f64,
    horn: Rotor,
    drum: Rotor,
    /// The horn's and the drum's levels, by Balance, gliding when it moves.
    horn_level: Smoother,
    drum_level: Smoother,
    cabinet: Cabinet,
    /// How loud the cabinet's diffuse sound is heard at the microphones' distance, gliding when Distance moves.
    diffuse_share: Smoother,
}

/// How fast the horn and the drum turn as the speed goes from slow to fast and, halfway, back to slow, without the
/// wander that each play draws anew, and how fast the horn turns at the speed its setting names, in turns a second.
pub(super) struct RotorTurns {
    pub(super) horn: Vec<f64>,
    pub(super) drum: Vec<f64>,
    pub(super) horn_set: f64,
}

/// The rate that the rotors' speeds are worked out for, in hertz: a control step of it is still far shorter than the
/// quickest change of speed.
const FOLLOWED_RATE: f64 = 6_000.0;

impl RotorTurns {
    /// A Rotary's over some seconds, at a number of moments evenly apart.
    pub(super) fn of(effect: &RotaryEffect, seconds: f64, moments: usize) -> RotorTurns {
        let Rotary { mut horn, mut drum, drum_speed, speed, .. } =
            Rotary::compiled(effect, FOLLOWED_RATE);
        let horn_set = HORN.turns_a_second(speed);
        horn.turns_a_second = HORN.turns_a_second(RotorSpeed::Slow);
        drum.turns_a_second = DRUM.turns_a_second(drum_speed.of(RotorSpeed::Slow));
        let steps_a_moment =
            seconds * FOLLOWED_RATE / CONTROL_SAMPLES as f64 / moments.saturating_sub(1) as f64;
        let mut turns = RotorTurns { horn: Vec::new(), drum: Vec::new(), horn_set };
        let mut step = 0;
        for moment in 0..moments {
            let head = if moment < moments / 2 { RotorSpeed::Fast } else { RotorSpeed::Slow };
            while (step as f64) < moment as f64 * steps_a_moment {
                horn.turn_steadily(head);
                drum.turn_steadily(drum_speed.of(head));
                step += 1;
            }
            turns.horn.push(horn.turns_a_second);
            turns.drum.push(drum.turns_a_second);
        }
        turns
    }
}

/// A split into two bands, 12 dB an octave, sharing the octave round its point.
struct Crossover {
    low: [Biquad; SPLIT_SECTIONS],
    high: [Biquad; SPLIT_SECTIONS],
}

struct Bands {
    low: f64,
    high: f64,
}

impl Crossover {
    fn new(hertz: f64, rate: f64) -> Crossover {
        Crossover {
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
        let mut bands = Bands { low: input, high: input };
        for (low, high) in self.low.iter_mut().zip(self.high.iter_mut()) {
            bands.low = low.process(bands.low);
            bands.high = high.process(bands.high);
        }
        bands.high = -bands.high;
        bands
    }
}

/// A driver's own voice: the sections its sound passes, in order.
struct DriverResponse {
    sections: Vec<Biquad>,
}

impl DriverResponse {
    /// The horn's voice: its low cut, its peaks, its steep top.
    fn horn(rate: f64) -> DriverResponse {
        let mut sections = vec![Biquad::high_pass(HORN_LOW_CUT_HERTZ, FRAC_1_SQRT_2, rate)];
        sections.extend(HORN_RESONANCES.iter().map(|peak| peak.section(rate)));
        sections.extend(
            HORN_TOP_QUALITIES
                .iter()
                .map(|quality| Biquad::low_pass(HORN_TOP_HERTZ, *quality, rate)),
        );
        DriverResponse { sections }
    }

    /// The woofer's voice: its top, falling fast above the crossover's octave, and the box's resonance.
    fn woofer(rate: f64) -> DriverResponse {
        let mut sections: Vec<Biquad> = HORN_TOP_QUALITIES
            .iter()
            .map(|quality| Biquad::low_pass(WOOFER_TOP_HERTZ, *quality, rate))
            .collect();
        sections.push(BOX_RESONANCE.section(rate));
        DriverResponse { sections }
    }

    fn reset(&mut self) {
        for section in &mut self.sections {
            section.reset();
        }
    }

    #[inline]
    fn process(&mut self, input: f64) -> f64 {
        let mut out = input;
        for section in &mut self.sections {
            out = section.process(out);
        }
        out
    }
}

impl Resonance {
    fn section(&self, rate: f64) -> Biquad {
        Biquad::peaking(self.hertz, self.quality, self.decibels, rate)
    }
}

/// The cabinet's tube amplifier, in stages, its two curves at twice the rate: a preamp leaning one way for even
/// harmonics, a tilt between the stages, a push-pull stage clipping both ways alike for odd ones, whose headroom sags
/// under sustained load, and an output transformer whose low cut rises when driven hard.
struct Amplifier {
    /// The two stages' gains, and what brings a quiet sound out as loud as it went in, each gliding when Drive moves.
    preamp_drive: Smoother,
    power_drive: Smoother,
    make_up: Smoother,
    halfband: Halfband,
    preamp: SmoothTanh,
    power: AntialiasedCurve,
    tilt_low: f64,
    tilt_share: f64,
    /// How loaded the supply is, from 0 to 1, and the push-pull stage's headroom it leaves.
    sag: f64,
    headroom: f64,
    sag_rise_share: f64,
    sag_fall_share: f64,
    transformer_low: f64,
    transformer_share: f64,
}

/// Where a microphone stands, as an angle from straight ahead.
#[derive(Clone, Copy)]
struct Microphones {
    distance: f64,
    angle: f64,
    /// How loud the reflections are heard from there.
    reflected_share: f64,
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
struct MicPickup {
    /// The microphone's angle, gliding at the control rate when Width moves, and which way round it hears the walls.
    angle: Smoother,
    side: WallOrder,
    direct: Path,
    direct_read: DirectRead,
    /// How bright the direct sound is, from dull to whole.
    brightness: f64,
    reflected: [Path; REFLECTIONS],
    dull: f64,
    dark: [f64; REFLECTIONS],
}

struct Rotor {
    spec: &'static RotorSpec,
    aim: &'static RotorDirectivity,
    /// How far away the microphones are, gliding at the control rate when Distance moves.
    distance: Smoother,
    line: DelayLine,
    angle: f64,
    turns_a_second: f64,
    /// What Acceleration scales its times by, and the unit's own seeded speed, wander and randomness.
    time_scale: f64,
    unit_speed: f64,
    wander: f64,
    random: Random,
    until_worked_out: usize,
    left: MicPickup,
    right: MicPickup,
    shades: Shades,
    rate: f64,
}

/// How a microphone's hearing of a rotor is colored: the one-pole shares that dull the direct sound turned away and
/// darken each reflection, and how loud the reflections are heard at the microphones' distance.
struct Shades {
    dull: f64,
    dark: [f64; REFLECTIONS],
    reflected: Smoother,
}

/// The cabinet's small diffuse box, fed by what the rotors send after their Doppler, so that its tail is made of
/// pitch-shifted sound: lines of mutually prime lengths mixed by a lossless matrix, each scaled so that it falls
/// sixty decibels in the box's decay time and darkened by a one-pole.
struct Cabinet {
    lines: [DelayLine; BOX_LINES],
    lengths: [f64; BOX_LINES],
    gains: [f64; BOX_LINES],
    /// What each line takes of the feed, so that its echoes add up to the feed's own power and the box adds no level.
    feeds: [f64; BOX_LINES],
    damped: [f64; BOX_LINES],
    damping_share: f64,
    /// The feed's two sides darkened, and the bass taken out of them in two first-order steps, 12 dB an octave.
    feed_dark: [f64; SIDES],
    feed_bass: [[f64; BASS_STEPS]; SIDES],
    bass_share: f64,
}

impl Cabinet {
    fn new(rate: f64) -> Cabinet {
        let lengths =
            BOX_MILLISECONDS.map(|milliseconds| milliseconds / MILLISECONDS_A_SECOND * rate);
        let gains = lengths.map(|length| {
            let fall = DECAY_DECIBELS * length / (BOX_DECAY_SECONDS * rate);
            DECIBEL_BASE.powf(-fall / DECIBELS_A_DECADE)
        });
        Cabinet {
            lines: lengths.map(|length| DelayLine::new(length as usize + LEAST_DELAY as usize * 2)),
            lengths,
            gains,
            feeds: gains.map(|gain| (1.0 - gain * gain).sqrt()),
            damped: [0.0; BOX_LINES],
            damping_share: one_pole_share(BOX_DAMPING_HERTZ, rate),
            feed_dark: [0.0; SIDES],
            feed_bass: [[0.0; BASS_STEPS]; SIDES],
            bass_share: one_pole_share(BOX_LOWEST_HERTZ, rate),
        }
    }

    fn reset(&mut self) {
        for line in &mut self.lines {
            line.reset();
        }
        self.damped = [0.0; BOX_LINES];
        self.feed_dark = [0.0; SIDES];
        self.feed_bass = [[0.0; BASS_STEPS]; SIDES];
    }

    /// One side's feed, darkened as the box's walls darken it, and without the bass that the box is too small to hold.
    #[inline]
    fn feed(&mut self, side: usize, sample: f64) -> f64 {
        self.feed_dark[side] += (sample - self.feed_dark[side]) * self.damping_share;
        let mut fed = self.feed_dark[side];
        for bass in &mut self.feed_bass[side] {
            *bass += (fed - *bass) * self.bass_share;
            fed -= *bass;
        }
        fed
    }

    /// One sample of each side in; the box's two decorrelated sides out.
    #[inline]
    fn process(&mut self, input: StereoPair) -> StereoPair {
        let out: [f64; BOX_LINES] =
            std::array::from_fn(|index| self.lines[index].read(self.lengths[index]));
        let [first, second, third, fourth] = out;
        // A Hadamard mix of four, scaled by a half to be lossless.
        let mixed = [
            0.5 * (first + second + third + fourth),
            0.5 * (first - second + third - fourth),
            0.5 * (first + second - third - fourth),
            0.5 * (first - second - third + fourth),
        ];
        let left = self.feed(LEFT, input.left);
        let right = self.feed(RIGHT, input.right);
        let fed = [left, right, left, right];
        for index in 0..BOX_LINES {
            self.damped[index] += (mixed[index] - self.damped[index]) * self.damping_share;
            let back = self.damped[index] * self.gains[index];
            self.lines[index].push(fed[index] * self.feeds[index] + back);
        }
        // Two lines a side, each of the feed's power, halved in power to stay at it.
        StereoPair {
            left: (first - third) * FRAC_1_SQRT_2,
            right: (second - fourth) * FRAC_1_SQRT_2,
        }
    }
}

impl Rotary {
    /// The Rotary from its object, at a sample rate.
    pub(crate) fn compiled(effect: &RotaryEffect, rate: f64) -> Rotary {
        let share = |percent: i64| percent as f64 / PERCENT;
        let distance_share = share(effect.get(&DISTANCE)).clamp(0.0, 1.0);
        let distance = NEAREST_METERS * (FARTHEST_METERS / NEAREST_METERS).powf(distance_share);
        let microphones = Microphones {
            distance,
            angle: share(effect.get(&WIDTH)).clamp(0.0, 1.0) * WIDEST,
            reflected_share: NEAR_REFLECTED + (FAR_REFLECTED - NEAR_REFLECTED) * distance_share,
        };
        let diffuse_share = NEAR_DIFFUSE + (FAR_DIFFUSE - NEAR_DIFFUSE) * distance_share;
        let balance = share(effect.get(&BALANCE)) * BALANCE_DECIBELS / 2.0;
        let drive = share(effect.get(&DRIVE)).clamp(0.0, 1.0);
        let set_place = effect.get(&SPEED) as f64 / constants::FAST as f64;
        let speed = RotorSpeed::at(set_place);
        let drum_speed = effect.get(&DRUM_SPEED);
        let acceleration = share(effect.get(&ACCELERATION)).clamp(0.0, 1.0);
        let time_scale =
            ACCELERATION_REACH.powf((ACCELERATION_MIDDLE - acceleration) / ACCELERATION_MIDDLE);
        let mut horn = Rotor::new(&HORN, &HORN_AIM, microphones, rate);
        // The drum's microphones stand narrower than the horn's, as engineers place them, so that the bass stays near
        // the middle while the treble spreads.
        let drum_microphones =
            Microphones { angle: microphones.angle * DRUM_WIDTH_SHARE, ..microphones };
        let mut drum = Rotor::new(&DRUM, &DRUM_AIM, drum_microphones, rate);
        horn.time_scale = time_scale;
        drum.time_scale = time_scale;
        horn.turns_a_second = HORN.turns_a_second(speed);
        drum.turns_a_second = DRUM.turns_a_second(drum_speed.of(speed));
        Rotary {
            speed,
            drum_speed,
            set_place,
            amplifier: Amplifier::new(drive, rate),
            crossover: Crossover::new(CROSSOVER_HERTZ, rate),
            horn_voice: DriverResponse::horn(rate),
            woofer_voice: DriverResponse::woofer(rate),
            aimed: Crossover::new(AIMED_HERTZ, rate),
            around: DelayLine::new((LONGEST_SECONDS * rate) as usize),
            around_delay: DRUM.radius / SPEED_OF_SOUND * rate + LEAST_DELAY,
            horn,
            drum,
            horn_level: Smoother::at(
                DECIBEL_BASE.powf(balance / DECIBELS_A_DECADE),
                GLIDE_SECONDS,
                rate,
            ),
            drum_level: Smoother::at(
                DECIBEL_BASE.powf(-balance / DECIBELS_A_DECADE),
                GLIDE_SECONDS,
                rate,
            ),
            cabinet: Cabinet::new(rate),
            diffuse_share: Smoother::at(diffuse_share, GLIDE_SECONDS, rate),
        }
    }

    /// Pick the speed at its setting's place, moved by a share of the whole.
    pub(crate) fn move_speed(&mut self, moved: f64) {
        self.speed = RotorSpeed::at(self.set_place + moved);
    }

    /// Go on from where the Rotary an edit replaces is, so that a setting moved while it sounds makes no click: its rotors'
    /// turns, its delays' and filters' contents and its cabinet's taken over whole, since the old one is thrown away
    /// after, so that nothing is made or copied; and every value a setting moves gliding from the old one's place to its
    /// own.
    pub(crate) fn carry(&mut self, from: &mut Rotary) {
        std::mem::swap(&mut self.crossover, &mut from.crossover);
        std::mem::swap(&mut self.horn_voice, &mut from.horn_voice);
        std::mem::swap(&mut self.woofer_voice, &mut from.woofer_voice);
        std::mem::swap(&mut self.aimed, &mut from.aimed);
        std::mem::swap(&mut self.around, &mut from.around);
        std::mem::swap(&mut self.cabinet, &mut from.cabinet);
        self.horn.carry(&mut from.horn);
        self.drum.carry(&mut from.drum);
        self.amplifier.carry(&mut from.amplifier);
        self.horn_level.carry(&from.horn_level);
        self.drum_level.carry(&from.drum_level);
        self.diffuse_share.carry(&from.diffuse_share);
    }

    /// How many samples the rotors take to reach their speed, so that they go on changing speed in silence.
    pub(crate) fn tail_samples(&self) -> usize {
        let horn = self.horn.settling_seconds(self.speed) * self.horn.rate;
        let drum_speed = self.drum_speed.of(self.speed);
        let drum = self.drum.settling_seconds(drum_speed) * self.drum.rate;
        horn.max(drum) as usize
    }

    /// Make each rotor a unit of its own by a number, such as the instrument's: its speeds a little off the book's, its
    /// wander and ripple its own, and, unless it starts stopped, where it starts in its turn.
    pub(crate) fn seed(&mut self, number: u64) {
        let starts_stopped = self.speed == RotorSpeed::Stop;
        self.horn.seed(number, starts_stopped);
        let drum_stopped = self.drum_speed.of(self.speed) == RotorSpeed::Stop;
        self.drum.seed(number.wrapping_add(1), drum_stopped);
    }

    pub(crate) fn reset(&mut self) {
        self.amplifier.reset();
        self.crossover.reset();
        self.horn_voice.reset();
        self.woofer_voice.reset();
        self.aimed.reset();
        self.around.reset();
        self.horn.reset();
        self.drum.reset();
        self.cabinet.reset();
    }

    #[inline]
    pub(crate) fn process(&mut self, input: StereoPair) -> StereoPair {
        let amplified = self.amplifier.process((input.left + input.right) / 2.0);
        let halves = self.crossover.process(amplified);
        let woofer = self.woofer_voice.process(halves.low);
        let bass = self.aimed.process(woofer);
        self.around.push(bass.low);
        let around = self.around.read(self.around_delay);
        let horn_sound = self.horn_voice.process(halves.high);
        let horn = self.horn.process(horn_sound, self.speed);
        let drum = self.drum.process(bass.high, self.drum_speed.of(self.speed));
        let leak = horn_sound * HORN_LEAK;
        self.horn_level.advance();
        self.drum_level.advance();
        self.diffuse_share.advance();
        let (horn_level, drum_level) = (self.horn_level.value(), self.drum_level.value());
        let near = StereoPair {
            left: (horn.left + leak) * horn_level + (drum.left + around) * drum_level,
            right: (horn.right + leak) * horn_level + (drum.right + around) * drum_level,
        };
        let diffuse = self.cabinet.process(near);
        let diffuse_share = self.diffuse_share.value();
        StereoPair {
            left: near.left + diffuse.left * diffuse_share,
            right: near.right + diffuse.right * diffuse_share,
        }
    }
}

impl Amplifier {
    /// The amplifier at a Drive setting from 0 to 1: the gain rises with its square, the preamp taking most of it.
    fn new(setting: f64, rate: f64) -> Amplifier {
        let drive = LEAST_DRIVE + (MOST_DRIVE - LEAST_DRIVE) * setting * setting;
        let inner_rate = rate * OVERSAMPLING;
        Amplifier {
            preamp_drive: Smoother::at(drive.powf(PREAMP_SHARE), GLIDE_SECONDS, rate),
            power_drive: Smoother::at(drive.powf(1.0 - PREAMP_SHARE), GLIDE_SECONDS, rate),
            make_up: Smoother::at((1.0 + drive * drive).sqrt() / drive, GLIDE_SECONDS, rate),
            halfband: Halfband::default(),
            preamp: SmoothTanh::default(),
            power: AntialiasedCurve::default(),
            tilt_low: 0.0,
            tilt_share: one_pole_share(TILT_HERTZ, inner_rate),
            sag: 0.0,
            headroom: 1.0,
            sag_rise_share: time_share(SAG_RISE_SECONDS, rate),
            sag_fall_share: time_share(SAG_FALL_SECONDS, rate),
            transformer_low: 0.0,
            transformer_share: one_pole_share(TRANSFORMER_HERTZ, rate),
        }
    }

    fn reset(&mut self) {
        self.halfband = Halfband::default();
        self.preamp = SmoothTanh::default();
        self.power = AntialiasedCurve::default();
        self.tilt_low = 0.0;
        self.sag = 0.0;
        self.headroom = 1.0;
        self.transformer_low = 0.0;
    }

    /// Go on from another's stages, supply and transformer, as an edit swaps an instrument's sound, its gains gliding
    /// from the other's to its own, so the swap is not heard.
    fn carry(&mut self, from: &mut Amplifier) {
        std::mem::swap(&mut self.halfband, &mut from.halfband);
        self.preamp = from.preamp;
        self.power = from.power;
        self.tilt_low = from.tilt_low;
        self.sag = from.sag;
        self.headroom = from.headroom;
        self.transformer_low = from.transformer_low;
        self.preamp_drive.carry(&from.preamp_drive);
        self.power_drive.carry(&from.power_drive);
        self.make_up.carry(&from.make_up);
    }

    /// One sample at twice the rate through the preamp, the tilt and the push-pull stage.
    #[inline]
    fn stage(&mut self, input: f64) -> f64 {
        let preamp_drive = self.preamp_drive.value();
        let preamped = self.preamp.process(input * preamp_drive + LEAN) - LEAN.tanh();
        self.tilt_low += (preamped - self.tilt_low) * self.tilt_share;
        let tilted = preamped - TILT_DEPTH * self.tilt_low;
        let headroom = self.headroom;
        let pushed = tilted * self.power_drive.value() / headroom;
        headroom * self.power.process(&SOFT_LIMIT, pushed)
    }

    #[inline]
    fn process(&mut self, input: f64) -> f64 {
        self.preamp_drive.advance();
        self.power_drive.advance();
        self.make_up.advance();
        let (first, second) = self.halfband.up(input);
        let first = self.stage(first);
        let second = self.stage(second);
        let out = self.halfband.down(first, second);
        let load = out.abs().min(1.0);
        let share = if load > self.sag { self.sag_rise_share } else { self.sag_fall_share };
        self.sag += (load - self.sag) * share;
        self.headroom = 1.0 - SAG_DEPTH * self.sag;
        let corner_share = self.transformer_share * (1.0 + TRANSFORMER_RISE * self.sag);
        self.transformer_low += (out - self.transformer_low) * corner_share;
        (out - self.transformer_low) * self.make_up.value()
    }
}

impl Rotor {
    fn new(
        spec: &'static RotorSpec,
        aim: &'static RotorDirectivity,
        microphones: Microphones,
        rate: f64,
    ) -> Rotor {
        let control_rate = rate / CONTROL_SAMPLES as f64;
        let mut rotor = Rotor {
            spec,
            aim,
            distance: Smoother::at(microphones.distance, GEOMETRY_GLIDE_SECONDS, control_rate),
            line: DelayLine::new((LONGEST_SECONDS * rate) as usize),
            angle: REST_ANGLE,
            turns_a_second: spec.slow_rpm / SECONDS_A_MINUTE,
            time_scale: 1.0,
            unit_speed: 1.0,
            wander: 0.0,
            random: Random::new(0),
            until_worked_out: 0,
            left: MicPickup::new(
                Smoother::at(-microphones.angle, GEOMETRY_GLIDE_SECONDS, control_rate),
                WallOrder::Mirrored,
                spec.direct_read,
            ),
            right: MicPickup::new(
                Smoother::at(microphones.angle, GEOMETRY_GLIDE_SECONDS, control_rate),
                WallOrder::AsMeasured,
                spec.direct_read,
            ),
            shades: Shades {
                dull: one_pole_share(aim.away_hertz, rate),
                dark: REFLECTION_HERTZ.map(|hertz| one_pole_share(hertz, rate)),
                reflected: Smoother::at(
                    microphones.reflected_share,
                    GEOMETRY_GLIDE_SECONDS,
                    control_rate,
                ),
            },
            rate,
        };
        rotor.settle();
        rotor
    }

    fn reset(&mut self) {
        self.line.reset();
        for hearing in [&mut self.left, &mut self.right] {
            hearing.dull = 0.0;
            hearing.dark = [0.0; REFLECTIONS];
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
    fn process(&mut self, input: f64, speed: RotorSpeed) -> StereoPair {
        if self.until_worked_out == 0 {
            self.turn(speed);
            self.glide_microphones();
            self.work_out();
            self.until_worked_out = CONTROL_SAMPLES;
        }
        self.until_worked_out -= 1;
        self.line.push(input);
        StereoPair {
            left: self.left.hear(&self.line, &self.shades),
            right: self.right.hear(&self.line, &self.shades),
        }
    }

    /// The speed the rotor heads for: the book's, made its own by the unit's speed and its wander.
    fn target(&self, speed: RotorSpeed) -> f64 {
        self.spec.turns_a_second(speed) * self.unit_speed * (1.0 + self.wander)
    }

    /// The time constant of a change toward a speed: speeding up, slowing down with the slow motor braking, or
    /// coasting to a stop on friction alone, each scaled by Acceleration.
    fn seconds_to_change(&self, target: f64) -> f64 {
        let book = if target == 0.0 {
            self.spec.coast_seconds
        } else if target > self.turns_a_second {
            self.spec.speed_up_seconds
        } else {
            self.spec.slow_down_seconds
        };
        book * self.time_scale
    }

    /// The most the speed changes in a second, by the motor's torque, scaled by Acceleration.
    fn torque(&self) -> f64 {
        self.spec.torque / self.time_scale
    }

    fn is_at_rest(&self) -> bool {
        self.turns_a_second == 0.0 && self.angle == REST_ANGLE
    }

    fn settling_seconds(&self, speed: RotorSpeed) -> f64 {
        let target = self.target(speed);
        let apart = (target - self.turns_a_second).abs();
        let stopping = speed == RotorSpeed::Stop && !self.is_at_rest();
        if apart < SETTLED_TURNS && !stopping {
            return 0.0;
        }
        let apart = apart.max(SETTLED_TURNS);
        let ramp = apart / self.torque();
        let approach = self.seconds_to_change(target) * (apart / SETTLED_TURNS).ln();
        let creep_turn = if stopping { 1.0 / CREEP_TURNS } else { 0.0 };
        ramp + approach + creep_turn
    }

    /// Make the rotor a unit of its own: its speed off the book's by a seeded share, its wander's own draws, and,
    /// unless it starts stopped at rest, where it starts in its turn.
    fn seed(&mut self, number: u64, starts_stopped: bool) {
        self.random = Random::new(number);
        self.unit_speed = 1.0 + SPEED_SPREAD * self.random.between(-1.0, 1.0);
        if !starts_stopped {
            self.angle = self.random.between(0.0, TAU);
            self.settle();
        }
    }

    /// Go on from the rotor an edit replaces: its turn, its line's sound taken over whole, its paths where they stand,
    /// and its microphones gliding from where the other's stood to this one's places.
    fn carry(&mut self, from: &mut Rotor) {
        self.angle = from.angle;
        self.turns_a_second = from.turns_a_second;
        self.wander = from.wander;
        self.until_worked_out = from.until_worked_out;
        std::mem::swap(&mut self.line, &mut from.line);
        self.distance.carry(&from.distance);
        self.shades.reflected.carry(&from.shades.reflected);
        self.left.carry(&from.left);
        self.right.carry(&from.right);
    }

    /// One control step of the microphones' glide toward where the settings put them.
    fn glide_microphones(&mut self) {
        self.distance.advance();
        self.shades.reflected.advance();
        self.left.angle.advance();
        self.right.angle.advance();
    }

    /// Turn the rotor, its speed wandering a little.
    fn turn(&mut self, speed: RotorSpeed) {
        self.wander += WANDER_STEP * self.random.normal() - WANDER_PULL * self.wander;
        self.turn_steadily(speed);
    }

    /// Turn the rotor, which takes its time to change speed: no faster than its torque allows, then easing in; its
    /// speed rippling once a turn, more while it changes speed; a stopping rotor coasting, then creeping round to rest
    /// facing forward.
    fn turn_steadily(&mut self, speed: RotorSpeed) {
        let passed = CONTROL_SAMPLES as f64 / self.rate;
        let target = self.target(speed);
        let seconds = self.seconds_to_change(target);
        let most = self.torque() * passed;
        let pull = (target - self.turns_a_second) * (1.0 - (-passed / seconds).exp());
        let change = pull.clamp(-most, most);
        self.turns_a_second += change;
        if (target - self.turns_a_second).abs() < SETTLED_TURNS {
            self.turns_a_second = target;
        }
        if speed == RotorSpeed::Stop && self.turns_a_second <= CREEP_TURNS {
            self.creep_to_rest(passed);
            return;
        }
        let changing = (change / most.max(f64::MIN_POSITIVE)).abs();
        let rippled = self.turns_a_second * (1.0 + RIPPLE * (1.0 + changing) * self.angle.sin());
        self.angle += self.spec.turn * TAU * rippled * passed;
        self.angle = self.angle.rem_euclid(TAU);
    }

    /// Creep at the creeping speed, the way the rotor turns, until it reaches its rest facing forward, then stop
    /// there; the last step is no longer than a creeping step, so the sound never jumps.
    fn creep_to_rest(&mut self, passed: f64) {
        let step = TAU * CREEP_TURNS * passed;
        let to_rest = (self.spec.turn * (REST_ANGLE - self.angle)).rem_euclid(TAU);
        if to_rest <= step {
            self.angle = REST_ANGLE;
            self.turns_a_second = 0.0;
            return;
        }
        self.turns_a_second = CREEP_TURNS;
        self.angle = (self.angle + self.spec.turn * step).rem_euclid(TAU);
    }

    fn work_out(&mut self) {
        let scene = RotorPosition {
            spec: self.spec,
            aim: self.aim,
            distance: self.distance.value(),
            angle: self.angle,
            rate: self.rate,
        };
        self.left.work_out(&scene);
        self.right.work_out(&scene);
    }
}

/// Where a rotor is now.
struct RotorPosition {
    spec: &'static RotorSpec,
    aim: &'static RotorDirectivity,
    distance: f64,
    angle: f64,
    rate: f64,
}

impl RotorPosition {
    /// How far a point at a radius on the rotor is from a microphone at an angle.
    fn distance_at(&self, angle: f64, radius: f64) -> f64 {
        let distance = self.distance;
        let apart = 2.0 * distance * radius * (self.angle - angle).cos();
        (distance * distance + radius * radius - apart).sqrt()
    }

    /// How far the rotor's mouth is from a microphone at an angle.
    fn distance_to(&self, angle: f64) -> f64 {
        self.distance_at(angle, self.spec.radius)
    }

    /// How squarely the mouth faces a microphone at an angle, from 0 to 1.
    fn facing(&self, angle: f64) -> f64 {
        (1.0 + (self.angle - angle).cos()) / 2.0
    }

    /// The delay to a microphone, in samples, without what is the same all the way round, moved by the rotor's Doppler
    /// radius.
    fn delay_to(&self, angle: f64) -> f64 {
        let radius = self.spec.doppler_radius;
        let nearest = self.distance - radius;
        (self.distance_at(angle, radius) - nearest) / SPEED_OF_SOUND * self.rate + LEAST_DELAY
    }

    /// The delay to a microphone of the rotor's image in a wall, which stands farther off and so swings less.
    fn image_delay_to(&self, angle: f64) -> f64 {
        (self.delay_to(angle) - LEAST_DELAY) * IMAGE_SWING + LEAST_DELAY
    }

    /// The level at a microphone, against one at the cabinet's middle: a bump once a turn for a horn, a wide throb
    /// for a drum.
    fn level_at(&self, angle: f64) -> f64 {
        let lobe = self.facing(angle).powi(self.aim.level_power);
        let aimed = self.aim.away_level + (1.0 - self.aim.away_level) * lobe;
        aimed * self.distance / self.distance_to(angle)
    }

    /// How bright the sound at a microphone is, from dull to whole, narrower than the level's lobe.
    fn brightness_at(&self, angle: f64) -> f64 {
        self.facing(angle).powi(self.aim.brightness_power)
    }
}

impl MicPickup {
    fn new(angle: Smoother, side: WallOrder, direct_read: DirectRead) -> MicPickup {
        MicPickup {
            angle,
            side,
            direct: Path::default(),
            direct_read,
            brightness: 1.0,
            reflected: [Path::default(); REFLECTIONS],
            dull: 0.0,
            dark: [0.0; REFLECTIONS],
        }
    }

    fn work_out(&mut self, scene: &RotorPosition) {
        let angle = self.angle.value();
        self.direct.head_for(scene.delay_to(angle), scene.level_at(angle));
        self.brightness = scene.brightness_at(angle);
        let spread = (angle.abs() / WIDEST).min(1.0);
        for (index, path) in self.reflected.iter_mut().enumerate() {
            let wall = REFLECTION_ANGLES[index];
            let extra =
                self.side.wall_path(scene.spec, index, spread) * scene.rate / REFLECTION_RATE;
            let level = scene.level_at(wall) * scene.spec.reflection_levels[index];
            path.head_for(scene.image_delay_to(wall) + extra, level);
        }
    }

    /// Go on from the hearing an edit replaces: its paths where they stand, its filters' states, and its angle gliding
    /// from the other's.
    fn carry(&mut self, from: &MicPickup) {
        self.angle.carry(&from.angle);
        self.direct = from.direct;
        self.reflected = from.reflected;
        self.brightness = from.brightness;
        self.dull = from.dull;
        self.dark = from.dark;
    }

    #[inline]
    fn hear(&mut self, line: &DelayLine, shades: &Shades) -> f64 {
        let direct = match self.direct_read {
            DirectRead::Fine => self.direct.read_fine(line),
            DirectRead::Cubic => self.direct.read(line),
        };
        self.dull += (direct - self.dull) * shades.dull;
        let aimed = self.dull + (direct - self.dull) * self.brightness;
        let mut reflected = 0.0;
        for (index, path) in self.reflected.iter_mut().enumerate() {
            let dark = &mut self.dark[index];
            *dark += (path.read(line) - *dark) * shades.dark[index];
            reflected += *dark;
        }
        aimed + reflected * shades.reflected.value()
    }
}

/// Which way round a microphone takes the rotor's measured wall-to-microphone paths: the right as measured, the left
/// mirrored, so that the two sides hear the same walls from different places.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum WallOrder {
    AsMeasured,
    Mirrored,
}

impl WallOrder {
    /// A wall's path to the microphone, in samples at the rate it was measured at: its own way round at full Width, and
    /// the middle of the two ways at no Width, where the microphones stand together and hear the walls alike, moving
    /// smoothly between as Width glides.
    fn wall_path(self, spec: &RotorSpec, index: usize, spread: f64) -> f64 {
        let measured = spec.reflections[index];
        let mirrored = spec.reflections[REFLECTIONS - 1 - index];
        let own = match self {
            WallOrder::AsMeasured => measured,
            WallOrder::Mirrored => mirrored,
        };
        let middle = (measured + mirrored) / 2.0;
        middle + (own - middle) * spread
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

    /// The path read by the fine read, for a direct sound whose high tones move fast.
    #[inline]
    fn read_fine(&mut self, line: &DelayLine) -> f64 {
        self.delay += self.delay_step;
        self.level += self.level_step;
        line.read_fine(self.delay) * self.level
    }
}

fn one_pole_share(hertz: f64, rate: f64) -> f64 {
    1.0 - (-TAU * hertz / rate).exp()
}

/// A one-pole's share that reaches about two thirds of the way in a time.
fn time_share(seconds: f64, rate: f64) -> f64 {
    1.0 - (-1.0 / (seconds * rate)).exp()
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;
    use llamatron_core::editing::edited::SavedObject;

    use super::*;
    use crate::dsp::spectrum::{harmonic_decibels, stray_decibels};
    use crate::dsp::testing::{decibels, rms, sine, RATE, SECOND, TENTH_SECOND};
    use crate::effects::rotary::ENTRY;
    use crate::synth::testing::{settings_nudged, NudgedSetting};

    const TONE_HERTZ: f64 = 2_000.0;
    const TONES: [f64; 6] = [300.0, 440.0, 600.0, 1_200.0, 2_000.0, 3_000.0];

    /// A Rotary as a set holds it, a light Drive unless the pairs set it, in whole percent.
    fn rotary(pairs: &[(&str, Data)]) -> Rotary {
        let (distance, width) = (40, 70);
        let drive = 10;
        let mut spec = vec![
            (Data::from(constants::DRIVE), Data::whole(drive)),
            (constants::DISTANCE.into(), Data::whole(distance)),
            (constants::WIDTH.into(), Data::whole(width)),
        ];
        for (key, value) in pairs {
            spec.retain(|(name, _)| name.as_str() != Some(*key));
            spec.push(((*key).into(), value.clone()));
        }
        Rotary::compiled(&RotaryEffect::from_data(&Data::Map(spec)), RATE)
    }

    fn played(rotary: &mut Rotary, seconds: usize) -> (Vec<f32>, Vec<f32>) {
        let (mut left, mut right) = (Vec::new(), Vec::new());
        let half = 0.5;
        for place in 0..seconds * SECOND {
            let sample = sine(TONE_HERTZ, half, place);
            let sides = StereoPair { left: sample, right: sample };
            let out = rotary.process(sides);
            left.push(out.left as f32);
            right.push(out.right as f32);
        }
        (left, right)
    }

    #[test]
    fn a_stopped_cabinet_is_still_from_the_start() {
        let mut rotary = rotary(&[(constants::SPEED, constants::STOP.into())]);
        let (left, _) = played(&mut rotary, 1);
        let (early, late) =
            (&left[TENTH_SECOND..TENTH_SECOND + TENTH_SECOND], &left[SECOND - TENTH_SECOND..]);
        let moved = decibels(rms(early) / rms(late));
        let still = 0.05;
        assert!(moved.abs() < still, "{moved}");
    }

    #[test]
    fn rotors_stopped_while_turning_coast_to_rest_within_the_tail() {
        let mut turning = rotary(&[(constants::SPEED, constants::FAST.into())]);
        let mut stopped = rotary(&[(constants::SPEED, constants::STOP.into())]);
        stopped.carry(&mut turning);
        assert!(stopped.drum.turns_a_second > 1.0);
        let tail = stopped.tail_samples();
        for _ in 0..tail + SECOND {
            let _ = stopped.process(StereoPair::default());
        }
        assert_eq!(stopped.horn.turns_a_second, 0.0);
        assert_eq!(stopped.drum.turns_a_second, 0.0);
        assert_eq!(stopped.tail_samples(), 0);
    }

    #[test]
    fn the_horn_takes_less_time_to_speed_up_than_the_drum() {
        let mut slow = rotary(&[]);
        let mut rotary = rotary(&[(constants::SPEED, constants::FAST.into())]);
        rotary.carry(&mut slow);
        let _ = played(&mut rotary, 1);
        let reached = |rotor: &Rotor| rotor.turns_a_second * SECONDS_A_MINUTE / rotor.spec.fast_rpm;
        let (nearly_there, not_yet) = (0.95, 0.5);
        assert!(reached(&rotary.horn) > nearly_there);
        assert!(reached(&rotary.drum) < not_yet);
    }

    #[test]
    fn it_bends_the_pitch_by_the_speed_of_the_horns_mouth() {
        let mut rotary = rotary(&[(constants::SPEED, constants::FAST.into())]);
        let _ = played(&mut rotary, 1);
        // A delay that grows by a share of a sample a sample lowers the pitch by that share.
        let mut most_bent: f64 = 0.0;
        for _ in 0..SECOND {
            let _ = rotary.process(StereoPair::default());
            most_bent = most_bent.max(rotary.horn.left.direct.delay_step.abs());
        }
        let (least, most) = (0.02, 0.028);
        assert!((least..most).contains(&most_bent), "{most_bent}");
    }

    /// Which rotors a test hears: both, or one alone.
    #[derive(Clone, Copy)]
    enum RotorSelection {
        Both,
        HornAlone,
        /// The horn's direct sound alone, without its reflections or the cabinet's diffuse sound: its beam.
        HornBeam,
        DrumAlone,
    }

    /// A held tone's level, in decibels, in each fortieth of a second as the rotors turn at the slow speed, heard through
    /// both rotors or one alone.
    fn levels_of_tone(hertz: f64, heard: RotorSelection) -> Vec<f64> {
        let mut rotary = rotary(&[]);
        let silent = || Smoother::at(0.0, GLIDE_SECONDS, RATE);
        match heard {
            RotorSelection::Both => {}
            RotorSelection::HornAlone => rotary.drum_level = silent(),
            RotorSelection::HornBeam => {
                rotary.drum_level = silent();
                rotary.horn.shades.reflected = silent();
                rotary.diffuse_share = silent();
            }
            RotorSelection::DrumAlone => rotary.horn_level = silent(),
        }
        let seconds = 3;
        let piece = 1_200;
        let half = 0.5;
        let left: Vec<f32> = (0..seconds * SECOND)
            .map(|place| sine(hertz, half, place))
            .map(|sample| {
                let sides = StereoPair { left: sample, right: sample };
                rotary.process(sides).left as f32
            })
            .collect();
        left[TENTH_SECOND..].chunks_exact(piece).map(|chunk| decibels(rms(chunk))).collect()
    }

    /// Levels' average power, as a level in decibels.
    fn average_power(levels: &[f64]) -> f64 {
        let power = |level: &f64| DECIBEL_BASE.powf(level / (DECIBELS_A_DECADE / 2.0));
        let mean = levels.iter().map(power).sum::<f64>() / levels.len() as f64;
        DECIBELS_A_DECADE / 2.0 * mean.log10()
    }

    /// The horn's beam narrows with pitch: as it turns, a high tone's direct sound swings much further than a low one's.
    /// The reflections are left out, since their moving notches are the cabinet's and not the beam's, and are held by
    /// the test that no tone is cancelled.
    #[test]
    fn the_horns_beam_narrows_with_pitch() {
        let (low, high) = (1_000.0, 5_000.0);
        let further = 6.0;
        let swing = |hertz: f64| {
            let levels = levels_of_tone(hertz, RotorSelection::HornBeam);
            let (least, most) =
                levels.iter().fold((f64::MAX, f64::MIN), |(l, m), v| (l.min(*v), m.max(*v)));
            most - least
        };
        let (low_swing, high_swing) = (swing(low), swing(high));
        assert!(high_swing > low_swing + further, "{high_swing:.1} dB against {low_swing:.1} dB");
    }

    /// How far apart a held tone's two sides are at full Width, in decibels, on average over two seconds of turning.
    fn sides_apart_at_full_width(hertz: f64) -> f64 {
        let full_width = 100;
        let mut rotary = rotary(&[(constants::WIDTH, Data::whole(full_width))]);
        let (half, piece) = (0.5, 1_200);
        let (mut left, mut right) = (Vec::new(), Vec::new());
        for place in 0..2 * SECOND {
            let sample = sine(hertz, half, place);
            let out = rotary.process(StereoPair { left: sample, right: sample });
            left.push(out.left as f32);
            right.push(out.right as f32);
        }
        let apart: Vec<f64> = left[TENTH_SECOND..]
            .chunks_exact(piece)
            .zip(right[TENTH_SECOND..].chunks_exact(piece))
            .map(|(one, other)| (decibels(rms(one)) - decibels(rms(other))).abs())
            .collect();
        apart.iter().sum::<f64>() / apart.len() as f64
    }

    /// At full Width the bass stays near the middle while the treble spreads, the drum's microphones narrower than the
    /// horn's: a bass tone's two sides stand on average less than half as far apart as a treble tone's.
    #[test]
    fn the_bass_stays_near_the_middle_at_full_width() {
        let (bass, treble) = (300.0, 3_000.0);
        let (bass_apart, treble_apart) =
            (sides_apart_at_full_width(bass), sides_apart_at_full_width(treble));
        assert!(bass_apart < treble_apart / 2.0, "{bass_apart:.1} dB against {treble_apart:.1} dB");
    }

    /// The drum mostly throbs: its mouth is too large for bass to bend much, so at the fast speed it bends a note by
    /// less than a sixth of a half step.
    #[test]
    fn the_drum_barely_bends_the_bass() {
        let mut rotary = rotary(&[(constants::SPEED, constants::FAST.into())]);
        let settled_seconds = 6;
        for _ in 0..settled_seconds * SECOND {
            let _ = rotary.process(StereoPair::default());
        }
        let mut most_bent: f64 = 0.0;
        for _ in 0..SECOND {
            let _ = rotary.process(StereoPair::default());
            most_bent = most_bent.max(rotary.drum.left.direct.delay_step.abs());
        }
        let cents_an_octave = 1_200.0;
        let cents = cents_an_octave * (1.0 + most_bent).log2();
        let most_cents = 15.0;
        assert!(cents < most_cents, "{cents:.1} cents");
    }

    /// Two levels in decibels added by power.
    fn power_sum(one: f64, other: f64) -> f64 {
        let power = |level: f64| DECIBEL_BASE.powf(level / (DECIBELS_A_DECADE / 2.0));
        DECIBELS_A_DECADE / 2.0 * (power(one) + power(other)).log10()
    }

    /// As the rotors turn, a tone may dip where its copies from the two rotors and the reflections meet, as in the
    /// cabinet, but none is cancelled: against each rotor heard alone at the same moment, their powers added, the two
    /// together are not more than 3 dB quieter on average, and not more than 12 dB quieter for more than a tenth of the
    /// time. A horn turned away is quiet in its highs by its narrow beam, which is not a cancellation.
    #[test]
    fn no_tone_is_cancelled_as_the_rotors_turn() {
        let (average_reach, deep, longest_share) = (3.0, 12.0, 0.1);
        for hertz in TONES {
            let together = levels_of_tone(hertz, RotorSelection::Both);
            let horn = levels_of_tone(hertz, RotorSelection::HornAlone);
            let drum = levels_of_tone(hertz, RotorSelection::DrumAlone);
            let apart: Vec<f64> =
                horn.iter().zip(&drum).map(|(one, other)| power_sum(*one, *other)).collect();
            let fall = average_power(&apart) - average_power(&together);
            assert!(fall < average_reach, "{hertz} Hz falls {fall:.1} dB on average");
            let deep_share =
                together.iter().zip(&apart).filter(|(both, alone)| **alone - **both > deep).count()
                    as f64
                    / together.len() as f64;
            assert!(
                deep_share <= longest_share,
                "{hertz} Hz cancelled {deep_share:.2} of the time"
            );
        }
    }

    /// How loud a held tone comes out of a stopped cabinet, settled, in decibels.
    fn stopped_level(hertz: f64) -> f64 {
        let mut rotary = rotary(&[(constants::SPEED, constants::STOP.into())]);
        let half = 0.5;
        let left: Vec<f32> = (0..SECOND)
            .map(|place| {
                let sample = sine(hertz, half, place);
                let sides = StereoPair { left: sample, right: sample };
                rotary.process(sides).left as f32
            })
            .collect();
        decibels(rms(&left[SECOND / 2..]))
    }

    /// Two seconds of a sound through the amplifier at a Drive.
    fn amplified(drive: f64, sound: impl Fn(usize) -> f64) -> Vec<f32> {
        let mut amplifier = Amplifier::new(drive, RATE);
        (0..2 * SECOND).map(|place| amplifier.process(sound(place)) as f32).collect()
    }

    /// The amplifier's curves run at twice the rate, so that a high note pushed hard folds back far less: a 5 kHz tone
    /// at full Drive keeps its stray tones more than 45 dB under its harmonics, where one curve at the rate let them
    /// up to 20 dB under.
    #[test]
    fn the_amplifier_pushed_hard_stays_clean_of_folded_tones() {
        let (hertz, half, full) = (5_000, 0.5, 1.0);
        let out = amplified(full, |place| sine(f64::from(hertz), half, place));
        let stray = stray_decibels(&out, SECOND, hertz as usize);
        let most = -45.0;
        assert!(stray < most, "{stray:.1} dB");
    }

    /// The amplifier growls on chords: two notes a fifth apart make a difference tone an octave under the lower, and
    /// it grows as Drive rises.
    #[test]
    fn the_amplifiers_difference_tones_grow_with_drive() {
        let (difference, half) = (110_usize, 0.4);
        let (lower_harmonic, upper_harmonic) = (2, 3);
        let lower = (lower_harmonic * difference) as f64;
        let upper = (upper_harmonic * difference) as f64;
        let chord = |place: usize| sine(lower, half, place) + sine(upper, half, place);
        let difference_level = |drive: f64| {
            -harmonic_decibels(&amplified(drive, chord), SECOND, difference, lower_harmonic)
        };
        let (gentle, full) = (0.1, 1.0);
        let more = 10.0;
        assert!(
            difference_level(full) > difference_level(gentle) + more,
            "{:.1} dB against {:.1} dB",
            difference_level(full),
            difference_level(gentle)
        );
    }

    /// The supply sags under a loud held chord: its level dips over the first moments and comes back after a rest.
    #[test]
    fn the_amplifiers_supply_sags_and_recovers() {
        let (hertz, loud, full) = (220.0, 0.8, 1.0);
        let mut amplifier = Amplifier::new(full, RATE);
        let silent = 0.0;
        let mut level_of = |seconds: f64, level: f64| {
            let out: Vec<f32> = (0..(seconds * RATE) as usize)
                .map(|place| amplifier.process(sine(hertz, level, place)) as f32)
                .collect();
            decibels(rms(&out))
        };
        let (moment, held, rest) = (0.02, 0.3, 0.6);
        let onset = level_of(moment, loud);
        let _ = level_of(held, loud);
        let sagged = level_of(moment, loud);
        let _ = level_of(rest, silent);
        let recovered = level_of(moment, loud);
        let (dip, near) = (0.5, 0.3);
        assert!(sagged < onset - dip, "{sagged:.2} dB against {onset:.2} dB");
        assert!((recovered - onset).abs() < near, "{recovered:.2} dB against {onset:.2} dB");
    }

    /// How loud a held tone comes out of the cabinet's diffuse box alone, on its left side, settled, in decibels
    /// against the tone.
    fn box_gain(hertz: f64) -> f64 {
        let mut cabinet = Cabinet::new(RATE);
        let half = 0.5;
        let mut left = Vec::new();
        for place in 0..SECOND {
            let sample = sine(hertz, half, place);
            let out = cabinet.process(StereoPair { left: sample, right: sample });
            left.push(out.left as f32);
        }
        let tone = half * FRAC_1_SQRT_2;
        decibels(rms(&left[SECOND / 2..])) - decibels(tone)
    }

    /// The cabinet's diffuse box adds no level of its own over the middle and the treble, a band of tones' powers
    /// averaged since a single tone falls on the box's peaks or dips, and holds no bass, being too small for it.
    #[test]
    fn the_cabinets_box_adds_no_level_and_holds_no_bass() {
        let bass = 100.0;
        let (lowest, apart, tones) = (1_000.0, 250.0, 16);
        let band: Vec<f64> = (0..tones).map(|step| lowest + apart * f64::from(step)).collect();
        let gains: Vec<f64> = band.iter().map(|hertz| box_gain(*hertz)).collect();
        let band_gain = average_power(&gains);
        let (near, below) = (3.0, 12.0);
        assert!(band_gain.abs() < near, "{band_gain:.1} dB");
        assert!(box_gain(bass) < -below, "{:.1} dB", box_gain(bass));
    }

    /// How loud the cabinet still sounds a little after a burst stops, in decibels against the burst.
    fn tail_level(distance: i64, after_seconds: f64) -> f64 {
        let mut rotary = rotary(&[(constants::DISTANCE, Data::whole(distance))]);
        let (hertz, half) = (1_500.0, 0.5);
        let burst = TENTH_SECOND;
        let mut heard = Vec::new();
        for place in 0..SECOND {
            let sample = if place < burst { sine(hertz, half, place) } else { 0.0 };
            let out = rotary.process(StereoPair { left: sample, right: sample });
            heard.push(out.left as f32);
        }
        let start = burst + (after_seconds * RATE) as usize;
        let piece = burst / 2;
        decibels(rms(&heard[start..start + piece])) - decibels(rms(&heard[..burst]))
    }

    /// The cabinet sounds on for a moment after a burst, then is gone; farther microphones hear more of it.
    #[test]
    fn the_cabinet_rings_briefly_and_more_from_farther() {
        let (near, far) = (0, 100);
        let (soon, late) = (0.01, 0.5);
        let (heard, gone) = (-50.0, -100.0);
        assert!(tail_level(far, soon) > heard, "{:.1} dB", tail_level(far, soon));
        assert!(tail_level(far, late) < gone, "{:.1} dB", tail_level(far, late));
        assert!(tail_level(far, soon) > tail_level(near, soon));
    }

    /// The horn has a voice of its own: it passes little above about 6 kHz, as the measured horn does, so that an
    /// overdriven amplifier's highest harmonics do not fizz.
    #[test]
    fn the_horn_passes_little_above_its_own_top() {
        let (bright, fizz) = (4_000.0, 12_000.0);
        let least_fall = 24.0;
        let fall = stopped_level(bright) - stopped_level(fizz);
        assert!(fall > least_fall, "{fall:.1} dB");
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

    /// The sharpest bend between samples, a click's mark, over some samples of one side.
    fn sharpest_bend(samples: &[f64]) -> f64 {
        let span = 3;
        samples
            .windows(span)
            .map(|three| {
                let [earlier, middle, later] = [three[0], three[1], three[span - 1]];
                (earlier - 2.0 * middle + later).abs()
            })
            .fold(0.0, f64::max)
    }

    /// Half a second of a held tone's left side through a Rotary whose setting is nudged, by the edit that builds it
    /// anew, some samples before the end.
    fn held_tone_through_an_edit(nudged: &NudgedSetting, after: usize) -> Vec<f64> {
        let (hertz, half) = (220.0, 0.5);
        let mut playing = rotary(&[]);
        let value = nudged.value.clone().into_data().unwrap_or(Data::Null);
        let mut moved = rotary(&[(nudged.name, value)]);
        let edit = SECOND / 2 - after;
        let mut left = Vec::new();
        for place in 0..SECOND / 2 {
            if place == edit {
                moved.carry(&mut playing);
            }
            let sample = sine(hertz, half, place);
            let sides = StereoPair { left: sample, right: sample };
            let out = if place < edit { playing.process(sides) } else { moved.process(sides) };
            left.push(out.left);
        }
        left
    }

    /// Moving any setting while the Rotary sounds makes no click: an edit builds the Rotary anew, and the new one goes
    /// on from the old, so that a held tone bends no more sharply in the moment after the edit than it did before.
    #[test]
    fn moving_any_setting_while_it_sounds_makes_no_click() {
        let (before, after) = (TENTH_SECOND * 2, TENTH_SECOND / 2);
        let leeway = 1.5;
        for nudged in settings_nudged(&ENTRY.editor, &Data::map_of(Vec::new())) {
            let left = held_tone_through_an_edit(&nudged, after);
            let edit = left.len() - after;
            let bend_before = sharpest_bend(&left[edit - before..edit]);
            let across_the_edit = 2;
            let bend_after = sharpest_bend(&left[edit - across_the_edit..]);
            assert!(
                bend_after < bend_before * leeway,
                "{}: {bend_after:.5} after against {bend_before:.5} before",
                nudged.name
            );
        }
    }

    /// Run silence through a Rotary for some seconds, turning its rotors.
    fn run(rotary: &mut Rotary, seconds: f64) {
        for _ in 0..(seconds * RATE) as usize {
            let _ = rotary.process(StereoPair::default());
        }
    }

    /// A speed-up starts as a straight ramp, its motor's torque against its inertia, no steeper than that.
    #[test]
    fn a_speed_up_starts_no_steeper_than_its_torque() {
        let mut slow = rotary(&[]);
        let mut rotary = rotary(&[(constants::SPEED, constants::FAST.into())]);
        rotary.carry(&mut slow);
        let began = rotary.horn.turns_a_second;
        let first_tenth = 0.1;
        run(&mut rotary, first_tenth);
        let gained = rotary.horn.turns_a_second - began;
        let most = HORN.torque * first_tenth;
        let near = 1.01;
        assert!(gained <= most * near, "{gained} against {most}");
        assert!(gained > most / 2.0, "it is speeding up: {gained}");
    }

    /// A horn told to stop coasts, then creeps round to rest facing forward between the microphones, never left
    /// pointing away.
    #[test]
    fn a_stopped_horn_comes_to_rest_facing_forward() {
        let mut turning = rotary(&[(constants::SPEED, constants::FAST.into())]);
        let mut stopped = rotary(&[(constants::SPEED, constants::STOP.into())]);
        let instrument = 7;
        stopped.seed(instrument);
        stopped.carry(&mut turning);
        let tail = stopped.tail_samples() as f64 / RATE;
        let past = 1.0;
        run(&mut stopped, tail + past);
        assert_eq!(stopped.horn.turns_a_second, 0.0);
        assert_eq!(stopped.horn.angle, REST_ANGLE);
    }

    /// The drum's speed follows the horn's, or stays slow, or stays stopped, as Drum speed says.
    #[test]
    fn the_drum_keeps_its_own_speed_when_asked() {
        let settled = 8.0;
        let drum_turns = |choice: &str| {
            let mut rotary = rotary(&[
                (constants::SPEED, constants::FAST.into()),
                (constants::DRUM_SPEED, choice.into()),
            ]);
            run(&mut rotary, settled);
            rotary.drum.turns_a_second
        };
        let slow = DRUM.slow_rpm / SECONDS_A_MINUTE;
        let fast = DRUM.fast_rpm / SECONDS_A_MINUTE;
        let near = 0.05;
        assert!((drum_turns(constants::WITH_HORN) / fast - 1.0).abs() < near);
        assert!((drum_turns(constants::DRUM_SLOW) / slow - 1.0).abs() < near);
        assert_eq!(drum_turns(constants::DRUM_STOPPED), 0.0);
    }

    /// The rotors' drawn speeds are those that a playing Rotary's rotors reach, slow at first and told to turn fast,
    /// the wander that each play draws anew taken out of both.
    #[test]
    fn the_rotors_turn_as_fast_as_they_are_drawn() {
        let (seconds, moments, nearest) = (12.0, 241, 0.03);
        let fast = [(constants::SPEED, constants::FAST.into())];
        let mut playing = rotary(&fast);
        playing.carry(&mut rotary(&[]));
        let effect = RotaryEffect::from_data(&Data::map_of(fast.to_vec()));
        let drawn = RotorTurns::of(&effect, seconds, moments);
        for moment in 0..moments / 2 {
            let apart = [
                playing.horn.turns_a_second - drawn.horn[moment],
                playing.drum.turns_a_second - drawn.drum[moment],
            ];
            assert!(apart.iter().all(|apart| apart.abs() < nearest), "{moment}: {apart:?}");
            for _ in 0..(seconds * RATE) as usize / (moments - 1) {
                (playing.horn.wander, playing.drum.wander) = (0.0, 0.0);
                let _ = playing.process(StereoPair::default());
            }
        }
    }

    /// Acceleration scales how quickly the rotors change speed: at its top the drum gets further toward fast in a
    /// second than at its middle, and at its bottom less far.
    #[test]
    fn acceleration_scales_how_quickly_the_rotors_change_speed() {
        let reached = |acceleration: i64| {
            let mut slow = rotary(&[]);
            let mut rotary = rotary(&[
                (constants::SPEED, constants::FAST.into()),
                (constants::ACCELERATION, Data::whole(acceleration)),
            ]);
            rotary.carry(&mut slow);
            run(&mut rotary, 1.0);
            rotary.drum.turns_a_second
        };
        let (bottom, middle, top) = (0, 50, 100);
        assert!(reached(top) > reached(middle));
        assert!(reached(middle) > reached(bottom));
    }

    /// Each instrument's cabinet is a unit of its own: one seed always gives the same rotors, another different ones.
    #[test]
    fn a_seed_makes_a_cabinet_of_its_own_and_repeats() {
        let turned = |seed: u64| {
            let mut rotary = rotary(&[]);
            rotary.seed(seed);
            run(&mut rotary, 1.0);
            (rotary.horn.angle, rotary.horn.turns_a_second)
        };
        let (one, other) = (3, 4);
        assert_eq!(turned(one), turned(one));
        assert_ne!(turned(one), turned(other));
    }

    #[test]
    fn a_whole_route_over_a_stopped_speed_cuts_a_ccs_values_into_three() {
        let mut rotary = rotary(&[(constants::SPEED, constants::STOP.into())]);
        let (top, last_stop, first_slow, last_slow, first_fast) = (127.0, 42.0, 43.0, 84.0, 85.0);
        let mut speed_at = |value: f64| {
            rotary.move_speed(value / top);
            rotary.speed
        };
        assert_eq!(speed_at(0.0), RotorSpeed::Stop);
        assert_eq!(speed_at(last_stop), RotorSpeed::Stop);
        assert_eq!(speed_at(first_slow), RotorSpeed::Slow);
        assert_eq!(speed_at(last_slow), RotorSpeed::Slow);
        assert_eq!(speed_at(first_fast), RotorSpeed::Fast);
        assert_eq!(speed_at(top), RotorSpeed::Fast);
    }
}
