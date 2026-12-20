// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of Drone's Drone mode, after the signal path of a boutique drone module's user guide: two oscillators that
//! pull on each other and drift, crossfaded, overdriven into a band-pass the motion sweeps, a howl at the band's
//! frequency, a clean four-pole low-pass the free-running envelope moves, a sub divided down from Osc 1, and a stereo
//! side from all-passes (`.claude/notes/synthesis/DRONE.md`).
//!
//! The waves are the program's band-limited ones (`dsp/blep.rs`, after stmlib's polyBLEP, Emilie Gillet, MIT); the
//! overdrive, the band-pass and the howl run at twice the rate between halfbands (`dsp/oversample.rs`, after Laurent de
//! Soras's hiir, WTFPL), the overdrive a tanh averaged by its antiderivative as Ultrasawrus's Drive is
//! (`dsp/saturation.rs`, after Parker, Zavalishin and Le Bivic, DAFx 2016); the filters are trapezoidal state-variable
//! filters (`dsp/svf.rs`, after Andrew Simper and Vadim Zavalishin); the soft limit is after stmlib's SoftLimit (MIT);
//! the all-passes after Open303 (Robin Schmidt, MIT). The oscillators' pull is the injection locking of Adler's equation
//! (Proceedings of the IRE, 1946) as a relaxation oscillator's threshold is nudged; the implementation here is our own.

use llamatron_core::editing::described::HasSettings;

use super::drift::{DriftState, DriftUnit, Drifted, DRIFTING};
use super::motion::{MotionPace, MotionSettings, MotionState, MotionValues};
use super::settings::{DroneOscillators, DroneWave, SubOctaves};
use super::{
    BALANCE, DETUNE, DIRT, ENV_AMOUNT, ENV_TIME, FREQ, FREQ_HERTZ, GATE, GLIDE, HOWL, INTERVAL,
    MOST_DETUNE, OSC1_WAVE, OSC2_WAVE, PULL, PULSE, PULSE_AMOUNT, RESO, SLIDE, SPEED, SUB,
    SUB_LEVEL, SWEEP, WANDER,
};
use crate::dsp::blep::{pulse, saw, sine, triangle};
use crate::dsp::one_pole::OnePoleAllpass;
use crate::dsp::oversample::Halfband;
use crate::dsp::saturation::{soft_limit, SmoothTanh};
use crate::dsp::svf::{integrator_gain, Svf, SvfCoefficients};
use crate::dsp::{
    BUTTERWORTH_FOUR_Q, CENTS_A_SEMITONE, HALF, HIGHEST_SHARE, MILLISECONDS_A_SECOND, PERCENT,
    TWICE,
};
use crate::synth::oscillators::{
    free_phase, frequency_of, type_move, OscillatorModulation, OscillatorSample, OscillatorState,
    SampledNote,
};

/// How many oscillators run: Osc 1, Osc 2 and the howl, in that order.
const OSCILLATORS: usize = 3;
const OSC1: usize = 0;
const OSC2: usize = 1;
const HOWL_PLACE: usize = 2;
/// How far one wrap nudges another oscillator near the top of its ramp at full Pull, in cycles; how near the top it must
/// be, as a share of a cycle; and the share of what is owed taken into the step each sample.
const PULL_MOST: f64 = 0.004;
const PULL_REACH: f64 = 0.05;
const PULL_SHARE: f64 = 0.25;
/// Dirt at full multiplies the mix's level by one more than this; the bias at full Dirt that gives even harmonics.
const DIRT_MOST: f64 = 9.0;
const DIRT_BIAS: f64 = 0.15;
/// Reso's Q at none and at full.
const Q_LEAST: f64 = 0.7;
const Q_MOST: f64 = 16.0;
/// The band's reach in octaves at full Sweep and full Pulse amt, and where it is held, in hertz.
const SWEEP_OCTAVES: f64 = 2.0;
const PULSE_OCTAVES: f64 = 2.0;
const LOWEST_BAND: f64 = 20.0;
const HIGHEST_BAND: f64 = 18_000.0;
/// The howl's level at full Howl.
const HOWL_GAIN: f64 = 0.5;
/// The low-pass's two-pole stages, the Butterworth fourth order's.
const LOW_PASS_STAGES: usize = BUTTERWORTH_FOUR_Q.len();
/// How many samples the band runs a sample at, twice the rate.
const OVERSAMPLING: usize = 2;
/// The low-pass fully open, in hertz, and how many octaves at full Env amt close it to 15 Hz.
const LOW_PASS_OPEN: f64 = 18_000.0;
const LOW_PASS_OCTAVES: f64 = 10.23;
/// The sub's level at full Sub level.
const SUB_GAIN: f64 = 0.6;
/// The side's all-passes, in hertz, and how much of the side is heard.
const SIDE_PASSES: usize = 2;
const SIDE_CUTOFFS: [f64; SIDE_PASSES] = [300.0, 1_800.0];
const SIDE_WIDTH: f64 = 0.35;
/// The whole voice's level, before the entry's level match.
const OUTPUT_GAIN: f64 = 0.8;
/// How many samples the coefficients and the drift last before they are worked out again.
const CONTROL_SPAN: u32 = 16;
/// How long the glide takes against its time constant: within 5% of a new note after the Glide.
const GLIDE_CONSTANTS: f64 = 3.0;
/// Env time and Speed are held in tenths of a second.
const TENTHS_A_SECOND: f64 = 10.0;

/// Drone's Drone mode as a patch compiles it: its shares from 0 to 1, its times in seconds, and what sets the
/// instrument's apart.
pub struct Drone {
    waves: [DroneWave; DRIFTING],
    interval: f64,
    detune: f64,
    balance: f64,
    pull: f64,
    dirt: f64,
    freq: f64,
    reso: f64,
    howl: f64,
    envelope_seconds: f64,
    env_amount: f64,
    sub: SubOctaves,
    sub_level: f64,
    speed_seconds: f64,
    pulses: f64,
    sweep: f64,
    pulse_amount: f64,
    slide: f64,
    wander: f64,
    glide_seconds: f64,
    joins_notes: bool,
    unit: DriftUnit,
    rate: f64,
}

/// What the moved settings and the coefficients come to over a span of samples.
#[derive(Clone, Copy, Default)]
struct Controls {
    balance: f64,
    pull: f64,
    drive: f64,
    bias: f64,
    howl: f64,
    sub_level: f64,
    wander: f64,
    detune_cents: f64,
    damping: f64,
    drifted: Drifted,
    pace: MotionPace,
}

/// What a voice of Drone keeps from sample to sample.
#[derive(Clone, Copy, Default)]
pub(crate) struct DroneState {
    is_started: bool,
    pitch: f64,
    phases: [f64; OSCILLATORS],
    owed: [f64; OSCILLATORS],
    /// How many of Osc 1's cycles have passed, counted round the sub's division.
    osc1_cycles: u32,
    last_howl: f64,
    motion: MotionState,
    values: MotionValues,
    drift: DriftState,
    controls: Controls,
    countdown: u32,
    halfband: Halfband,
    dirt: SmoothTanh,
    band: Svf,
    band_coefficients: SvfCoefficients,
    lows: [Svf; LOW_PASS_STAGES],
    low_coefficients: [SvfCoefficients; LOW_PASS_STAGES],
    howl_step: f64,
    sides: [OnePoleAllpass; SIDE_PASSES],
}

/// A share from a percent.
fn share(percent: i64) -> f64 {
    percent as f64 / PERCENT
}

/// A wave of a kind at a phase moving a step a sample.
#[inline]
fn wave(kind: DroneWave, place: f64, step: f64) -> f64 {
    match kind {
        DroneWave::Square => pulse(place, step, HALF),
        DroneWave::Triangle => triangle(place, step),
        DroneWave::Saw => saw(place, step),
    }
}

impl Drone {
    pub(crate) fn compiled(settings: &DroneOscillators, rate: f64) -> Drone {
        let tenths = |tenths: i64| tenths as f64 / TENTHS_A_SECOND;
        Drone {
            waves: [settings.get(&OSC1_WAVE), settings.get(&OSC2_WAVE)],
            interval: settings.get(&INTERVAL) as f64,
            detune: settings.get(&DETUNE) as f64,
            balance: share(settings.get(&BALANCE)),
            pull: share(settings.get(&PULL)),
            dirt: share(settings.get(&DIRT)),
            freq: settings.get(&FREQ) as f64,
            reso: share(settings.get(&RESO)),
            howl: share(settings.get(&HOWL)),
            envelope_seconds: tenths(settings.get(&ENV_TIME)),
            env_amount: share(settings.get(&ENV_AMOUNT)),
            sub: settings.get(&SUB),
            sub_level: share(settings.get(&SUB_LEVEL)),
            speed_seconds: tenths(settings.get(&SPEED)),
            pulses: settings.get(&PULSE).count(),
            sweep: share(settings.get(&SWEEP)),
            pulse_amount: share(settings.get(&PULSE_AMOUNT)),
            slide: share(settings.get(&SLIDE)),
            wander: share(settings.get(&WANDER)),
            glide_seconds: settings.get(&GLIDE) as f64 / MILLISECONDS_A_SECOND,
            joins_notes: settings.get(&GATE),
            unit: DriftUnit::default(),
            rate,
        }
    }

    /// The rate the band runs at, samples a second.
    fn band_rate(&self) -> f64 {
        OVERSAMPLING as f64 * self.rate
    }

    /// Set the instrument's parts apart from another's by its number.
    pub(crate) fn seed(&mut self, number: u64) {
        self.unit = DriftUnit::seeded(number);
    }

    /// Whether notes that touch are one held note (DroneGate).
    pub(crate) fn joins_notes(&self) -> bool {
        self.joins_notes
    }

    /// Set a voice going as its note begins: each oscillator at a phase of the note's own, the motion from its start,
    /// and the drift seeded by the note and the instrument.
    pub(crate) fn free_run(&self, state: &mut OscillatorState, random: f64) {
        let drone = &mut state.drone;
        *drone = DroneState::default();
        drone.phases = std::array::from_fn(|place| free_phase(random, place));
        drone.drift.begin(random, &self.unit);
        drone.sides = SIDE_CUTOFFS.map(|cutoff| OnePoleAllpass::new(cutoff, self.rate));
    }

    /// The settings moved by the Mod Matrix, each by a share of its whole range, the drift seconds into the note, and
    /// the motion's pace.
    fn controls(&self, drone: &DroneState, moves: &OscillatorModulation, seconds: f64) -> Controls {
        let of_type = &moves.of_type;
        let moved = |base: f64, index: usize| (base + of_type[index]).clamp(0.0, 1.0);
        let dirt = moved(self.dirt, type_move::DRONE_DIRT);
        let reso = moved(self.reso, type_move::DRONE_RESO);
        let slide = moved(self.slide, type_move::DRONE_SLIDE);
        let wander = moved(self.wander, type_move::DRONE_WANDER);
        let motion = MotionSettings {
            saw_seconds: self.speed_seconds,
            pulses: self.pulses,
            slide,
            envelope_seconds: self.envelope_seconds,
        };
        let pace = MotionPace::new(motion, self.rate);
        let whole_detune = TWICE * MOST_DETUNE as f64;
        Controls {
            balance: moved(self.balance, type_move::DRONE_BALANCE),
            pull: moved(self.pull, type_move::DRONE_PULL),
            drive: 1.0 + DIRT_MOST * dirt,
            bias: DIRT_BIAS * dirt,
            howl: moved(self.howl, type_move::DRONE_HOWL) * HOWL_GAIN,
            sub_level: moved(self.sub_level, type_move::DRONE_SUB_LEVEL) * SUB_GAIN,
            wander,
            detune_cents: self.detune + of_type[type_move::DRONE_DETUNE] * whole_detune,
            damping: 1.0 / (Q_LEAST * (Q_MOST / Q_LEAST).powf(reso)),
            drifted: drone.drift.drifted(seconds, wander, &self.unit),
            pace,
        }
    }

    /// Work out the moved settings, the drift and the filters' coefficients for the span ahead, from where the motion
    /// stands.
    fn update_controls(&self, drone: &mut DroneState, moves: &OscillatorModulation, seconds: f64) {
        let controls = self.controls(drone, moves, seconds);
        let of_type = &moves.of_type;
        let freq_octaves = (FREQ_HERTZ.1 as f64 / FREQ_HERTZ.0 as f64).log2();
        let moved = |base: f64, index: usize| (base + of_type[index]).clamp(0.0, 1.0);
        // Sweep's whole range runs from full one way to full the other.
        let sweep = (self.sweep + TWICE * of_type[type_move::DRONE_SWEEP]).clamp(-1.0, 1.0);
        let pulse_amount = moved(self.pulse_amount, type_move::DRONE_PULSE_AMOUNT);
        let values = drone.values;
        let octaves = self.freq.log2()
            + of_type[type_move::DRONE_FREQ] * freq_octaves
            + sweep * SWEEP_OCTAVES * values.saw
            + pulse_amount * PULSE_OCTAVES * values.pulse
            + controls.drifted.octaves;
        let band = octaves.exp2().clamp(LOWEST_BAND, HIGHEST_BAND);
        drone.band_coefficients =
            SvfCoefficients::new(integrator_gain(band, self.band_rate()), controls.damping);
        // The band is held within hearing and under half the rate, as every oscillator is, so the howl at it is too.
        drone.howl_step = band.min(HIGHEST_SHARE * self.rate) / self.rate;
        let env_amount = moved(self.env_amount, type_move::DRONE_ENV_AMOUNT);
        let closed = (1.0 - values.envelope) * env_amount * LOW_PASS_OCTAVES;
        let low = integrator_gain(LOW_PASS_OPEN * (-closed).exp2(), self.rate);
        drone.low_coefficients = BUTTERWORTH_FOUR_Q.map(|q| SvfCoefficients::new(low, 1.0 / q));
        drone.controls = controls;
    }

    /// Each oscillator's phase moved on a sample, Osc 1 and Osc 2 at their drifted pitches and the howl at the band's
    /// frequency, each nudged as the others wrap; their steps.
    #[inline]
    fn advance_phases(&self, drone: &mut DroneState, pitch: f64) -> [f64; OSCILLATORS] {
        let controls = drone.controls;
        let drifted = controls.drifted.semitones;
        let osc1 = pitch + drifted[OSC1];
        let osc2 = pitch + self.interval + controls.detune_cents / CENTS_A_SEMITONE + drifted[OSC2];
        let mut steps = [
            frequency_of(osc1) / self.rate * (1.0 - drone.drift.stray(OSC1)),
            frequency_of(osc2) / self.rate * (1.0 - drone.drift.stray(OSC2)),
            drone.howl_step,
        ];
        for (step, owed) in steps.iter_mut().zip(drone.owed.iter_mut()) {
            let taken = *owed * PULL_SHARE;
            *step += taken;
            *owed -= taken;
        }
        let mut wrapped = [false; OSCILLATORS];
        for place in 0..OSCILLATORS {
            drone.phases[place] += steps[place];
            if drone.phases[place] >= 1.0 {
                drone.phases[place] -= drone.phases[place].floor();
                wrapped[place] = true;
            }
        }
        // Only Osc 1 and Osc 2 pull: each wrap nudges every other oscillator near the top of its ramp.
        for source in [OSC1, OSC2].into_iter().filter(|source| wrapped[*source]) {
            drone.drift.begin_cycle(source, controls.wander);
            for place in (0..OSCILLATORS).filter(|place| *place != source) {
                let nearness = (-(1.0 - drone.phases[place]) / PULL_REACH).exp();
                drone.owed[place] += controls.pull * PULL_MOST * nearness;
            }
        }
        if wrapped[OSC1] {
            drone.osc1_cycles = (drone.osc1_cycles + 1) % self.sub.division();
        }
        steps
    }

    /// The sub: Osc 1 divided down, its phase Osc 1's with the cycles passed, so that it turns only where Osc 1's cycle
    /// begins.
    #[inline]
    fn sub(&self, drone: &DroneState, osc1_step: f64) -> f64 {
        if self.sub == SubOctaves::Off {
            return 0.0;
        }
        let division = f64::from(self.sub.division());
        let place = (drone.phases[OSC1] + f64::from(drone.osc1_cycles)) / division;
        pulse(place, osc1_step / division, HALF)
    }

    /// The mix overdriven into the band-pass with the howl, soft limited, at twice the rate.
    #[inline]
    fn band(drone: &mut DroneState, mix: f64, howl: f64) -> f64 {
        let controls = drone.controls;
        let offset = controls.bias.tanh();
        let (first, second) = drone.halfband.up(mix);
        let howls = [HALF * (drone.last_howl + howl), howl];
        let mut out = [0.0; OVERSAMPLING];
        for ((input, howl), out) in [first, second].into_iter().zip(howls).zip(out.iter_mut()) {
            let driven = drone.dirt.process(controls.drive * input + controls.bias) - offset;
            let band = drone.band.process(driven, &drone.band_coefficients).band;
            *out = soft_limit(controls.damping * band + controls.howl * howl);
        }
        drone.last_howl = howl;
        drone.halfband.down(out[0], out[1])
    }

    /// One sample of the voice, its left and right.
    #[inline]
    pub(crate) fn sample(
        &self,
        state: &mut OscillatorState,
        note: SampledNote,
    ) -> OscillatorSample {
        let drone = &mut state.drone;
        let target = note.pitch + note.moves.pitch;
        if !drone.is_started {
            drone.is_started = true;
            drone.pitch = target;
        }
        let glide = if self.glide_seconds > 0.0 {
            1.0 - (-GLIDE_CONSTANTS / (self.glide_seconds * self.rate)).exp()
        } else {
            1.0
        };
        drone.pitch += (target - drone.pitch) * glide;
        if drone.countdown == 0 {
            self.update_controls(drone, &note.moves, note.seconds);
            drone.countdown = CONTROL_SPAN;
        }
        drone.countdown -= 1;
        drone.values = drone.motion.advance(&drone.controls.pace);
        let phases = drone.phases;
        let heights = [drone.drift.height(OSC1), drone.drift.height(OSC2)];
        let steps = self.advance_phases(drone, drone.pitch);
        let controls = drone.controls;
        let osc1 = heights[OSC1] * wave(self.waves[OSC1], phases[OSC1], steps[OSC1]);
        let osc2 = heights[OSC2] * wave(self.waves[OSC2], phases[OSC2], steps[OSC2]);
        let mix = (1.0 - controls.balance) * osc1 + controls.balance * osc2;
        let howl = sine(phases[HOWL_PLACE]);
        let banded = Drone::band(drone, mix, howl);
        let [first, second] = drone.low_coefficients;
        let low = drone.lows[0].process(banded, &first).low;
        let low = drone.lows[1].process(low, &second).low;
        let shifted = drone.sides[0].process(low);
        let side = (drone.sides[1].process(shifted) - low) * SIDE_WIDTH;
        let sub = controls.sub_level * self.sub(drone, steps[OSC1]);
        let left = OUTPUT_GAIN * (low + side + sub);
        let right = OUTPUT_GAIN * (low - side + sub);
        OscillatorSample::stereo(left, right)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::RATE;

    /// The band-pass at full Reso never sounds by itself: struck once, it rings and dies away within a second, the
    /// Howl alone standing for the guide's self-oscillation.
    #[test]
    fn the_band_pass_at_full_reso_rings_and_dies_away() {
        let (hertz, quiet, seconds) = (1_000.0, 1e-6, 1.0);
        let twice = OVERSAMPLING as f64 * RATE;
        let coefficients = SvfCoefficients::new(integrator_gain(hertz, twice), 1.0 / Q_MOST);
        let mut band = Svf::default();
        let struck = band.process(1.0, &coefficients).band;
        let rung: Vec<f64> = (0..(seconds * twice) as usize)
            .map(|_| band.process(0.0, &coefficients).band)
            .collect();
        assert!(struck.abs() > quiet);
        let last = rung.last().copied().unwrap_or_default();
        assert!(last.abs() < quiet, "{last}");
    }
}
