// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of Drone's Drone mode, after the signal path of a boutique drone module's user guide: a ring of
//! oscillators (the swarm, `swarm.rs`) that pull on each other and drift, crossfaded, overdriven on each side into a
//! band-pass the motion sweeps, a howl at the band's frequency, a clean four-pole low-pass the free-running envelope
//! moves, a sub divided down from Osc 1, and a stereo side from all-passes (`.claude/notes/synthesis/DRONE.md`).
//!
//! The waves are the program's band-limited ones (`dsp/blep.rs`, after stmlib's polyBLEP, Emilie Gillet, MIT); the
//! overdrive, the band-pass and the howl run at twice the rate between halfbands, Growl's circuit at four times
//! (`dsp/oversample.rs`, after Laurent de Soras's hiir, WTFPL), the overdrive a tanh averaged by its antiderivative as Ultrasawrus's Drive is
//! (`dsp/saturation.rs`, after Parker, Zavalishin and Le Bivic, DAFx 2016); the filters are trapezoidal state-variable
//! filters (`dsp/svf.rs`, after Andrew Simper and Vadim Zavalishin); the soft limit is after stmlib's SoftLimit (MIT);
//! the all-passes after Open303 (Robin Schmidt, MIT). The oscillators' pull is the injection locking of Adler's equation
//! (Proceedings of the IRE, 1946) as a relaxation oscillator's threshold is nudged; the implementation here is our own.

use llamatron_core::editing::described::HasSettings;
use llamatron_math::constants::units::PAIR;

use super::dirt::DirtStage;
use super::drift::{DriftAmounts, DriftState, DriftUnit, Drifted, DroneGauge, Roughness};
use super::motion::{MotionPace, MotionSettings, MotionState, MotionValues};
use super::settings::{DroneBand, DroneDirt, DroneOscillators, DroneWave, SubOctaves};
use super::swarm::{group, slot, StereoLevels, Swarm, COMPANION_SLOT, MOST_VOICES, OSC2_GROUP};
use super::{
    BALANCE, BAND, CROSS_MOD, DETUNE, DIRT, DIRT_TYPE, ENV_AMOUNT, ENV_TIME, FREQ, FREQ_HERTZ,
    GATE, GLIDE, HOWL, INTERVAL, MOST_DETUNE, MOST_SPREAD, OSC1_WAVE, OSC2_WAVE, PARAMETER_DRIFT,
    PULL, PULSE, PULSE_AMOUNT, RASP, RESO, SLIDE, SPEED, SPREAD, STARTING_PULL, SUB, SUB_LEVEL,
    SWEEP, TUNING, VOICES, WANDER,
};
use crate::dsp::blep::{pulse, saw, sine, triangle};
use crate::dsp::one_pole::OnePoleAllpass;
use crate::dsp::oversample::Halfband;
use crate::dsp::saturation::soft_limit;
use crate::dsp::smoother::SETTLED;
use crate::dsp::svf::{integrator_gain, Svf, SvfCoefficients};
use crate::dsp::{
    BUTTERWORTH_FOUR_Q, CENTS_A_SEMITONE, HALF, HIGHEST_SHARE, MILLISECONDS_A_SECOND, PERCENT,
    TWICE,
};
use crate::synth::filters::growl::{CompiledGrowl, GrowlPeak, GrowlState, UNEVEN};
use crate::synth::filters::{CutoffAndResonance, FilterInput, FilterMode};
use crate::synth::oscillators::{
    free_phase, frequency_of, type_move, OscillatorModulation, OscillatorSample, OscillatorState,
    SampledNote,
};

/// The ring's first oscillator, Osc 1's, which the sub divides down.
const OSC1: usize = 0;
/// How far one wrap nudges another oscillator at the top of its ramp, in cycles, at the starting Pull for each share of
/// it, and the power its strength rises by with Pull from there, so that neighbors tug without locking at the start and
/// lock toward full Pull; how near the top it must be, as a share of a cycle; and the share of what is owed taken into
/// the step each sample.
const PULL_A_SHARE: f64 = 0.004;
const PULL_POWER: i32 = 3;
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
/// Growl's band-pass level against the clean band-pass's, so that the voice keeps the piano's loudness on either.
const GROWL_LEVEL: f64 = 0.36;
/// How far Osc 2 at full Cross mod bends each step of Osc 1's: by its wave's height, up to twice the step and down to a
/// standstill.
const CROSS_DEPTH: f64 = 1.0;
/// The low-pass's two-pole stages, the Butterworth fourth order's.
const LOW_PASS_STAGES: usize = BUTTERWORTH_FOUR_Q.len();
/// How many samples the band runs a sample at, twice the rate.
const OVERSAMPLING: usize = 2;
/// The halfbands Growl's circuit runs behind at the voice's rate: two, four times the voice's rate, where Drone's
/// stray tones at the starting Dirt and Reso measure 63 dB down or better at every band setting.
const GROWL_HALFBANDS: usize = 2;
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
    waves: [DroneWave; PAIR],
    swarm: Swarm,
    interval: f64,
    detune: f64,
    balance: f64,
    /// Spread, in cents.
    spread: f64,
    cross_mod: f64,
    rasp: f64,
    pull: f64,
    dirt: f64,
    path: BandPath,
    growl_uneven: f64,
    growl_seed: u64,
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
    parameter_drift: f64,
    glide_seconds: f64,
    joins_notes: bool,
    unit: DriftUnit,
    rate: f64,
}

/// What the moved settings and the coefficients come to over a span of samples.
#[derive(Clone, Copy, Default)]
struct Controls {
    levels: StereoLevels,
    semitones: [f64; MOST_VOICES],
    band_coefficients: SvfCoefficients,
    low_coefficients: [SvfCoefficients; LOW_PASS_STAGES],
    /// How far a wrap nudges a neighbor at the top of its ramp, in cycles.
    nudge: f64,
    /// How far Osc 2's wave bends Osc 1's step, as a share of it, and how rough each cycle is.
    cross: f64,
    roughness: Roughness,
    /// The share of the way to a new pitch the glide moves each sample.
    glide: f64,
    drive: f64,
    bias: f64,
    /// What the Dirt curve gives at the bias alone, taken away so that silence stays silent.
    rest: f64,
    /// The band's center in hertz and Reso from 0 to 1, as Growl reads them, and Growl at Dirt's Drive.
    band_hertz: f64,
    resonance: f64,
    growl: DroneGrowl,
    howl: f64,
    sub_level: f64,
    detune_cents: f64,
    damping: f64,
    drifted: Drifted,
    pace: MotionPace,
}

/// What moves the settings over a span: the Mod Matrix's moves, each a share of a setting's whole range, and where the
/// drift stands.
struct Moved<'a> {
    of_type: &'a [f64],
    drifted: Drifted,
}

impl Moved<'_> {
    /// How far Parameter drift has moved a gauge, as a share of its whole range.
    fn drift(&self, gauge: DroneGauge) -> f64 {
        self.drifted.gauge(gauge)
    }

    /// A share moved by the Mod Matrix and by its gauge's drift, held from 0 to 1.
    fn share(&self, base: f64, index: usize, gauge: DroneGauge) -> f64 {
        (base + self.of_type[index] + self.drift(gauge)).clamp(0.0, 1.0)
    }

    /// A share the Mod Matrix does not move, moved by its gauge's drift, held from 0 to 1.
    fn unmoved_share(&self, base: f64, gauge: DroneGauge) -> f64 {
        (base + self.drift(gauge)).clamp(0.0, 1.0)
    }

    /// A time in seconds drifted by its gauge's share of itself, as a timing part's tolerance moves it: a share of a
    /// time's whole range would move a short time by more than its length.
    fn time(&self, seconds: f64, gauge: DroneGauge) -> f64 {
        seconds * (1.0 + self.drift(gauge))
    }
}

/// Which curve Dirt drives through and which band-pass follows it, and the rate the voice plays at.
#[derive(Clone, Copy)]
struct BandPath {
    dirt: DroneDirt,
    band: DroneBand,
    rate: f64,
}

/// The Growl filter's circuit as Drone drives it: its band-pass, at Drone's Dirt, seeded by the instrument.
#[derive(Clone, Copy)]
struct DroneGrowl(CompiledGrowl);

impl Default for DroneGrowl {
    fn default() -> DroneGrowl {
        DroneGrowl::new(0.0, 0.0)
    }
}

impl DroneGrowl {
    /// The band-pass at a Drive and an Uneven from 0 to 1, its circuit behind the band's halfbands.
    fn new(drive: f64, uneven: f64) -> DroneGrowl {
        let growl = CompiledGrowl::new(drive, uneven, GrowlPeak::default(), FilterMode::Band);
        DroneGrowl(growl.with_halfbands(GROWL_HALFBANDS))
    }
}

/// The Dirt stage, the band and the low-pass of one side, which the ring's mix for that side runs through; Growl's
/// circuit, made the first time it plays, runs at the voice's rate between a halfband down and back up.
#[derive(Clone, Copy, Default)]
struct DroneChannel {
    halfband: Halfband,
    dirt: DirtStage,
    band: Svf,
    growl_halfband: Halfband,
    growl: Option<GrowlState>,
    lows: [Svf; LOW_PASS_STAGES],
}

/// What a voice of Drone keeps from sample to sample: the ring's phases and what each is owed of a nudge, the howl's
/// likewise, and each side's band and low-pass.
#[derive(Clone, Copy, Default)]
pub(crate) struct DroneState {
    is_started: bool,
    pitch: f64,
    phases: [f64; MOST_VOICES],
    owed: [f64; MOST_VOICES],
    /// Each oscillator's wave at the last sample, which Cross mod bends Osc 1's by.
    shapes: [f64; MOST_VOICES],
    howl_phase: f64,
    howl_owed: f64,
    /// How many of Osc 1's cycles have passed, counted round the sub's division.
    osc1_cycles: u32,
    last_howl: f64,
    motion: MotionState,
    values: MotionValues,
    drift: DriftState,
    controls: Controls,
    countdown: u32,
    channels: [DroneChannel; PAIR],
    howl_step: f64,
    sides: [OnePoleAllpass; SIDE_PASSES],
}

/// A share from a percent.
fn share(percent: i64) -> f64 {
    percent as f64 / PERCENT
}

/// How far a wrap nudges a neighbor at the top of its ramp at a share of full Pull, in cycles: a straight line's
/// strength at the starting Pull, rising by a power from there.
fn nudge(pull: f64) -> f64 {
    let starting = share(STARTING_PULL);
    PULL_A_SHARE * starting * (pull / starting).powi(PULL_POWER)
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
            swarm: Swarm::new(
                settings.get(&VOICES) as usize,
                settings.get(&TUNING),
                settings.get(&SPREAD) as f64,
            ),
            interval: settings.get(&INTERVAL) as f64,
            detune: settings.get(&DETUNE) as f64,
            balance: share(settings.get(&BALANCE)),
            spread: settings.get(&SPREAD) as f64,
            cross_mod: share(settings.get(&CROSS_MOD)),
            rasp: share(settings.get(&RASP)),
            pull: share(settings.get(&PULL)),
            dirt: share(settings.get(&DIRT)),
            path: BandPath { dirt: settings.get(&DIRT_TYPE), band: settings.get(&BAND), rate },
            growl_uneven: share(UNEVEN.default_value()),
            growl_seed: 0,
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
            parameter_drift: share(settings.get(&PARAMETER_DRIFT)),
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
        self.growl_seed = number;
    }

    /// The Growl circuit's band-pass at a Dirt from 0 to 1 as its Drive, its unit the instrument's.
    fn growl(&self, dirt: f64) -> DroneGrowl {
        let mut growl = DroneGrowl::new(dirt, self.growl_uneven);
        growl.0.seed(self.growl_seed);
        growl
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
        drone.phases = std::array::from_fn(|place| free_phase(random, slot(place)));
        drone.howl_phase = free_phase(random, COMPANION_SLOT);
        drone.drift.begin(random, &self.unit);
        drone.sides = SIDE_CUTOFFS.map(|cutoff| OnePoleAllpass::new(cutoff, self.rate));
    }

    /// The settings moved by the Mod Matrix and by Parameter drift, each by a share of its whole range, the drift, and
    /// the motion's pace.
    fn controls(&self, moved: &Moved<'_>, wander: f64) -> Controls {
        let dirt = moved.share(self.dirt, type_move::DRONE_DIRT, DroneGauge::Dirt);
        let reso = moved.share(self.reso, type_move::DRONE_RESO, DroneGauge::Reso);
        let motion = MotionSettings {
            saw_seconds: moved.time(self.speed_seconds, DroneGauge::Speed),
            pulses: self.pulses,
            slide: moved.share(self.slide, type_move::DRONE_SLIDE, DroneGauge::Slide),
            envelope_seconds: moved.time(self.envelope_seconds, DroneGauge::EnvTime),
        };
        let whole_detune = TWICE * MOST_DETUNE as f64;
        let detune_move = moved.of_type[type_move::DRONE_DETUNE] + moved.drift(DroneGauge::Detune);
        let detune_cents = self.detune + detune_move * whole_detune;
        let spread_cents =
            (self.spread + moved.drift(DroneGauge::Spread) * MOST_SPREAD as f64).max(0.0);
        let bias = DIRT_BIAS * dirt;
        let glide_seconds = moved.time(self.glide_seconds, DroneGauge::Glide);
        Controls {
            levels: self.swarm.levels(moved.share(
                self.balance,
                type_move::DRONE_BALANCE,
                DroneGauge::Balance,
            )),
            semitones: self.swarm.semitones(detune_cents, spread_cents),
            nudge: nudge(moved.share(self.pull, type_move::DRONE_PULL, DroneGauge::Pull)),
            cross: moved.unmoved_share(self.cross_mod, DroneGauge::CrossMod) * CROSS_DEPTH,
            roughness: Roughness { wander, rasp: moved.unmoved_share(self.rasp, DroneGauge::Rasp) },
            glide: if glide_seconds > 0.0 {
                1.0 - (-GLIDE_CONSTANTS / (glide_seconds * self.rate)).exp()
            } else {
                1.0
            },
            drive: 1.0 + DIRT_MOST * dirt,
            bias,
            rest: self.path.dirt.value(bias),
            resonance: reso,
            growl: self.growl(dirt),
            howl: moved.share(self.howl, type_move::DRONE_HOWL, DroneGauge::Howl) * HOWL_GAIN,
            sub_level: moved.share(
                self.sub_level,
                type_move::DRONE_SUB_LEVEL,
                DroneGauge::SubLevel,
            ) * SUB_GAIN,
            detune_cents,
            damping: 1.0 / (Q_LEAST * (Q_MOST / Q_LEAST).powf(reso)),
            drifted: moved.drifted,
            pace: MotionPace::new(motion, self.rate),
            // The filters' coefficients follow from these, worked out by `update_controls`.
            ..Controls::default()
        }
    }

    /// Work out the moved settings, the drift and the filters' coefficients for the span ahead, from where the motion
    /// stands.
    fn update_controls(&self, drone: &mut DroneState, moves: &OscillatorModulation, seconds: f64) {
        let of_type = &moves.of_type;
        let wander = (self.wander + of_type[type_move::DRONE_WANDER]).clamp(0.0, 1.0);
        let amounts = DriftAmounts::new(wander, self.parameter_drift, &self.swarm);
        let moved = Moved { of_type, drifted: drone.drift.drifted(seconds, amounts, &self.unit) };
        let mut controls = self.controls(&moved, wander);
        let freq_octaves = (FREQ_HERTZ.1 as f64 / FREQ_HERTZ.0 as f64).log2();
        // Sweep's whole range runs from full one way to full the other.
        let sweep_move = of_type[type_move::DRONE_SWEEP] + moved.drift(DroneGauge::Sweep);
        let sweep = (self.sweep + TWICE * sweep_move).clamp(-1.0, 1.0);
        let pulse_amount =
            moved.share(self.pulse_amount, type_move::DRONE_PULSE_AMOUNT, DroneGauge::PulseAmount);
        let values = drone.values;
        let octaves = self.freq.log2()
            + of_type[type_move::DRONE_FREQ] * freq_octaves
            + sweep * SWEEP_OCTAVES * values.saw
            + pulse_amount * PULSE_OCTAVES * values.pulse
            + controls.drifted.octaves;
        let band = octaves.exp2().clamp(LOWEST_BAND, HIGHEST_BAND);
        controls.band_hertz = band;
        controls.band_coefficients =
            SvfCoefficients::new(integrator_gain(band, self.band_rate()), controls.damping);
        // The band is held within hearing and under half the rate, as every oscillator is, so the howl at it is too.
        drone.howl_step = band.min(HIGHEST_SHARE * self.rate) / self.rate;
        let env_amount =
            moved.share(self.env_amount, type_move::DRONE_ENV_AMOUNT, DroneGauge::EnvAmount);
        let closed = (1.0 - values.envelope) * env_amount * LOW_PASS_OCTAVES;
        let low = integrator_gain(LOW_PASS_OPEN * (-closed).exp2(), self.rate);
        controls.low_coefficients = BUTTERWORTH_FOUR_Q.map(|q| SvfCoefficients::new(low, 1.0 / q));
        drone.controls = controls;
    }

    /// Each oscillator of the ring's step a sample at its drifted pitch: its distance from its place in the first pair,
    /// and Osc 2's Interval and Detune where it takes Osc 2's pitch; each of Osc 1's bent by its pair's Osc 2 as Cross
    /// mod sets, held between a standstill and under half the rate.
    #[inline]
    fn ring_steps(&self, drone: &DroneState, pitch: f64) -> [f64; MOST_VOICES] {
        let controls = &drone.controls;
        let voices = self.swarm.voices();
        let mut steps = [0.0; MOST_VOICES];
        for (oscillator, step) in steps.iter_mut().enumerate().take(voices) {
            let is_osc2 = group(oscillator) == OSC2_GROUP;
            let tuned = pitch + controls.semitones[oscillator];
            let tuned = if is_osc2 {
                tuned + self.interval + controls.detune_cents / CENTS_A_SEMITONE
            } else {
                tuned
            };
            let drifted = tuned + controls.drifted.semitones[oscillator];
            *step = frequency_of(drifted) / self.rate * (1.0 - drone.drift.stray(oscillator));
            let partner = oscillator + OSC2_GROUP;
            if !is_osc2 && partner < voices {
                let bent = *step * (1.0 + controls.cross * drone.shapes[partner]);
                *step = bent.clamp(0.0, HIGHEST_SHARE);
            }
        }
        steps
    }

    /// Each oscillator's phase moved on a sample, the ring's at their pitches and the howl at the band's frequency, each
    /// nudged as its neighbors wrap; the ring's steps.
    #[inline]
    fn advance_phases(&self, drone: &mut DroneState, pitch: f64) -> [f64; MOST_VOICES] {
        let voices = self.swarm.voices();
        let mut steps = self.ring_steps(drone, pitch);
        let mut wrapped = [false; MOST_VOICES];
        for oscillator in 0..voices {
            wrapped[oscillator] = advance_phase(
                &mut drone.phases[oscillator],
                &mut drone.owed[oscillator],
                &mut steps[oscillator],
            );
        }
        let mut howl_step = drone.howl_step;
        advance_phase(&mut drone.howl_phase, &mut drone.howl_owed, &mut howl_step);
        // Only the ring pulls: each wrap nudges its neighbors, and the howl, near the top of their ramps.
        let nudge = drone.controls.nudge;
        let nearness = |phase: f64| (-(1.0 - phase) / PULL_REACH).exp();
        for source in (0..voices).filter(|source| wrapped[*source]) {
            drone.drift.begin_cycle(source, drone.controls.roughness);
            for place in self.swarm.neighbors(source) {
                drone.owed[place] += nudge * nearness(drone.phases[place]);
            }
            drone.howl_owed += nudge * nearness(drone.howl_phase) * self.swarm.howl_share();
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

    /// The ring's mix on each side, Balance crossfading Osc 1's oscillators into Osc 2's; each oscillator's wave stored
    /// in its shape for Cross mod to read.
    #[inline]
    fn mix(
        &self,
        levels: &StereoLevels,
        ring: &RingWaves,
        shapes: &mut [f64; MOST_VOICES],
    ) -> [f64; PAIR] {
        let (mut left, mut right) = (0.0, 0.0);
        for oscillator in 0..self.swarm.voices() {
            let kind = self.waves[group(oscillator)];
            let shape = wave(kind, ring.phases[oscillator], ring.steps[oscillator]);
            shapes[oscillator] = shape;
            let heard = ring.heights[oscillator] * shape;
            left += levels.left[oscillator] * heard;
            right += levels.right[oscillator] * heard;
        }
        [left, right]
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
        if drone.countdown == 0 {
            self.update_controls(drone, &note.moves, note.seconds);
            drone.countdown = CONTROL_SPAN;
        }
        drone.countdown -= 1;
        drone.pitch += (target - drone.pitch) * drone.controls.glide;
        drone.values = drone.motion.advance(&drone.controls.pace);
        let phases = drone.phases;
        let howl = sine(drone.howl_phase);
        let heights = std::array::from_fn(|oscillator| drone.drift.height(oscillator));
        let steps = self.advance_phases(drone, drone.pitch);
        let controls = drone.controls;
        let ring = RingWaves { phases, heights, steps };
        let mixes = self.mix(&controls.levels, &ring, &mut drone.shapes);
        let howls = [HALF * (drone.last_howl + howl), howl];
        let channels = self.swarm.channels();
        let mut lows = [0.0; PAIR];
        let sides = drone.channels.iter_mut().zip(mixes).zip(lows.iter_mut()).take(channels);
        for ((channel, mix), low) in sides {
            *low = channel.process(SideInput { mix, howls }, &controls, &self.path);
        }
        drone.last_howl = howl;
        // Where every oscillator sits in the middle, the one side worked out is both.
        let (left_low, right_low) = (lows[0], lows[channels - 1]);
        let middle = HALF * (left_low + right_low);
        let shifted = drone.sides[0].process(middle);
        let side = (drone.sides[1].process(shifted) - middle) * SIDE_WIDTH;
        let sub = controls.sub_level * self.sub(drone, steps[OSC1]);
        let left = OUTPUT_GAIN * (left_low + side + sub);
        let right = OUTPUT_GAIN * (right_low - side + sub);
        OscillatorSample::stereo(left, right)
    }
}

/// What one side takes in at a sample: the ring's mix for it, and the howl at the two moments of twice the rate.
#[derive(Clone, Copy)]
struct SideInput {
    mix: f64,
    howls: [f64; OVERSAMPLING],
}

/// The ring's oscillators at a sample: each one's phase, its height this cycle and its step.
struct RingWaves {
    phases: [f64; MOST_VOICES],
    heights: [f64; MOST_VOICES],
    steps: [f64; MOST_VOICES],
}

/// A phase moved on by its step, a share of what it is owed of its nudges taken into the step; whether it wrapped.
#[inline]
fn advance_phase(phase: &mut f64, owed: &mut f64, step: &mut f64) -> bool {
    let taken = *owed * PULL_SHARE;
    *step += taken;
    *owed -= taken;
    *phase += *step;
    if *phase >= 1.0 {
        *phase -= phase.floor();
        true
    } else {
        false
    }
}

impl DroneChannel {
    /// One side's mix overdriven through its Dirt curve into the band-pass with the howl, soft limited, at twice the
    /// rate, then through the low-pass.
    #[inline]
    fn process(&mut self, side: SideInput, controls: &Controls, path: &BandPath) -> f64 {
        let SideInput { mix, howls } = side;
        let (first, second) = self.halfband.up(mix);
        let driven = [first, second].map(|input| {
            self.dirt.process(path.dirt, controls.drive * input + controls.bias) - controls.rest
        });
        let bands = match path.band {
            DroneBand::Clean => driven.map(|driven| {
                controls.damping * self.band.process(driven, &controls.band_coefficients).band
            }),
            DroneBand::Growl => self.growl_band(driven, controls, path.rate),
        };
        let mut out = [0.0; OVERSAMPLING];
        for ((band, howl), out) in bands.into_iter().zip(howls).zip(out.iter_mut()) {
            *out = soft_limit(band + controls.howl * howl);
        }
        let banded = self.halfband.down(out[0], out[1]);
        let [first, second] = controls.low_coefficients;
        let low = self.lows[0].process(banded, &first).low;
        self.lows[1].process(low, &second).low
    }

    /// Two driven samples at twice the rate through the Growl circuit's band-pass: brought down to the voice's rate,
    /// which takes away what the Dirt curve leaves above it, run behind the circuit's halfbands, and back up.
    #[inline]
    fn growl_band(
        &mut self,
        driven: [f64; OVERSAMPLING],
        controls: &Controls,
        rate: f64,
    ) -> [f64; OVERSAMPLING] {
        let input = self.growl_halfband.down(driven[0], driven[1]);
        let growl = self.growl.get_or_insert_with(|| GrowlState::new(rate));
        let tuned =
            CutoffAndResonance { cutoff: controls.band_hertz, resonance: controls.resonance };
        let sample = FilterInput { input, rate, edit_left: SETTLED };
        let banded = growl.process(&controls.growl.0, tuned, sample);
        let (first, second) = self.growl_halfband.up(GROWL_LEVEL * banded);
        [first, second]
    }
}

#[cfg(test)]
mod tests {
    use super::super::swarm::FEWEST_VOICES;
    use super::super::STARTING_INTERVAL;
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

    /// The note the ring is held on, C below middle C; the instrument's number and the notes' draws; how long a note
    /// is held and from which second its phases are read; how often they are read, in samples.
    const RING_PITCH: f64 = 48.0;
    const INSTRUMENT: u64 = 1;
    const NOTE_DRAWS: [f64; 3] = [0.37, 0.61, 0.83];
    const HELD_SECONDS: f64 = 6.0;
    const READ_FROM_SECONDS: f64 = 1.0;
    const READ_EVERY: usize = 480;
    /// How far, in cycles, the phases of two oscillators that are free move apart over the five seconds at the least, and
    /// those of two that are locked at the most.
    const FREE_MOVEMENT: f64 = 0.5;
    const LOCKED_MOVEMENT: f64 = 0.25;
    /// Osc 1's and Osc 2's cycles at the starting Interval, a fifth: three of Osc 1's to two of Osc 2's.
    const FIFTH_CYCLES: (f64, f64) = (3.0, 2.0);
    /// Full Pull, in percent, where neighbors lock.
    const FULL_PULL: i64 = crate::FULL_PERCENT;

    /// A Drone at its defaults but for the settings given, and Rasp and Parameter drift at none.
    fn a_drone(voices: i64, pull: i64, interval: i64) -> Drone {
        use llamatron_core::editing::described::HasLayout;
        let mut settings =
            DroneOscillators::of(llamatron_core::editing::settings::Settings::default());
        // Rasp's roughness and Parameter drift's straying of Pull each keep oscillators from locking at full Pull.
        let (smooth, steady) = (0, 0);
        let own = [
            (&VOICES, voices),
            (&PULL, pull),
            (&INTERVAL, interval),
            (&RASP, smooth),
            (&PARAMETER_DRIFT, steady),
        ];
        for (setting, value) in own {
            assert!(settings.set(setting, Some(value)).is_ok());
        }
        let mut drone = Drone::compiled(&settings, RATE);
        drone.seed(INSTRUMENT);
        drone
    }

    /// Each oscillator's cycles counted from the note's start, read every few samples from the reading's first second.
    fn counted_cycles(drone: &Drone, draw: f64) -> Vec<[f64; MOST_VOICES]> {
        let mut state = OscillatorState::default();
        drone.free_run(&mut state, draw);
        let (mut wraps, mut last) = ([0.0; MOST_VOICES], state.drone.phases);
        let mut read = Vec::new();
        for at in 0..(HELD_SECONDS * RATE) as usize {
            drone.sample(&mut state, SampledNote::unmoved(RING_PITCH).at(at as f64 / RATE));
            let now = state.drone.phases;
            for (oscillator, wrapped) in wraps.iter_mut().enumerate() {
                if now[oscillator] < last[oscillator] {
                    *wrapped += 1.0;
                }
            }
            last = now;
            if at >= (READ_FROM_SECONDS * RATE) as usize && at % READ_EVERY == 0 {
                read.push(std::array::from_fn(|oscillator| wraps[oscillator] + now[oscillator]));
            }
        }
        read
    }

    /// How far two oscillators' phases moved apart over the reading, in cycles, each counted against its share of the
    /// other's: equal shares in unison, three to two at a fifth.
    fn movement(
        read: &[[f64; MOST_VOICES]],
        (first, second): (usize, usize),
        shares: (f64, f64),
    ) -> f64 {
        let apart: Vec<f64> = read
            .iter()
            .map(|cycles| shares.0 * cycles[first] - shares.1 * cycles[second])
            .collect();
        let least = apart.iter().copied().fold(f64::MAX, f64::min);
        apart.iter().copied().fold(f64::MIN, f64::max) - least
    }

    /// The shares two oscillators of the ring are counted by at the starting Interval: equal within Osc 1's or Osc 2's
    /// group, three of Osc 1's to two of Osc 2's between them.
    fn shares(first: usize, second: usize) -> ((usize, usize), (f64, f64)) {
        match (group(first) == OSC2_GROUP, group(second) == OSC2_GROUP) {
            (false, true) => ((first, second), FIFTH_CYCLES),
            (true, false) => ((second, first), FIFTH_CYCLES),
            _ => ((first, second), (1.0, 1.0)),
        }
    }

    /// At its defaults, Pull at its start among them, no two of six oscillators stay locked: every two's phases move
    /// apart by half a cycle or more over five seconds.
    #[test]
    fn at_the_starting_pull_no_two_oscillators_of_the_swarm_lock() {
        let drone = a_drone(MOST_VOICES as i64, STARTING_PULL, STARTING_INTERVAL);
        for draw in NOTE_DRAWS {
            let read = counted_cycles(&drone, draw);
            for first in 0..MOST_VOICES {
                for second in first + 1..MOST_VOICES {
                    let (pair, counted) = shares(first, second);
                    let moved = movement(&read, pair, counted);
                    assert!(moved > FREE_MOVEMENT, "{draw}: {first} and {second} moved {moved}");
                }
            }
        }
    }

    /// At full Pull, Osc 1 and Osc 2 lock at their fifth: their phases move apart by under a quarter of a cycle over five
    /// seconds, where at the starting Pull they move more than half a cycle.
    #[test]
    fn at_full_pull_osc_1_and_osc_2_lock() {
        let fewest = FEWEST_VOICES as i64;
        let moved = |pull: i64, draw: f64| {
            let read = counted_cycles(&a_drone(fewest, pull, STARTING_INTERVAL), draw);
            movement(&read, (OSC1, OSC2_GROUP), FIFTH_CYCLES)
        };
        for draw in NOTE_DRAWS {
            assert!(moved(STARTING_PULL, draw) > FREE_MOVEMENT);
            let locked = moved(FULL_PULL, draw);
            assert!(locked < LOCKED_MOVEMENT, "{draw}: {locked}");
        }
    }

    /// How long and how often the controls are read for Parameter drift, in seconds.
    const DRIFT_SECONDS: usize = 30;
    const DRIFT_READS_A_SECOND: usize = 10;
    /// How many of the voice's gauges are read.
    const GAUGES_READ: usize = 11;

    /// What the gauges come to as the voice plays them, read over thirty seconds at a Parameter drift: Dirt's drive,
    /// Reso's damping, Pull's nudge, Howl, Sub level, Glide, Cross mod, Rasp, Detune, Balance's level and the band.
    fn gauges_read(parameter_drift: i64) -> Vec<[f64; GAUGES_READ]> {
        use llamatron_core::editing::described::HasLayout;
        let mut settings =
            DroneOscillators::of(llamatron_core::editing::settings::Settings::default());
        assert!(settings.set(&PARAMETER_DRIFT, Some(parameter_drift)).is_ok());
        let mut drone = Drone::compiled(&settings, RATE);
        drone.seed(INSTRUMENT);
        let mut state = OscillatorState::default();
        drone.free_run(&mut state, NOTE_DRAWS[0]);
        let moves = OscillatorModulation::default();
        (0..DRIFT_SECONDS * DRIFT_READS_A_SECOND)
            .map(|read| {
                let seconds = read as f64 / DRIFT_READS_A_SECOND as f64;
                drone.update_controls(&mut state.drone, &moves, seconds);
                let controls = &state.drone.controls;
                [
                    controls.drive,
                    controls.damping,
                    controls.nudge,
                    controls.howl,
                    controls.sub_level,
                    controls.glide,
                    controls.cross,
                    controls.roughness.rasp,
                    controls.detune_cents,
                    controls.levels.left[OSC1],
                    controls.band_hertz,
                ]
            })
            .collect()
    }

    /// At the starting Parameter drift every gauge the voice plays strays over thirty seconds; at none, every one holds.
    #[test]
    fn parameter_drift_strays_every_gauge_and_at_none_holds_them() {
        let starting = PARAMETER_DRIFT.default_value();
        let spans = |reads: &[[f64; GAUGES_READ]]| -> Vec<f64> {
            (0..reads[0].len())
                .map(|place| {
                    let values = reads.iter().map(|read| read[place]);
                    let highest = values.clone().fold(f64::MIN, f64::max);
                    highest - values.fold(f64::MAX, f64::min)
                })
                .collect()
        };
        let drifting = spans(&gauges_read(starting));
        assert!(drifting.iter().all(|span| *span > 0.0), "{drifting:?}");
        let held = spans(&gauges_read(0));
        assert!(held.iter().all(|span| *span == 0.0), "{held:?}");
    }

    /// At full Pull, with Osc 2 in unison with Osc 1, neighbors of the six lock that do not at the starting Pull.
    #[test]
    fn at_full_pull_neighbors_of_the_swarm_lock() {
        let (voices, unison) = (MOST_VOICES, 0);
        let locked_neighbors = |pull: i64, draw: f64| {
            let read = counted_cycles(&a_drone(voices as i64, pull, unison), draw);
            (0..voices)
                .filter(|first| {
                    let pair = (*first, (first + 1) % voices);
                    movement(&read, pair, (1.0, 1.0)) < LOCKED_MOVEMENT
                })
                .count()
        };
        for draw in NOTE_DRAWS {
            assert_eq!(locked_neighbors(STARTING_PULL, draw), 0, "{draw}");
            assert!(locked_neighbors(FULL_PULL, draw) > 0, "{draw}");
        }
    }

    /// A square of whole hertz at a level, its harmonics summed up to 20 kHz, a whole second at the tests' rate.
    fn band_limited_square(hertz: usize, level: f64) -> Vec<f64> {
        use std::f64::consts::TAU;
        let (top, odd) = (20_000, 2);
        let mut out = vec![0.0; RATE as usize];
        for harmonic in (1..).step_by(odd).take_while(|harmonic| harmonic * hertz < top) {
            let (height, step) = (1.0 / harmonic as f64, TAU * (harmonic * hertz) as f64 / RATE);
            for (place, sample) in out.iter_mut().enumerate() {
                *sample += level * height * (step * place as f64).sin();
            }
        }
        out
    }

    /// Drone's Growl band at the starting Dirt and Reso leaves its stray tones more than 62 dB under the note at every
    /// band setting: a square through the Dirt curve, stepped down to the voice's rate, through the circuit at four
    /// times and back up.
    #[test]
    fn the_growl_band_is_clean_at_every_band_setting() {
        use crate::dsp::spectrum::stray_decibels_under;
        let (hertz, mix, seconds, top_hertz, most_stray) = (55, 0.5, 3, 20_000, -62.0);
        let drone = a_drone(FEWEST_VOICES as i64, STARTING_PULL, STARTING_INTERVAL);
        let (dirt, resonance) = (drone.dirt, drone.reso);
        let (drive, bias) = (1.0 + DIRT_MOST * dirt, DIRT_BIAS * dirt);
        let path = drone.path;
        let square = band_limited_square(hertz, mix);
        // From the lowest band to the highest, three octaves apart: 20 Hz, 160 Hz, 1.3 kHz, 10 kHz and 18 kHz.
        let (octaves_apart, bands) = (3.0, 5);
        let band_settings = (0..bands)
            .map(|band| (LOWEST_BAND * (octaves_apart * f64::from(band)).exp2()).min(HIGHEST_BAND));
        for band_hertz in band_settings {
            let controls =
                Controls { band_hertz, resonance, growl: drone.growl(dirt), ..Controls::default() };
            let mut channel = DroneChannel::default();
            let out: Vec<f32> = (0..seconds)
                .flat_map(|_| square.iter())
                .map(|&mix| {
                    let (first, second) = channel.halfband.up(mix);
                    let driven = [first, second].map(|input| {
                        channel.dirt.process(path.dirt, drive * input + bias)
                            - path.dirt.value(bias)
                    });
                    let [first, second] = channel.growl_band(driven, &controls, RATE);
                    channel.halfband.down(first, second) as f32
                })
                .collect();
            let stray = stray_decibels_under(&out, RATE as usize, hertz, top_hertz);
            assert!(stray < most_stray, "band {band_hertz} Hz: {stray:.1} dB");
        }
    }
}
