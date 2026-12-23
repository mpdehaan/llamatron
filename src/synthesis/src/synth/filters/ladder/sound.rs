// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The transistor ladder as its circuit behaves: four stages, each a pair of transistors whose current is the difference
//! of two hyperbolic tangents, the tanh of what drives the stage and the tanh of the stage's own voltage, charging a
//! capacitor; the input pair taking the input less the feedback from the last stage. Levels are in units of twice the
//! thermal voltage, the scale the transistors' tanh works in.
//!
//! The four stages are integrated by the trapezoidal rule at eight times the rate, and the implicit equations that rule
//! gives are solved by Newton's method each sample, in closed form: the stages' Jacobian is cyclic bidiagonal, each
//! stage depending on itself and the stage before, the first on the last, so that one pass down the stages and one
//! division solve it, with no matrix. One or two passes meet to a ten-thousandth of a unit, never more than four.
//!
//! What makes one ladder sound like a unit of its own is kept: each stage's capacitor a little off its value and each
//! transistor pair a little off balance, the offsets giving the even harmonics a perfectly matched ladder lacks, both
//! seeded by the instrument, so that an instrument always sounds like the same unit and two instruments differ; and the
//! thermal voltage wandering slowly, seeded by the note, moving the cutoff and the tanh's scale together, so that a held
//! note breathes. The feedback stops just short of the point where the loop would oscillate on its own.
//!
//! Resonance thins the bass, by 1/(1 + k) of the passband, as the circuit does; Bass compensation gives a share of it
//! back at the output, so that at its full the passband holds its level while Drive alone decides the grit.
// The stage equations after D'Angelo and Välimäki (ICASSP 2013) and Huovilainen (DAFx 2004), both published papers; the
// closed-form Newton solve and the implementation are our own.

use std::f64::consts::TAU;

use super::super::{CutoffAndResonance, DriveGain, DriveLevels, FilterInput, ROOT_HELD};
use crate::dsp::cutoff::{octaves_ratio, prewarped};
use crate::dsp::four_stages::{draw, fast_tanh, StageEquations, StageSpread, StageUnit, STAGES};
use crate::dsp::oversample::StackedHalfbands;
use crate::dsp::response::{integrator_inverse, sample_delay, Response, UNCHANGED};
use crate::dsp::smoother::{GlidingValue, SETTLED};
use crate::dsp::{
    flushed, HIGHEST_SHARE, LOWEST_CUTOFF, NOISE_SEED_SCALE, TWICE, UNIFORM_VARIANCE_DIVISOR,
};

/// How many halfbands the stages run behind, each doubling the rate, and so how many times the rate they run at:
/// three, eight times, at every Drive, since Drive pushes the input pair hard enough to make harmonics far up, and a
/// Ladder whose rate followed Drive would change its delay, and click, as Drive is turned up from none on a held note.
const HALFBANDS: usize = 3;
const FAST: f64 = (1usize << HALFBANDS) as f64;

/// The loop's gain at full Resonance: just under four, where the small-signal loop would oscillate on its own, so
/// that the peak rings strongly when excited and always dies away.
const MOST_FEEDBACK: f64 = 3.9;
/// Newton's method stops once no stage moves by more than this, and never takes more passes than this. A pass that
/// moves a stage by a ten-thousandth leaves an error near its square, since the method meets quadratically, so that
/// the output stays some 120 dB or more under its own level, typically 150 to 165, from the exact solution's (held
/// by `a_ladder_solved_closely_sounds_the_same`), while a step is about a third quicker than solved to a
/// ten-millionth, most steps then needing one pass fewer.
const CLOSE_ENOUGH: f64 = 1e-4;
const MOST_PASSES: usize = 4;
/// A full-scale sample at Drive 0 in units of twice the thermal voltage: low enough that a sound at a moderate level
/// keeps a strong resonant peak, the input pair only starting to hold it down as the sound grows loud, as a ladder fed
/// from a mixer at an ordinary setting does. At full Drive it reaches 17.9 in the same units: a fierce, square-edged
/// growl that still stays clean at eight times the rate; the output turned down by the root of the knob's gain.
const DRIVE_LEVELS: DriveLevels = DriveLevels { undriven: 0.35, most: 17.9, held: ROOT_HELD };
/// The output's coupling capacitor, whose corner keeps the transistors' offsets from leaving a steady level.
const COUPLING_HERTZ: f64 = 5.0;
pub(crate) static SPREAD: StageSpread =
    StageSpread { capacitors: 0.015, least_offset: 0.02, most_offset: 0.06 };
/// The thermal voltage's slow wander: how far it strays as a share, how quickly, and the cutoff the exponential
/// converter is centered on, from which a stray moves a higher cutoff more.
const DRIFT_DEPTH: f64 = 0.001;
const DRIFT_HERTZ: f64 = 0.05;
const CONVERTER_CENTER_HERTZ: f64 = 500.0;

/// The pole of the output's coupling capacitor at a rate.
#[inline]
fn coupling_pole(rate: f64) -> f64 {
    1.0 - TAU * COUPLING_HERTZ / rate
}

/// A Ladder's own settings, shared by every note: its unit, Drive and Bass compensation from 0 to 1, and the stage
/// read, 1 to 4.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CompiledLadder {
    pub(crate) unit: StageUnit,
    /// Its Bass compensation, gliding where an edit moves it.
    compensation: GlidingValue,
    pub(crate) poles: usize,
    /// The input's gain at full scale, by Drive's knob, and the output's level, which holds the level as Drive rises by
    /// the square root of the knob's gain: worked out once rather than at every sample, as they take two powers, a
    /// root and a division.
    gain: DriveGain,
    /// When Newton's method stops: CLOSE_ENOUGH and MOST_PASSES, unless a test asks for the exact solution.
    close_enough: f64,
    most_passes: usize,
}

impl CompiledLadder {
    /// A Ladder's settings, its unit the default until the instrument seeds its own.
    pub(crate) fn new(drive: f64, compensation: f64, poles: usize) -> CompiledLadder {
        CompiledLadder {
            unit: StageUnit::seeded(0, &SPREAD),
            compensation: GlidingValue::new(compensation.clamp(0.0, 1.0)),
            poles: poles.clamp(1, STAGES),
            gain: DriveGain::new(drive.clamp(0.0, 1.0), &DRIVE_LEVELS),
            close_enough: CLOSE_ENOUGH,
            most_passes: MOST_PASSES,
        }
    }

    /// Glide Drive's gains and Bass compensation from where the Ladder an edit replaces had them, with as much of that
    /// edit's move left.
    pub(crate) fn glide_from(&mut self, old: &CompiledLadder, left: f64) {
        self.gain.glide_from(&old.gain, left);
        self.compensation.glide_from(old.compensation, left);
    }

    /// What the ladder does to a steady sine of a frequency, so quiet that each stage's tanh is its slope at rest,
    /// Drive's gains left out: each stage's one-pole at its own capacitor, the loop closed from the last stage to the
    /// first, the bass given back, and the coupling capacitor.
    pub(crate) fn quiet_response(
        &self,
        tuned: CutoffAndResonance,
        hertz: f64,
        rate: f64,
    ) -> Response {
        let fast = FAST * rate;
        let warped = prewarped(tuned.held(rate) / fast);
        let integrator = integrator_inverse(hertz, fast);
        let (mut passed, mut tapped) = (UNCHANGED, UNCHANGED);
        for (stage, (rest, inverse)) in
            self.unit.rests.iter().zip(self.unit.capacitor_inverses).enumerate()
        {
            let slope = 1.0 - rest * rest;
            passed = passed * slope / (integrator / (warped * inverse) + UNCHANGED);
            if stage + 1 == self.poles {
                tapped = passed;
            }
        }
        let feedback = MOST_FEEDBACK * tuned.resonance;
        let given_back = 1.0 + self.compensation.value(SETTLED) * feedback;
        let delay = sample_delay(hertz, rate);
        let coupled = (UNCHANGED - delay) / (UNCHANGED - delay * coupling_pole(rate));
        tapped * given_back / (passed * feedback + UNCHANGED) * coupled
    }

    /// The same settings with Newton's method run until it moves no more than a stage's precision allows: for the
    /// tests that measure how far CLOSE_ENOUGH moves the sound.
    #[cfg(test)]
    pub(crate) fn solved_closely(self, close_enough: f64, most_passes: usize) -> CompiledLadder {
        CompiledLadder { close_enough, most_passes, ..self }
    }
}

/// What one note's ladder keeps: the stages' voltages and the integrators' states, its coefficients, the halfbands up
/// to eight times the rate and back, the coupling capacitor, and the thermal voltage's wander and its seeded noise.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct LadderState {
    voltages: [f64; STAGES],
    /// The stages' voltages a step before, from which the next step's are first guessed.
    earlier: [f64; STAGES],
    integrators: [f64; STAGES],
    gains: [f64; STAGES],
    feedback: f64,
    halfbands: StackedHalfbands,
    coupled_in: f64,
    coupled_out: f64,
    drift: f64,
    noise: u64,
}

impl LadderState {
    /// Seed the thermal voltage's wander from the note's own random number, from -1 to 1.
    pub(crate) fn seed(&mut self, random: f64) {
        self.noise = ((random + 1.0) * NOISE_SEED_SCALE) as u64 + 1;
    }

    /// Work the coefficients out for a sample's cutoff and Resonance at a rate, moving the thermal voltage's wander on.
    pub(crate) fn prepare(
        &mut self,
        settings: &CompiledLadder,
        tuned: CutoffAndResonance,
        rate: f64,
    ) {
        let CutoffAndResonance { cutoff, resonance } = tuned;
        let pull = TAU * DRIFT_HERTZ / rate;
        // Low-passed white noise, scaled so that it strays about DRIFT_DEPTH: its spread is the noise's times
        // sqrt(pull / 2), and a uniform draw's spread is 1/sqrt(3).
        let scale = DRIFT_DEPTH * UNIFORM_VARIANCE_DIVISOR.sqrt() / (pull / TWICE).sqrt();
        self.drift += pull * (scale * draw(&mut self.noise) - self.drift);
        let octaves_moved =
            self.drift * (cutoff.max(LOWEST_CUTOFF) / CONVERTER_CENTER_HERTZ).log2();
        let cutoff =
            (cutoff * octaves_ratio(octaves_moved)).clamp(LOWEST_CUTOFF, HIGHEST_SHARE * rate);
        // One tangent serves every stage, each divided by its own capacitor, by its inverse worked out with the unit.
        let warped = prewarped(cutoff / (FAST * rate));
        let inverses = settings.unit.capacitor_inverses;
        for (gain, inverse) in self.gains.iter_mut().zip(inverses) {
            *gain = warped * inverse;
        }
        self.feedback = MOST_FEEDBACK * resonance.clamp(0.0, 1.0);
    }

    /// One sample through the ladder at its rate, by its settings as far through an edit's glide as it stands: eight
    /// times the rate through three halfbands, then the coupling capacitor.
    #[inline]
    pub(crate) fn process(&mut self, settings: &CompiledLadder, sample: FilterInput) -> f64 {
        let FilterInput { input, rate, edit_left } = sample;
        // The tanh's scale moves with the thermal voltage, as the cutoff does.
        let thermal = 1.0 + self.drift;
        let fed = input * settings.gain.input(edit_left) / thermal;
        let tap = settings.poles - 1;
        let mut halfbands = self.halfbands;
        let out = halfbands.run(HALFBANDS, fed, &mut |fast| self.step(settings, fast, tap));
        self.halfbands = halfbands;
        // The level held as Drive rises by the square root of its gain, as a player sets a driven filter's level.
        // Bass compensation gives back what the Resonance thins, 1/(1 + k) of the passband, at the output, so that Drive
        // alone decides how hard the input pair is pushed.
        let given_back = 1.0 + settings.compensation.value(edit_left) * self.feedback;
        let level = thermal * given_back * settings.gain.output(edit_left);
        self.coupled(out * level, rate)
    }

    /// The output through its coupling capacitor, which takes away any steady level.
    #[inline]
    fn coupled(&mut self, input: f64, rate: f64) -> f64 {
        let out = input - self.coupled_in + coupling_pole(rate) * self.coupled_out;
        self.coupled_in = input;
        self.coupled_out = flushed(out);
        self.coupled_out
    }

    /// One step at the fast rate: the stages' voltages solved by Newton's method, the integrators moved on, and
    /// the voltage of the stage asked for.
    #[inline]
    fn step(&mut self, settings: &CompiledLadder, input: f64, tap: usize) -> f64 {
        // The first guess runs on in a straight line from the last two steps, so that one or two passes meet.
        let mut voltages: [f64; STAGES] =
            std::array::from_fn(|stage| 2.0 * self.voltages[stage] - self.earlier[stage]);
        for _ in 0..settings.most_passes {
            let moved = self.newton_pass(&settings.unit, input, &voltages);
            let mut most: f64 = 0.0;
            for (voltage, by) in voltages.iter_mut().zip(moved) {
                *voltage += by;
                most = most.max(by.abs());
            }
            if most < settings.close_enough {
                break;
            }
        }
        for (integrator, voltage) in self.integrators.iter_mut().zip(voltages) {
            *integrator = flushed(2.0 * voltage - *integrator);
        }
        self.earlier = self.voltages;
        self.voltages = voltages;
        voltages[tap]
    }

    /// One pass of Newton's method: how far each stage's voltage moves towards the trapezoidal rule's solution. Stage i
    /// wants v_i = s_i + g_i (tanh(u_i) - tanh(v_i)), where u_0 is the input less k v_3 and u_i is v_(i-1), each with its
    /// pair's offset, less the offset's own tanh. The Jacobian's diagonal is a_i = 1 + g_i sech²(v_i), the stage before enters stage i by b_i = g_i
    /// sech²(u_i), and the last enters the first by c = g_0 k sech²(u_0); each move is written as alpha_i + beta_i times
    /// the first's, which the first's own equation then settles.
    #[inline]
    fn newton_pass(&self, unit: &StageUnit, input: f64, voltages: &[f64; STAGES]) -> [f64; STAGES] {
        let mut wanted = [0.0; STAGES];
        let mut diagonal = [0.0; STAGES];
        let mut coupling = [0.0; STAGES];
        for stage in 0..STAGES {
            let driving = if stage == 0 {
                input - self.feedback * voltages[STAGES - 1]
            } else {
                voltages[stage - 1]
            };
            // A pair off balance bends its curve to one side, tanh(u + o) - tanh(o), which passes through nothing at
            // rest, so that silence stays silent and only a sound gains the even harmonics.
            let offset = unit.offsets[stage];
            let driving_tanh = fast_tanh(driving + offset);
            let rest_tanh = unit.rests[stage];
            let own_tanh = fast_tanh(voltages[stage]);
            let gain = self.gains[stage];
            wanted[stage] = self.integrators[stage] + gain * (driving_tanh - rest_tanh - own_tanh)
                - voltages[stage];
            diagonal[stage] = 1.0 + gain * (1.0 - own_tanh * own_tanh);
            coupling[stage] = gain * (1.0 - driving_tanh * driving_tanh);
        }
        StageEquations { from_last: coupling[0] * self.feedback, wanted, diagonal, coupling }
            .moves()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::spec;
    use crate::dsp::testing::{decibels, sine, HALF_SECOND, RATE, SECOND, TWO_SECONDS};
    use crate::dsp::OCTAVE;
    use crate::synth::filters::testing::{
        filter_data, largest_difference, loudness, measured_filters, part, part_at, swept_saw,
        TONE_LEVEL, TRIED_CUTOFF,
    };
    use crate::synth::filters::{CompiledFilter, FilterModulation, FilterState};

    /// The second and third harmonics, by their numbers.
    const SECOND_HARMONIC: usize = 2;

    const THIRD_HARMONIC: usize = 3;

    #[test]
    fn a_ladder_passes_the_bass_and_cuts_four_poles_an_octave_above() {
        let ladder = part(spec::LADDER, 0.0);
        let (bass, passed, treble, cut) = (100.0, 0.9, 8000.0, 0.01);
        assert!(loudness(&ladder, bass) > passed);
        assert!(loudness(&ladder, treble) < cut);
    }

    /// A ladder's stages saturate: a sine near the cutoff loud comes out less than ten times as loud as it quiet.
    #[test]
    fn a_ladder_squashes_a_loud_sine() {
        let (resonance, near_cutoff, squashed) = (0.5, 900.0, 9.5);
        let ladder = part(spec::LADDER, resonance);
        let level = |amplitude: f64| {
            let mut state = FilterState::default();
            (0..SECOND)
                .map(|place| {
                    ladder
                        .process(
                            &mut state,
                            sine(near_cutoff, amplitude, place),
                            FilterModulation::default(),
                        )
                        .abs()
                })
                .skip(HALF_SECOND)
                .fold(0.0_f64, f64::max)
        };
        let (quiet, loud) = (0.05, 0.5);
        assert!(level(loud) < squashed * level(quiet), "{} against {}", level(loud), level(quiet));
    }

    /// A Ladder's level in decibels for a quiet sine at a frequency, at a Resonance and a Bass compensation.
    fn ladder_level(frequency: f64, resonance: f64, compensation: f64) -> f64 {
        let shares = [(spec::RESONANCE, resonance), (spec::BASS_COMPENSATION, compensation)];
        let data = filter_data(spec::LADDER, TRIED_CUTOFF, &shares);
        let filter = CompiledFilter::compiled(&data, RATE).expect("a ladder");
        decibels(loudness(&filter, frequency))
    }

    /// Resonance thins the Ladder's bass as the circuit's does, by 1/(1 + k), and full Bass compensation gives it back.
    #[test]
    fn bass_compensation_gives_back_the_bass_resonance_thins() {
        let (bass, resonance, kept_within, thinned_below) = (100.0, 0.9, 1.5, -9.0);
        let kept = ladder_level(bass, resonance, 1.0);
        let thinned = ladder_level(bass, resonance, 0.0);
        assert!(kept.abs() < kept_within, "kept at {kept:.1} dB");
        assert!(thinned < thinned_below, "thinned to {thinned:.1} dB");
    }

    /// A Ladder's even harmonics come from its unit's offsets: a sine through a driven Ladder of a seeded unit has a second
    /// harmonic, and one through a perfectly matched unit has none.
    #[test]
    fn a_ladders_unit_gives_it_even_harmonics() {
        use crate::dsp::spectrum::harmonic_decibels;
        let (hertz, heard, none) = (200, -70.0, -100.0);
        let second = |unit: StageUnit| {
            let (resonance, drive, cutoff) = (0.3, 0.5, 4000.0);
            let mut filter = part_at(spec::LADDER, resonance, drive, cutoff);
            filter.ladder.unit = unit;
            let mut state = FilterState::default();
            let out: Vec<f32> = (0..TWO_SECONDS)
                .map(|place| {
                    filter.process(
                        &mut state,
                        sine(hertz as f64, TONE_LEVEL, place),
                        FilterModulation::default(),
                    ) as f32
                })
                .collect();
            harmonic_decibels(&out, SECOND, hertz, SECOND_HARMONIC)
        };
        let matched = StageUnit::matched();
        assert!(second(StageUnit::seeded(1, &SPREAD)) > heard, "a unit's own second harmonic");
        assert!(second(matched) < none, "a matched unit has none");
    }

    /// A sine's third harmonic through an undriven-to-driven Ladder, in decibels under the sine.
    fn ladder_grit(drive: f64) -> f64 {
        use crate::dsp::spectrum::harmonic_decibels;
        let (hertz, cutoff) = (100, 6000.0);
        let filter = part_at(spec::LADDER, 0.0, drive, cutoff);
        let mut state = FilterState::default();
        let out: Vec<f32> = (0..TWO_SECONDS)
            .map(|place| {
                filter.process(
                    &mut state,
                    sine(hertz as f64, TONE_LEVEL, place),
                    FilterModulation::default(),
                ) as f32
            })
            .collect();
        harmonic_decibels(&out, SECOND, hertz, THIRD_HARMONIC)
    }

    /// The Ladder's grit rises with Drive at every quarter turn of the knob.
    #[test]
    fn ladder_grit_rises_with_drive() {
        let quarter_turns = [0.0, 0.25, 0.5, 0.75, 1.0];
        let grits: Vec<f64> = quarter_turns.iter().map(|drive| ladder_grit(*drive)).collect();
        assert!(grits.windows(SECOND_HARMONIC).all(|pair| pair[1] > pair[0]), "{grits:?}");
    }

    /// The Ladder's resonant peak stands out at a moderate level, not only a quiet one: through full Resonance the
    /// harmonic of a saw at half of full scale nearest the cutoff stands well above the note itself.
    #[test]
    fn a_ladders_peak_stands_out_at_a_moderate_level() {
        use crate::dsp::spectrum::harmonic_decibels;
        let (hertz, near_cutoff, stands_out) = (110, 9, 8.0);
        let filter = part_at(spec::LADDER, 1.0, 0.0, TRIED_CUTOFF);
        let mut state = FilterState::default();
        let saw = |place: usize| {
            TONE_LEVEL * (OCTAVE * ((place as f64 * hertz as f64 / RATE).fract()) - 1.0)
        };
        let out: Vec<f32> = (0..TWO_SECONDS)
            .map(|place| filter.process(&mut state, saw(place), FilterModulation::default()) as f32)
            .collect();
        let peak = harmonic_decibels(&out, SECOND, hertz, near_cutoff);
        assert!(peak > stands_out, "{peak:.1} dB over the note");
    }

    /// The Ladder's Newton's method stops at CLOSE_ENOUGH rather than solving each step to a sample's precision, and
    /// sounds the same: at every measured setting its sound strays from the closely solved one's by under -120 dB of
    /// its level.
    #[test]
    fn a_ladder_solved_closely_sounds_the_same() {
        let (closest, most_passes, unheard) = (1e-13, 12, -120.0);
        let largest = largest_difference(&measured_filters(spec::LADDER), |filter, level| {
            let closely = CompiledFilter {
                ladder: filter.ladder.solved_closely(closest, most_passes),
                ..*filter
            };
            swept_saw(&closely, level)
        });
        assert!(largest < unheard, "{largest:.1} dB");
    }
}
