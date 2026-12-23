// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of Drone: a ring of oscillators (the swarm, `swarm.rs`) that bend each other's pitches, pull on each other
//! and drift, crossfaded into each side's band (`band.rs`) that the motion (`motion.rs`) moves, with a howl at the
//! band's frequency, a sub divided down from Osc 1, and a stereo side from all-passes
//! (`../llamatron_designs/notes/synthesis/DRONE.md`).
//!
//! The waves are the program's band-limited ones (`dsp/blep.rs`, after stmlib's polyBLEP, Emilie Gillet, MIT); the
//! all-passes after Open303 (Robin Schmidt, MIT). The oscillators' pull is the injection locking of Adler's equation
//! (Proceedings of the IRE, 1946) as a relaxation oscillator's threshold is nudged; the implementation here is our own.

use llamatron_core::editing::described::HasSettings;
use llamatron_math::constants::units::PAIR;

use super::band::{BandControls, BandPath, BandSetting, DroneChannel, SideInput, OVERSAMPLING};
use super::drift::{DriftReach, DriftState, DriftUnit, Drifted, Roughness};
use super::gauges::{DroneGauge, DroneGauges, GaugeValues};
use super::motion::{MotionSettings, MotionState, MotionValues};
use super::settings::{DroneAccent, DroneOscillators};
use super::swarm::{group, slot, StereoLevels, Swarm, COMPANION_SLOT, MOST_VOICES, OSC2_GROUP};
use super::{
    ACCENT, BAND, DIRT_TYPE, FREQ_HERTZ, INTERVAL, MOST_DETUNE, MOST_SPREAD, PULSES, SPREAD,
    STARTING_PULL, SUB_OCTAVE, TUNING, VOICES,
};
use crate::dsp::blep::{pulse, sine, WaveMix};
use crate::dsp::one_pole::{OnePoleAllpass, OnePoleHighpass};
use crate::dsp::{CENTS_A_SEMITONE, HALF, HIGHEST_SHARE, PERCENT, TWICE};
use crate::synth::filters::growl::UNEVEN;
use crate::synth::oscillators::{free_phase, frequency_of, OscillatorModulation, SampledNote};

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
/// How far full Tangle bends an oscillator's step by its pair's other's wave, as a share of it: as far as leaves it in
/// tune, a narrow pulse's deepest swing, 1.68 under its mean, bringing the step just to a standstill.
const TANGLE_DEPTH: f64 = 0.59;
/// The slowest swing of an oscillator's wave that bends its pair's other, in hertz, well under any note.
const COUPLING_CUTOFF: f64 = 5.0;
/// The band's reach in octaves at full Sweep, at full Pulse amt under a pulse at its full height, and at full Evolve
/// either way.
const SWEEP_OCTAVES: f64 = 2.0;
const PULSE_OCTAVES: f64 = 2.0;
const EVOLVE_OCTAVES: f64 = 1.5;
/// How far full Evolve moves each oscillator's Shape either way, as a share of its range.
const EVOLVE_SHAPE: f64 = 0.25;
/// How many octaves above the first peak full Spacing sets the second, and how many more full Talk adds under a pulse
/// at its full height.
const SPACING_OCTAVES: f64 = 3.0;
const TALK_OCTAVES: f64 = 1.5;
/// The sub's level at full Sub.
const SUB_GAIN: f64 = 0.6;
/// The side's all-passes, in hertz, and how much of the side is heard.
const SIDE_PASSES: usize = 2;
const SIDE_CUTOFFS: [f64; SIDE_PASSES] = [300.0, 1_800.0];
const SIDE_WIDTH: f64 = 0.35;
/// The whole voice's level, before the entry's level match.
const OUTPUT_GAIN: f64 = 0.8;
/// How many samples the coefficients, the motion and the drift last before they are worked out again.
const CONTROL_SPAN: u32 = 16;
/// How long the glide takes against its time constant: within 5% of a new note after the Glide.
const GLIDE_CONSTANTS: f64 = 3.0;

/// The sound Drone's settings make: its gauges, its choices, and what sets the instrument's apart.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct DroneSound {
    gauges: GaugeValues,
    swarm: Swarm,
    interval: f64,
    path: BandPath,
    /// How many of Osc 1's cycles one of the sub's lasts.
    sub_division: u32,
    pulses: f64,
    accent: DroneAccent,
    unit: DriftUnit,
    rate: f64,
}

/// What the moved settings and the motion come to over a span of samples.
#[derive(Clone, Copy, Default)]
struct Controls {
    levels: StereoLevels,
    /// Each oscillator's distance from the note in half steps, its drift included.
    semitones: [f64; MOST_VOICES],
    /// Osc 1's and Osc 2's waves, and how far the other's wave bends each one's step, as a share of it.
    waves: [WaveMix; PAIR],
    bends: [f64; PAIR],
    /// How far a wrap nudges a neighbor at the top of its ramp, in cycles, and how rough each cycle is.
    nudge: f64,
    roughness: Roughness,
    /// The share of the way to a new pitch the glide moves each sample.
    glide: f64,
    band: BandControls,
    howl_step: f64,
    sub_level: f64,
}

/// A span that the motion moves on by: when it starts, in seconds into the note, and how long it lasts.
#[derive(Clone, Copy)]
struct MotionSpan {
    from: f64,
    lasts: f64,
}

/// The gauges over a span with the motion's values, Evolve's path scaled by its gauge, and Drift's own share.
struct SpanGauges<'a> {
    gauges: DroneGauges<'a>,
    values: MotionValues,
    evolve: f64,
    drift: f64,
}

/// A voice of Drone from sample to sample: the ring's phases and what each is owed of a nudge, the howl's likewise, and
/// each side's band and low-pass.
#[derive(Clone, Copy, Default)]
pub(super) struct DroneVoice {
    is_started: bool,
    pitch: f64,
    phases: [f64; MOST_VOICES],
    owed: [f64; MOST_VOICES],
    /// Each oscillator's wave at the last sample, which Tangle bends its pair's other by.
    last_waves: [f64; MOST_VOICES],
    /// What each takes of that wave: its swing about its mean over time, so that two that slow each other neither fall
    /// flat nor stand still.
    couplings: [OnePoleHighpass; MOST_VOICES],
    howl_phase: f64,
    howl_owed: f64,
    /// How many of Osc 1's cycles have passed, counted round the sub's division, which it is always under.
    osc1_cycles: u32,
    last_howl: f64,
    motion: MotionState,
    drift: DriftState,
    controls: Controls,
    countdown: u32,
    channels: [DroneChannel; PAIR],
    sides: [OnePoleAllpass; SIDE_PASSES],
}

impl DroneVoice {
    /// Osc 1's own wave at the last sample, from -1 to 1.
    pub(super) fn osc1_wave(&self) -> f64 {
        self.last_waves[OSC1].clamp(-1.0, 1.0)
    }
}

/// How far a wrap nudges a neighbor at the top of its ramp at a share of full Pull, in cycles: a straight line's
/// strength at the starting Pull, rising by a power from there.
fn nudge(pull: f64) -> f64 {
    let starting = STARTING_PULL as f64 / PERCENT;
    PULL_A_SHARE * starting * (pull / starting).powi(PULL_POWER)
}

/// How hard each of Osc 1 and Osc 2 is bent by the other at a Tangle and a Lean: both alike at no Lean, Osc 1 alone at
/// full the one way and Osc 2 alone at full the other.
fn bends(tangle: f64, lean: f64) -> [f64; PAIR] {
    [1.0 - lean, 1.0 + lean].map(|share| TANGLE_DEPTH * tangle * share.min(1.0))
}

/// The other oscillator of an oscillator's pair.
fn partner(oscillator: usize) -> usize {
    if group(oscillator) == OSC2_GROUP {
        oscillator - OSC2_GROUP
    } else {
        oscillator + OSC2_GROUP
    }
}

/// An oscillator's wave at a phase moving a step a sample. Its pulse is turned over, so that it adds to the saw it fades
/// from where the two would cancel, and has its mean taken away, so that a narrow one bends its partner's pitch evenly.
#[inline]
fn wave(mix: &WaveMix, place: f64, step: f64) -> f64 {
    let mixed = mix.triangle_and_saw(place, step);
    if mix.pulse == 0.0 {
        return mixed;
    }
    let mean = TWICE * mix.width - 1.0;
    mixed - mix.pulse * (pulse(place, step, mix.width) - mean)
}

impl DroneSound {
    pub(super) fn compiled(settings: &DroneOscillators, rate: f64) -> DroneSound {
        DroneSound {
            gauges: GaugeValues::new(settings),
            swarm: Swarm::new(
                settings.get(&VOICES) as usize,
                settings.get(&TUNING),
                settings.get(&SPREAD) as f64,
            ),
            interval: settings.get(&INTERVAL) as f64,
            path: BandPath {
                dirt: settings.get(&DIRT_TYPE),
                band: settings.get(&BAND),
                rate,
                growl_uneven: UNEVEN.default_value() as f64 / PERCENT,
                growl_seed: 0,
            },
            sub_division: settings.get(&SUB_OCTAVE).division(),
            pulses: settings.get(&PULSES) as f64,
            accent: settings.get(&ACCENT),
            unit: DriftUnit::default(),
            rate,
        }
    }

    /// Set the instrument's parts apart from another's by its number.
    pub(super) fn seed(&mut self, number: u64) {
        self.unit = DriftUnit::seeded(number);
        self.path.growl_seed = number;
    }

    /// A voice as its note begins: each oscillator at a phase of the note's own, and the motion and the drift from their
    /// starts, seeded by the note and the instrument.
    pub(super) fn begin(&self, random: f64) -> DroneVoice {
        let note = self.unit.note_seed(random);
        let mut drift = DriftState::default();
        drift.begin(note);
        DroneVoice {
            phases: std::array::from_fn(|place| free_phase(random, slot(place))),
            howl_phase: free_phase(random, COMPANION_SLOT),
            drift,
            motion: MotionState::new(note),
            couplings: [OnePoleHighpass::new(COUPLING_CUTOFF, self.rate); MOST_VOICES],
            sides: SIDE_CUTOFFS.map(|cutoff| OnePoleAllpass::new(cutoff, self.rate)),
            ..DroneVoice::default()
        }
    }

    /// Ready a voice that another sound of Drone's played for this one: Osc 1's cycles counted round this one's
    /// division, and the one side worked out for a ring in the middle, which was both, made both.
    pub(super) fn carry(&self, drone: &mut DroneVoice, from: &DroneSound) {
        drone.osc1_cycles %= self.sub_division;
        if from.swarm.channels() < PAIR {
            drone.channels = [drone.channels[0]; PAIR];
        }
    }

    /// Work out what the moved settings, the drift and the motion come to for the span ahead, and move the motion on by
    /// it.
    fn update_controls(&self, drone: &mut DroneVoice, moves: &OscillatorModulation, seconds: f64) {
        let span = MotionSpan { from: seconds, lasts: f64::from(CONTROL_SPAN) / self.rate };
        let moved = self.moved_gauges(drone, moves, span);
        let mut controls = self.ring_controls(&moved.gauges, moved.evolve);
        controls.roughness.drift = moved.drift;
        controls.band = self.path.controls(self.band_setting(&moved));
        // The band stays within hearing and under half the rate, as every oscillator does, so the howl at it does too.
        controls.howl_step = controls.band.hertz().min(HIGHEST_SHARE * self.rate) / self.rate;
        drone.controls = controls;
    }

    /// Where the band and the low-pass are set at each of a number of steps of a note that nothing moves, each some
    /// seconds long, the note drawing its own numbers from one.
    pub(super) fn band_settings(&self, random: f64, lasts: f64, steps: usize) -> Vec<BandSetting> {
        let mut drone = self.begin(random);
        let moves = OscillatorModulation::default();
        let setting = |step: usize| {
            let span = MotionSpan { from: step as f64 * lasts, lasts };
            self.band_setting(&self.moved_gauges(&mut drone, &moves, span))
        };
        (0..steps).map(setting).collect()
    }

    /// The gauges as the moves and the drift leave them over a span, with the motion's values, the motion moved on by
    /// it.
    fn moved_gauges<'a>(
        &'a self,
        drone: &mut DroneVoice,
        moves: &'a OscillatorModulation,
        span: MotionSpan,
    ) -> SpanGauges<'a> {
        let gauges = |drifted: Drifted| DroneGauges {
            values: &self.gauges,
            of_type: &moves.of_type,
            drifted,
        };
        // Drift does not stray itself, so that how far it reaches is read before where it stands.
        let drift = gauges(Drifted::default()).share(DroneGauge::Drift);
        let reach = DriftReach::new(drift, &self.swarm);
        let gauges = gauges(drone.drift.drifted(span.from, reach, &self.unit));
        let motion = MotionSettings {
            sweep_seconds: gauges.time(DroneGauge::Speed),
            sweep_shape: gauges.share(DroneGauge::SweepShape),
            pulses: self.pulses,
            swell: gauges.share(DroneGauge::Swell),
            accent: self.accent,
            envelope_seconds: gauges.time(DroneGauge::EnvTime),
            envelope_lean: gauges.share(DroneGauge::EnvLean),
            drift,
        };
        let values = drone.motion.advance(&motion, span.lasts);
        let evolve = gauges.share(DroneGauge::Evolve) * values.evolve;
        SpanGauges { gauges, values, evolve, drift }
    }

    /// Where the gauges and the motion set the band and the low-pass.
    fn band_setting(&self, moved: &SpanGauges<'_>) -> BandSetting {
        let SpanGauges { gauges, values, evolve, .. } = moved;
        let evolve = *evolve;
        // Evolve moves Spacing by a share of itself, so that one band stays one band.
        let spacing = (gauges.share(DroneGauge::Spacing) * (1.0 + evolve)).min(1.0);
        let octaves = (FREQ_HERTZ.0 as f64).log2()
            + gauges.freq_octaves()
            + self.unit.band_spread()
            + gauges.signed_share(DroneGauge::Sweep) * SWEEP_OCTAVES * values.sweep
            + gauges.share(DroneGauge::PulseAmount) * PULSE_OCTAVES * values.pulse
            + evolve * EVOLVE_OCTAVES;
        BandSetting {
            dirt: gauges.share(DroneGauge::Dirt) + gauges.share(DroneGauge::Bite) * values.pulse,
            hertz: octaves.exp2(),
            spacing: spacing * SPACING_OCTAVES
                + gauges.share(DroneGauge::Talk) * TALK_OCTAVES * values.pulse,
            reso: gauges.share(DroneGauge::Reso),
            howl: gauges.share(DroneGauge::Howl),
            closed: (1.0 - values.envelope) * gauges.share(DroneGauge::EnvAmount),
        }
    }

    /// What the ring's own gauges come to over a span, their drift and Evolve's path included, and the sub's.
    fn ring_controls(&self, gauges: &DroneGauges<'_>, evolve: f64) -> Controls {
        let detune_cents = gauges.signed_share(DroneGauge::Detune) * MOST_DETUNE as f64;
        let spread_cents = gauges.share(DroneGauge::Spread) * MOST_SPREAD as f64;
        let glide_seconds = gauges.time(DroneGauge::Glide);
        let shape = |gauge: DroneGauge| {
            WaveMix::at((gauges.share(gauge) + evolve * EVOLVE_SHAPE).clamp(0.0, 1.0))
        };
        // Evolve moves Tangle by a share of itself, so that oscillators apart stay apart.
        let tangle = (gauges.share(DroneGauge::Tangle) * (1.0 + evolve)).min(1.0);
        Controls {
            levels: self.swarm.levels(gauges.share(DroneGauge::Balance)),
            semitones: self.semitones(detune_cents, spread_cents, &gauges.drifted),
            waves: [shape(DroneGauge::Shape1), shape(DroneGauge::Shape2)],
            bends: bends(tangle, gauges.signed_share(DroneGauge::Lean)),
            nudge: nudge(gauges.share(DroneGauge::Pull)),
            roughness: Roughness { rasp: gauges.share(DroneGauge::Rasp), drift: 0.0 },
            glide: if glide_seconds > 0.0 {
                1.0 - (-GLIDE_CONSTANTS / (glide_seconds * self.rate)).exp()
            } else {
                1.0
            },
            sub_level: gauges.share(DroneGauge::Sub) * SUB_GAIN,
            ..Controls::default()
        }
    }

    /// Each oscillator's distance from the note in half steps: its place in the swarm, Interval and Detune where it
    /// takes Osc 2's pitch, and its drift.
    fn semitones(
        &self,
        detune_cents: f64,
        spread_cents: f64,
        drifted: &Drifted,
    ) -> [f64; MOST_VOICES] {
        let mut semitones = self.swarm.semitones(detune_cents, spread_cents);
        for (oscillator, semitones) in semitones.iter_mut().enumerate() {
            if group(oscillator) == OSC2_GROUP {
                *semitones += self.interval + detune_cents / CENTS_A_SEMITONE;
            }
            *semitones += drifted.semitones[oscillator];
        }
        semitones
    }

    /// Each oscillator of the ring's step a sample at Osc 1's pitch or Osc 2's, whichever it takes, strayed by its cycle and bent by its pair's other as
    /// Tangle and Lean set, between a standstill and under half the rate.
    #[inline]
    fn ring_steps(&self, drone: &mut DroneVoice, pitches: [f64; PAIR]) -> [f64; MOST_VOICES] {
        let controls = &drone.controls;
        let voices = self.swarm.voices();
        let mut steps = [0.0; MOST_VOICES];
        for (oscillator, step) in steps.iter_mut().enumerate().take(voices) {
            let pitch = pitches[group(oscillator)] + controls.semitones[oscillator];
            let tuned = frequency_of(pitch) / self.rate;
            *step = tuned * (1.0 - drone.drift.stray(oscillator));
            let bend = controls.bends[group(oscillator)];
            let partner = partner(oscillator);
            if bend > 0.0 && partner < voices {
                let bending = drone.couplings[oscillator].process(drone.last_waves[partner]);
                *step = (*step * (1.0 + bend * bending)).clamp(0.0, HIGHEST_SHARE);
            }
        }
        steps
    }

    /// Each oscillator's phase moved on a sample, the ring's at their pitches and the howl at the band's frequency, each
    /// nudged as its neighbors wrap; the ring's steps.
    #[inline]
    fn advance_phases(&self, drone: &mut DroneVoice, pitches: [f64; PAIR]) -> [f64; MOST_VOICES] {
        let voices = self.swarm.voices();
        let mut steps = self.ring_steps(drone, pitches);
        let mut wrapped = [false; MOST_VOICES];
        for oscillator in 0..voices {
            wrapped[oscillator] = advance_phase(
                &mut drone.phases[oscillator],
                &mut drone.owed[oscillator],
                &mut steps[oscillator],
            );
        }
        let mut howl_step = drone.controls.howl_step;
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
            drone.osc1_cycles = (drone.osc1_cycles + 1) % self.sub_division;
        }
        steps
    }

    /// The sub at its level: Osc 1 divided down, its phase Osc 1's with the cycles passed, so that it turns only where
    /// Osc 1's cycle begins.
    #[inline]
    fn sub(&self, drone: &DroneVoice, osc1_step: f64) -> f64 {
        let level = drone.controls.sub_level;
        if level == 0.0 {
            return 0.0;
        }
        let division = f64::from(self.sub_division);
        let place = (drone.phases[OSC1] + f64::from(drone.osc1_cycles)) / division;
        level * pulse(place, osc1_step / division, HALF)
    }

    /// The ring's mix on each side, Balance crossfading Osc 1's oscillators into Osc 2's; each oscillator's wave stored
    /// for Tangle to read.
    #[inline]
    fn mix(
        &self,
        controls: &Controls,
        ring: &RingSample,
        last_waves: &mut [f64; MOST_VOICES],
    ) -> [f64; PAIR] {
        let (mut left, mut right) = (0.0, 0.0);
        for oscillator in 0..self.swarm.voices() {
            let mix = &controls.waves[group(oscillator)];
            let wave = wave(mix, ring.phases[oscillator], ring.steps[oscillator]);
            last_waves[oscillator] = wave;
            let heard = ring.heights[oscillator] * wave;
            left += controls.levels.left[oscillator] * heard;
            right += controls.levels.right[oscillator] * heard;
        }
        [left, right]
    }

    /// One sample of the voice, its left and right.
    #[inline]
    pub(super) fn sample(&self, drone: &mut DroneVoice, note: &SampledNote) -> [f64; PAIR] {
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
        let phases = drone.phases;
        let howl = sine(drone.howl_phase);
        let heights = std::array::from_fn(|oscillator| drone.drift.height(oscillator));
        // What the Mod Matrix moves Osc 1 alone and Osc 2 alone by is no part of the glide.
        let pitches = [OSC1, OSC2_GROUP].map(|own| drone.pitch + note.moves.osc_pitch[own]);
        let steps = self.advance_phases(drone, pitches);
        let ring = RingSample { phases, heights, steps };
        let mixes = self.mix(&drone.controls, &ring, &mut drone.last_waves);
        let howls: [f64; OVERSAMPLING] = [HALF * (drone.last_howl + howl), howl];
        let channels = self.swarm.channels();
        let mut lows = [0.0; PAIR];
        let sides = drone.channels.iter_mut().zip(mixes).zip(lows.iter_mut()).take(channels);
        for ((channel, mix), low) in sides {
            *low = channel.process(SideInput { mix, howls }, &drone.controls.band, &self.path);
        }
        drone.last_howl = howl;
        // Where every oscillator sits in the middle, the one side worked out is both.
        let (left_low, right_low) = (lows[0], lows[channels - 1]);
        let middle = HALF * (left_low + right_low);
        let shifted = drone.sides[0].process(middle);
        let side = (drone.sides[1].process(shifted) - middle) * SIDE_WIDTH;
        let sub = self.sub(drone, steps[OSC1]);
        [OUTPUT_GAIN * (left_low + side + sub), OUTPUT_GAIN * (right_low - side + sub)]
    }
}

/// The ring's oscillators at a sample: each one's phase, its height this cycle and its step.
struct RingSample {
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

#[cfg(test)]
mod tests {
    use super::super::swarm::FEWEST_VOICES;
    use super::super::{
        DRIFT, ENV_AMOUNT, EVOLVE, LEAN, PULL, PULSE_AMOUNT, RASP, SHAPE1, SHAPE2, SPACING,
        STARTING_INTERVAL, SWEEP, TALK, TANGLE,
    };
    use super::*;
    use crate::dsp::testing::RATE;
    use crate::dsp::SEMITONES_AN_OCTAVE;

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
    /// A gauge at its fullest, in percent, as Pull is where neighbors lock.
    const FULL: i64 = crate::FULL_PERCENT;
    /// The Shapes Tangle is tried at: a triangle, a saw, a saw half faded into a square, a square and a narrow pulse.
    const SHAPES: [i64; 5] = [0, 33, 50, 67, FULL];

    /// A setting of whole numbers and what a test sets it to.
    type Own = (
        &'static llamatron_core::editing::setting::Setting<
            llamatron_core::editing::kinds::whole::WholeKind,
        >,
        i64,
    );

    /// A Drone at its defaults but for the settings given, and Rasp at none.
    fn a_drone(own: &[Own]) -> DroneSound {
        use llamatron_core::editing::described::HasLayout;
        let mut settings =
            DroneOscillators::of(llamatron_core::editing::settings::Settings::default());
        // Rasp's roughness keeps oscillators from locking at full Pull.
        for (setting, value) in [(&RASP, 0)].iter().chain(own) {
            assert!(settings.set(setting, Some(*value)).is_ok());
        }
        let mut drone = DroneSound::compiled(&settings, RATE);
        drone.seed(INSTRUMENT);
        drone
    }

    /// A Drone of a number of voices at a Pull and an Interval.
    fn a_swarm(voices: usize, pull: i64, interval: i64) -> DroneSound {
        a_drone(&[(&VOICES, voices as i64), (&PULL, pull), (&INTERVAL, interval)])
    }

    /// The band moves through a playing note as it is drawn to: by its envelope, its sweep and its pulses, the note's
    /// drift the one that its own number draws.
    #[test]
    fn the_band_moves_through_a_note_as_it_is_drawn() {
        let (steps, lasts, nearest) = (2_000, 0.002, 0.05);
        let [draw, ..] = NOTE_DRAWS;
        let settings: &[&[Own]] = &[
            &[],
            &[(&PULSES, 4), (&PULSE_AMOUNT, FULL), (&SWEEP, 60), (&TALK, FULL)],
            &[(&ENV_AMOUNT, FULL), (&EVOLVE, FULL), (&DRIFT, FULL), (&SPACING, 50)],
        ];
        for own in settings {
            let drone = a_drone(own);
            let drawn = drone.band_settings(draw, lasts, steps);
            let mut voice = drone.begin(draw);
            let samples = (lasts * RATE) as usize;
            for (step, setting) in drawn.iter().enumerate() {
                for at in step * samples..(step + 1) * samples {
                    drone
                        .sample(&mut voice, &SampledNote::unmoved(RING_PITCH).at(at as f64 / RATE));
                }
                let next = &drawn[(step + 1).min(steps - 1)];
                let hertz = voice.controls.band.hertz();
                let (low, high) = (setting.hertz.min(next.hertz), setting.hertz.max(next.hertz));
                let apart = (hertz / high).log2().max((low / hertz).log2());
                let seconds = step as f64 * lasts;
                assert!(
                    apart < nearest,
                    "{seconds:.3} s: {hertz:.0} Hz, {low:.0} to {high:.0} drawn"
                );
            }
        }
    }

    /// Each oscillator's cycles counted from the note's start, read every few samples from the reading's first second.
    fn counted_cycles(drone: &DroneSound, draw: f64) -> Vec<[f64; MOST_VOICES]> {
        let mut voice = drone.begin(draw);
        let (mut wraps, mut last) = ([0.0; MOST_VOICES], voice.phases);
        let mut read = Vec::new();
        for at in 0..(HELD_SECONDS * RATE) as usize {
            drone.sample(&mut voice, &SampledNote::unmoved(RING_PITCH).at(at as f64 / RATE));
            let now = voice.phases;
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
        let drone = a_swarm(MOST_VOICES, STARTING_PULL, STARTING_INTERVAL);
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
        let moved = |pull: i64, draw: f64| {
            let read = counted_cycles(&a_swarm(FEWEST_VOICES, pull, STARTING_INTERVAL), draw);
            movement(&read, (OSC1, OSC2_GROUP), FIFTH_CYCLES)
        };
        for draw in NOTE_DRAWS {
            assert!(moved(STARTING_PULL, draw) > FREE_MOVEMENT);
            let locked = moved(FULL, draw);
            assert!(locked < LOCKED_MOVEMENT, "{draw}: {locked}");
        }
    }

    /// At full Pull, with Osc 2 in unison with Osc 1, neighbors of the six lock that do not at the starting Pull.
    #[test]
    fn at_full_pull_neighbors_of_the_swarm_lock() {
        let (voices, unison) = (MOST_VOICES, 0);
        let locked_neighbors = |pull: i64, draw: f64| {
            let read = counted_cycles(&a_swarm(voices, pull, unison), draw);
            (0..voices)
                .filter(|first| {
                    let pair = (*first, (first + 1) % voices);
                    movement(&read, pair, (1.0, 1.0)) < LOCKED_MOVEMENT
                })
                .count()
        };
        for draw in NOTE_DRAWS {
            assert_eq!(locked_neighbors(STARTING_PULL, draw), 0, "{draw}");
            assert!(locked_neighbors(FULL, draw) > 0, "{draw}");
        }
    }

    /// Full Tangle leaves the note in tune: at every Shape and either Lean, neither oscillator's mean pitch strays by
    /// more than a few cents from where it stands without Tangle.
    #[test]
    fn tangle_leaves_the_oscillators_in_tune() {
        let most_cents = 8.0;
        let read_cycles = |tangle: i64, lean: i64, shape: i64| {
            let drone = a_drone(&[
                (&TANGLE, tangle),
                (&LEAN, lean),
                (&SHAPE1, shape),
                (&SHAPE2, shape),
                (&PULL, 0),
                (&DRIFT, 0),
            ]);
            let read = counted_cycles(&drone, NOTE_DRAWS[0]);
            let (first, last) = (read[0], read[read.len() - 1]);
            [OSC1, OSC2_GROUP].map(|oscillator| last[oscillator] - first[oscillator])
        };
        for shape in SHAPES {
            let still = read_cycles(0, 0, shape);
            for lean in [-FULL, 0, FULL] {
                let bent = read_cycles(FULL, lean, shape);
                let cents = [OSC1, OSC2_GROUP].map(|oscillator| {
                    let octaves = (bent[oscillator] / still[oscillator]).log2();
                    octaves * SEMITONES_AN_OCTAVE * CENTS_A_SEMITONE
                });
                assert!(
                    cents.iter().all(|cents| cents.abs() < most_cents),
                    "{shape} {lean} {cents:?}"
                );
            }
        }
    }
}
