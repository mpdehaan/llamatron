// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of Growl's voice: Osc 1 and Osc 2, each its wave, its octave, its own parts and its own drift, hum and
//! jitter, Osc 2
//! detuned and moving Osc 1's pitch in octaves by FM, with Duo the two on the highest and lowest keys held, each through
//! its coupling capacitor, then the two levels and the noise summed by the mixer's op-amp, which bends a loud sum into
//! its uneven rails (`../llamatron_designs/notes/synthesis/ENGINES_RESEARCH.md`, section 18).

use std::f64::consts::TAU;

use super::mixer::GrowlMixer;
use super::wave::{
    steady_level, wave, GrowlOscillatorUnit, GrowlPhase, GrowlShape, GrowlTracking, GrowlWave,
};
use super::{HUNDREDTHS, MOST_DETUNE};
use crate::dsp::one_pole::OnePoleHighpass;
use crate::dsp::weather::Weather;
use crate::dsp::{signed_draw, CENTS_A_SEMITONE, GOLDEN_GAMMA, SEMITONES_AN_OCTAVE};
use crate::synth::oscillators::{
    free_phase, type_move, OscillatorSample, OscillatorState, SampledNote,
};

/// The two oscillators.
pub(crate) const OSCILLATORS: usize = 2;
const OSC1: usize = 0;
const OSC2: usize = 1;
/// FM at full: how far Osc 2's coupled wave, at its saw's height, moves Osc 1, in octaves, either way; so that a
/// square Osc 2 raises Osc 1's average pitch about 2.4 half steps (3705 A).
const MOST_FM_OCTAVES: f64 = 0.8;
/// Drift at full: each oscillator's spread over the weather's long run, in cents, an instrument calibrated decades ago,
/// so that at its start of 15% it spreads what 3.4 cents at half did, about the published measurements' one cent over ten
/// seconds, in which the weather's slowest layers barely move (3730 A).
const MOST_DRIFT_CENTS: f64 = 11.33;
/// Drift at full: how far each cycle's pitch may stand from the last, either way, the latch's noisy transistors
/// tripping a little early or late, and how far the mains' ripple on the ramp's rail moves the pitch at twice the
/// mains' 50 Hz, in cents (3727 A); a quarter and an eighth of a cent at Drift's start.
const MOST_JITTER_CENTS: f64 = 2.0;
const MOST_HUM_CENTS: f64 = 1.0;
const HUM_HERTZ: f64 = 100.0;
/// The coupling capacitor after each wave, whose corner takes away its steady level, so that a narrow pulse swings
/// one-sided about its average.
const COUPLING_HERTZ: f64 = 5.0;
/// What sets each oscillator's parts, drift, hum and jitter and the noise apart from the instrument's other draws.
const UNIT_SEED: u64 = 0x554e_4954;
const DRIFT_SEED: u64 = 0x4752_4f57;
const NOISE_SEED: u64 = 0x4e4f_4953;
const HUM_SEED: u64 = 0x4855_4d21;
const JITTER_SEED: u64 = 0x4a49_5454;

/// Growl's settings as its voice plays them: each oscillator's wave and octave, Detune in semitones, FM, the levels,
/// the noise and Uneven from 0 to 1, each oscillator's own parts and its waves' shape at Uneven, Drift from 0 to 1,
/// whether Duo plays the highest and lowest keys held, and the instrument's seed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Growl {
    pub(super) waves: [GrowlWave; OSCILLATORS],
    pub(super) octaves: [f64; OSCILLATORS],
    pub(super) detune: f64,
    pub(super) fm: f64,
    pub(super) is_duo: bool,
    pub(super) levels: [f64; OSCILLATORS],
    pub(super) noise: f64,
    pub(super) uneven: f64,
    pub(super) units: [GrowlOscillatorUnit; OSCILLATORS],
    pub(super) shapes: [GrowlShape; OSCILLATORS],
    pub(super) drift: f64,
    pub(super) seed: u64,
    pub(super) rate: f64,
}

/// Growl's settings after the Mod Matrix's moves for a sample: Detune in semitones, the shares, each held to its
/// range, and each oscillator's waves' shape.
struct MovedGrowl {
    detune: f64,
    fm: f64,
    levels: [f64; OSCILLATORS],
    noise: f64,
    drift: f64,
    shapes: [GrowlShape; OSCILLATORS],
}

/// Each oscillator's own parts, drawn from the instrument's seed, as the circuit's two oscillators' parts differ
/// (3728 A).
pub(super) fn oscillator_units(seed: u64) -> [GrowlOscillatorUnit; OSCILLATORS] {
    std::array::from_fn(|place| {
        GrowlOscillatorUnit::seeded((seed ^ UNIT_SEED).wrapping_add(place as u64))
    })
}

/// What a voice of Growl keeps from sample to sample: each oscillator's phase and coupling, whether the couplings are
/// charged yet, Osc 2's last coupled wave, which FM reads, and the noise's state.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct GrowlOscillatorState {
    phases: [f64; OSCILLATORS],
    couplings: [OnePoleHighpass; OSCILLATORS],
    has_charged_couplings: bool,
    /// Each oscillator's jitter for its cycle, from -1 to 1, and the draws it is taken from.
    jitters: [f64; OSCILLATORS],
    jitter_draws: u64,
    last_osc2: f64,
    noise: u64,
    mixer: GrowlMixer,
}

impl Growl {
    /// Set the instrument's oscillators' parts and drift apart from another's by its number.
    pub(crate) fn seed(&mut self, number: u64) {
        self.seed = number;
        self.units = oscillator_units(number);
        self.shapes = self.units.map(|unit| unit.shape(self.uneven));
    }

    /// Whether the voice plays the keys held down (Duo), going on while any is held.
    pub(crate) fn plays_held_keys(&self) -> bool {
        self.is_duo
    }

    /// A note's start: each oscillator at a phase of its own, drawn from the note's random number, its couplings to be
    /// charged at the first sample to the steady level of the wave it then plays, as the circuit's, which runs all the
    /// time, always are (3724 A): so that a note starts with no thump and FM with no dip in Osc 1's pitch.
    pub(crate) fn free_run(&self, state: &mut OscillatorState, random: f64) {
        let growl = &mut state.growl;
        growl.phases = std::array::from_fn(|place| free_phase(random, place));
        growl.couplings = [OnePoleHighpass::new(COUPLING_HERTZ, self.rate); OSCILLATORS];
        growl.has_charged_couplings = false;
        growl.jitters = [0.0; OSCILLATORS];
        growl.jitter_draws = self.seed.wrapping_mul(GOLDEN_GAMMA) ^ JITTER_SEED ^ random.to_bits();
        growl.last_osc2 = 0.0;
        growl.noise = self.seed.wrapping_mul(GOLDEN_GAMMA) ^ NOISE_SEED ^ random.to_bits();
        growl.mixer = GrowlMixer::default();
    }

    /// Ready a voice carried into Growl while it sounds: each coupling at this sound's corner, going on from where it
    /// stood, so that a voice another type started passes its waves.
    pub(crate) fn carry(&self, state: &mut OscillatorState) {
        for coupling in &mut state.growl.couplings {
            let was = *coupling;
            *coupling = OnePoleHighpass::new(COUPLING_HERTZ, self.rate);
            coupling.carry(&was);
        }
        state.growl.has_charged_couplings = true;
    }

    /// An oscillator's drift at a moment at a Drift from 0 to 1, in semitones: its slow weather and the mains' hum.
    fn drifted(&self, place: usize, drift: f64, seconds: f64) -> f64 {
        let seed = (self.seed ^ DRIFT_SEED).wrapping_add(place as u64).wrapping_mul(GOLDEN_GAMMA);
        let weather = MOST_DRIFT_CENTS * Weather::new(seed).at(seconds);
        // Each oscillator hums at a phase of its own, drawn from its seed.
        let hum_turn = (seed ^ HUM_SEED).wrapping_mul(GOLDEN_GAMMA) as f64 / u64::MAX as f64;
        let hum = MOST_HUM_CENTS * (TAU * (HUM_HERTZ * seconds + hum_turn)).sin();
        drift * (weather + hum) / CENTS_A_SEMITONE
    }

    /// The settings the Mod Matrix's gauges move, each moved by a share of its whole range and held to it; the waves'
    /// shapes worked out again only where Uneven is moved.
    fn moved(&self, of_type: &[f64; type_move::COUNT]) -> MovedGrowl {
        let most_detune = MOST_DETUNE as f64 / HUNDREDTHS;
        let shared = |value: f64, index: usize| (value + of_type[index]).clamp(0.0, 1.0);
        let shapes = if of_type[type_move::GROWL_UNEVEN] == 0.0 {
            self.shapes
        } else {
            let uneven = shared(self.uneven, type_move::GROWL_UNEVEN);
            self.units.map(|unit| unit.shape(uneven))
        };
        MovedGrowl {
            detune: (self.detune + of_type[type_move::GROWL_DETUNE] * 2.0 * most_detune)
                .clamp(-most_detune, most_detune),
            fm: shared(self.fm, type_move::GROWL_FM),
            levels: [
                shared(self.levels[OSC1], type_move::GROWL_LEVEL1),
                shared(self.levels[OSC2], type_move::GROWL_LEVEL2),
            ],
            noise: shared(self.noise, type_move::GROWL_NOISE),
            drift: shared(self.drift, type_move::GROWL_DRIFT),
            shapes,
        }
    }

    /// One sample of the voice. Osc 1 plays the note with the glide; Osc 2 the note without it.
    #[inline]
    pub(crate) fn sample(
        &self,
        state: &mut OscillatorState,
        note: SampledNote,
    ) -> OscillatorSample {
        let seconds = state.began + note.seconds;
        let moves = note.moves;
        let moved = self.moved(&moves.of_type);
        // With Duo, Osc 1 plays the highest key held and Osc 2 the lowest; the voice's own key with one held.
        let (osc1_key, osc2_key) =
            if self.is_duo { (moves.keys.highest, moves.keys.lowest) } else { (0.0, 0.0) };
        let played = note.pitch + moves.pitch;
        let keys = [played + osc1_key, played - moves.glide + osc2_key];
        let pitch = |place: usize| {
            keys[place]
                + self.octaves[place] * SEMITONES_AN_OCTAVE
                + moves.osc_pitch[place]
                + self.drifted(place, moved.drift, seconds)
        };
        let growl = &mut state.growl;
        let fm = moved.fm * MOST_FM_OCTAVES * SEMITONES_AN_OCTAVE * growl.last_osc2;
        let pitches = [pitch(OSC1) + fm, pitch(OSC2) + moved.detune];
        let mut mixed = 0.0;
        for place in [OSC2, OSC1] {
            let jitter = moved.drift * MOST_JITTER_CENTS * growl.jitters[place] / CENTS_A_SEMITONE;
            let pitch = pitches[place] + jitter;
            let played =
                PlayedOscillator { place, kind: self.waves[place], pitch, rate: self.rate };
            let coupled = growl.play(played, &self.units[place].tracking, &moved.shapes[place]);
            state.sides[place] = coupled.clamp(-1.0, 1.0);
            if place == OSC2 {
                growl.last_osc2 = coupled;
            }
            mixed += moved.levels[place] * coupled;
        }
        growl.has_charged_couplings = true;
        let noise = signed_draw(&mut growl.noise, NOISE_SEED);
        OscillatorSample::mono(growl.mixer.process(mixed + moved.noise * noise))
    }
}

/// One oscillator as a sample plays it: its place, its wave, its pitch, and the sample rate.
#[derive(Clone, Copy)]
struct PlayedOscillator {
    place: usize,
    kind: GrowlWave,
    pitch: f64,
    rate: f64,
}

impl GrowlOscillatorState {
    /// One oscillator's sample, at its pitch as its tracking plays it and in its shape: its wave through its coupling,
    /// the coupling charged first at a note's start; its phase moved on, and a new jitter drawn as each of its cycles
    /// begins.
    #[inline]
    fn play(
        &mut self,
        played: PlayedOscillator,
        tracking: &GrowlTracking,
        shape: &GrowlShape,
    ) -> f64 {
        let PlayedOscillator { place, kind, pitch, rate } = played;
        let phase = GrowlPhase::new(self.phases[place], tracking.hertz(pitch), rate);
        if !self.has_charged_couplings {
            self.couplings[place].charge(steady_level(kind, phase, shape));
        }
        let coupled = self.couplings[place].process(wave(kind, phase, shape));
        let next = self.phases[place] + phase.step;
        if next >= 1.0 {
            self.jitters[place] = signed_draw(&mut self.jitter_draws, JITTER_SEED);
        }
        self.phases[place] = next.fract();
        coupled
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::{RATE, SECOND};

    /// A Growl at its proposed defaults but for the settings a test changes.
    fn a_growl() -> Growl {
        let (level, uneven, drift, detune, seed) = (0.7, 0.3, 0.5, 0.1, 1);
        let units = oscillator_units(seed);
        Growl {
            waves: [GrowlWave::Saw; OSCILLATORS],
            octaves: [0.0; OSCILLATORS],
            detune,
            fm: 0.0,
            is_duo: false,
            levels: [level; OSCILLATORS],
            noise: 0.0,
            uneven,
            units,
            shapes: units.map(|unit| unit.shape(uneven)),
            drift,
            seed,
            rate: RATE,
        }
    }

    /// A second of a note, from a note's random number.
    fn played(growl: &Growl, pitch: f64, random: f64) -> Vec<f64> {
        let mut state = OscillatorState::default();
        growl.free_run(&mut state, random);
        (0..SECOND)
            .map(|at| {
                growl.sample(&mut state, SampledNote::unmoved(pitch).at(at as f64 / RATE)).left
            })
            .collect()
    }

    /// Each note starts its two oscillators at phases of their own: two notes from different draws begin apart.
    #[test]
    fn each_note_starts_its_oscillators_at_their_own_phases() {
        let (pitch, first, second, compared) = (57.0, 0.25, -0.6, 64);
        let growl = a_growl();
        assert_ne!(
            played(&growl, pitch, first)[..compared],
            played(&growl, pitch, second)[..compared]
        );
    }

    /// Noise turned up adds hiss where at none there is none: with both levels at none the voice is silent but for it.
    #[test]
    fn noise_adds_hiss() {
        let (pitch, random, heard, half) = (57.0, 0.3, 0.01, 0.5);
        let silent = Growl { levels: [0.0; OSCILLATORS], ..a_growl() };
        let hissing = Growl { noise: half, ..silent };
        let loudest = |samples: Vec<f64>| samples.iter().fold(0.0_f64, |most, s| most.max(s.abs()));
        assert_eq!(loudest(played(&silent, pitch, random)), 0.0);
        assert!(loudest(played(&hissing, pitch, random)) > heard);
    }
}
