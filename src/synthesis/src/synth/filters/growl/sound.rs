// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Growl's circuit: a two-integrator state-variable filter with no capacitors, each integrator a programmable op-amp
//! run open loop on its own compensation capacitor, so that the one current which sets the cutoff also sets how fast
//! each can move. Each integrator's input stage is a hyperbolic tangent, so that a loud sound slews, and slews the more
//! the lower the cutoff, since the slew limit is the cutoff times the stage's range; the input, the low-pass fed back
//! and the damping all pass that one first stage, so that the peak's pitch falls as it is driven; each output stops
//! smoothly at its rail, and at a low cutoff the output read leaves a small crossover step about zero. Levels are in units of the stages' saturation scale, about 4.8 V in the circuit.
//!
//! The two integrators are solved together each step by the trapezoidal rule (zero-delay feedback) and Newton's method
//! with a two-by-two Jacobian turned over in closed form, at eight times the rate. Uneven scales the seeded offsets of
//! the two input stages, which give the even harmonics, and the mismatch of the two integrators' speeds, which moves
//! the peak and the passband from one unit to the next; at none the two halves are matched. Soft adds the damping that
//! clamping diodes across the band-pass add once it grows past their knee, so that a loud ring is held smaller. The
//! damping never reaches zero, so that the filter cannot ring on by itself: with the offsets at rest and the rails
//! taking energy only, ln cosh of the two states never grows (`../llamatron_designs/notes/synthesis/QUALITY_RESEARCH.md`, 3.21).
// The circuit read from an annotated schematic and an open-hardware board's (CC-BY-SA 3.0, read for its
// facts only) and the programmable op-amp's public datasheet; the trapezoidal solve after Zavalishin's "The Art of VA
// Filter Design"; the model and the implementation are our own.

use std::f64::consts::TAU;

use super::GrowlPeak;
use crate::dsp::cutoff::prewarped;
use crate::dsp::four_stages::{draw, fast_tanh};
use crate::dsp::one_pole::OnePoleHighpass;
use crate::dsp::oversample::{StackedHalfbands, MOST_HALFBANDS};
use crate::dsp::response::{integrator_inverse, Response};
use crate::dsp::{flushed, GOLDEN_GAMMA, LOWEST_CUTOFF};
use crate::synth::filters::{CutoffAndResonance, DriveGain, DriveLevels, FilterInput, FilterMode};

/// Three halfbands, eight times the rate: the rails and the slewing of a loud high note fold back some 82 dB down,
/// against 64 at four times.
const HALFBANDS: usize = 3;
/// A full-scale sample at Drive 0, and at full Drive, in units of the stages' saturation scale: at Drive 0 a loud note
/// already leans on the first stage and slews at most cutoffs, as the circuit fed a modular level does; at full it tears
/// at every cutoff and meets the rails (3619 A). The rails hold the loudest the outputs swing, so the output is turned
/// down by less than the root of the knob's gain to hold the level as Drive rises.
const DRIVE_LEVELS: DriveLevels = DriveLevels { undriven: 2.5, most: 24.0, held: 0.4 };
/// The band-pass's one fixed gain, so that at the starting settings a saw through it is about as loud as through the
/// low-pass; its peak grows with Resonance, as the circuit's does, until the rails catch it (3620 A).
const BAND_GAIN: f64 = 3.8;
/// The damping, twice the damping ratio, with the Resonance pot's wiper at the band-pass end: a Q of 0.58.
const MOST_DAMPING: f64 = 1.72;
/// The least damping, twice the damping ratio, at full Resonance: a Q of about 40. The user decides it after hearing.
const LEAST_DAMPING: f64 = 0.024;
/// How long full Resonance may ring at a low cutoff, in seconds to fall 60 dB, which raises the least damping there:
/// a ring of ω0 t ζ dies 60 dB once it reaches ln 1000.
const LONGEST_RING_SECONDS: f64 = 1.0;
const SIXTY_DECIBELS_IN_NEPERS: f64 = 6.907_755_278_982_137;
/// How Resonance bends between the most and the least damping, so that the peak rises across the knob's travel.
const RESONANCE_BEND: i32 = 3;
/// The output stage's rail: zero below the knee, pulling back past it by the stiffness times the square of how far past,
/// smooth to its first derivative, so that full drive settles at 2.75, about 13 V.
const RAIL_KNEE: f64 = 2.5;
const RAIL_STIFFNESS: f64 = 16.0;
/// The clamping diodes of Soft: the band-pass level past which they conduct, about 0.6 V, and the damping they add
/// once fully on.
const SOFT_KNEE: f64 = 0.125;
const SOFT_DAMPING: f64 = 0.25;
/// At full Uneven, each input stage's offset lies between these, with a random sign, and the two integrators' speeds
/// lie apart by up to this share either way: at the starting 30%, the circuit's 2 to 6 mV against its stage's 100 mV,
/// and its 3%.
const LEAST_OFFSET: f64 = 0.067;
const MOST_OFFSET: f64 = 0.2;
const MOST_MISMATCH: f64 = 0.1;
/// The output stage's crossover: starved of bias at a low set current, its two output transistors leave a small step
/// about zero where neither conducts. The step at the lowest cutoff, about 24 mV, each unit's within this share either
/// way of it; and the cutoff above which the set current biases the stage enough to show none, the step growing evenly
/// in octaves as the cutoff falls from it (3731 A).
const CROSSOVER_STEP: f64 = 0.005;
const CROSSOVER_SPREAD: f64 = 0.3;
const CROSSOVER_HERTZ: f64 = 250.0;
/// The output's coupling capacitor and its load, whose corner takes away what the offsets leave steady.
const COUPLING_HERTZ: f64 = 1.6;
/// Newton's method stops once neither output moves by more than this, since a pass leaves an error about the square of
/// its move, here about 1e-8 (160 dB under the stages' scale), and never takes more passes than this.
const CLOSE_ENOUGH: f64 = 1e-4;
const MOST_PASSES: usize = 8;
/// The two integrators: the band-pass first, the low-pass second.
const INTEGRATORS: usize = 2;
const BAND: usize = 0;
const LOW: usize = 1;

/// The parts of one Growl that are its own: each input stage's offset and the tanh of it, each integrator's speed as a
/// share of the cutoff's, and its output stage's crossover step at the lowest cutoff.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GrowlUnit {
    offsets: [f64; INTEGRATORS],
    rests: [f64; INTEGRATORS],
    speeds: [f64; INTEGRATORS],
    crossover: f64,
}

impl GrowlUnit {
    /// A unit seeded by a number, such as the instrument's, its offsets and mismatch scaled by Uneven from 0 to 1; its
    /// crossover, which no knob turns off, by none.
    fn seeded(seed: u64, uneven: f64) -> GrowlUnit {
        let mut state = seed.wrapping_mul(GOLDEN_GAMMA) | 1;
        let offsets = std::array::from_fn(|_| {
            let size = LEAST_OFFSET + (MOST_OFFSET - LEAST_OFFSET) * (draw(&mut state) + 1.0) / 2.0;
            uneven * size.copysign(draw(&mut state))
        });
        let mismatch = uneven * MOST_MISMATCH * draw(&mut state);
        GrowlUnit {
            offsets,
            rests: offsets.map(fast_tanh),
            speeds: [1.0 + mismatch, 1.0 - mismatch],
            crossover: CROSSOVER_STEP * (1.0 + CROSSOVER_SPREAD * draw(&mut state)),
        }
    }

    /// Its output stage's crossover step at a cutoff in hertz: its whole step at the lowest cutoff, none from
    /// CROSSOVER_HERTZ up, and between growing evenly in octaves as the cutoff falls.
    #[inline]
    fn crossover_at(&self, cutoff: f64) -> f64 {
        let fallen = (CROSSOVER_HERTZ / cutoff).log2() / (CROSSOVER_HERTZ / LOWEST_CUTOFF).log2();
        self.crossover * fallen.clamp(0.0, 1.0)
    }
}

/// The output stage's crossover step at one sample's cutoff, and its inverse, so that the fast rate's steps multiply.
#[derive(Clone, Copy)]
struct GrowlCrossover {
    step: f64,
    inverse: f64,
}

impl GrowlCrossover {
    /// A step, none for a stage biased enough to show none.
    #[inline]
    fn new(step: f64) -> GrowlCrossover {
        let inverse = if step > 0.0 { 1.0 / step } else { 0.0 };
        GrowlCrossover { step, inverse }
    }

    /// An output through the step: moved toward zero by it once well past it, and passed only faintly within it,
    /// smoothly, so that a quiet sound comes out gritty and a loud one barely touched.
    #[inline]
    fn pass(&self, output: f64) -> f64 {
        if self.step <= 0.0 {
            return output;
        }
        output - self.step * fast_tanh(output * self.inverse)
    }
}

/// A Growl's own settings, shared by every note: Drive's gains, Uneven from 0 to 1 and the unit it seeds, its Peak,
/// which output its Mode reads, and how many halfbands the circuit runs behind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CompiledGrowl {
    gain: DriveGain,
    uneven: f64,
    unit: GrowlUnit,
    peak: GrowlPeak,
    mode: FilterMode,
    halfbands: usize,
}

impl CompiledGrowl {
    /// A Growl's settings, its unit the default until the instrument seeds its own, its circuit at eight times the
    /// rate it is fed at.
    pub(crate) fn new(drive: f64, uneven: f64, peak: GrowlPeak, mode: FilterMode) -> CompiledGrowl {
        let uneven = uneven.clamp(0.0, 1.0);
        CompiledGrowl {
            gain: DriveGain::new(drive, &DRIVE_LEVELS),
            uneven,
            unit: GrowlUnit::seeded(0, uneven),
            peak,
            mode,
            halfbands: HALFBANDS,
        }
    }

    /// Glide Drive's gains from where the Growl an edit replaces had them, with as much of that edit's move left.
    pub(crate) fn glide_from(&mut self, old: &CompiledGrowl, left: f64) {
        self.gain.glide_from(&old.gain, left);
    }

    /// The circuit run behind fewer halfbands, for a part whose own sound leaves it clean enough at less: Drone's band
    /// runs it behind two, four times the rate, its stray tones 63 dB down or better at every band setting, the voice
    /// some 38% cheaper than at eight times.
    pub(crate) fn with_halfbands(mut self, halfbands: usize) -> CompiledGrowl {
        self.halfbands = halfbands.min(MOST_HALFBANDS);
        self
    }

    /// What the circuit does to a steady sine of a frequency, so quiet that each input stage is its slope at rest,
    /// the rails and the clamping diodes do not conduct, and Drive's gains are left out; the crossover step, which a
    /// sound of an ordinary level passes nearly whole, is left out too.
    pub(crate) fn quiet_response(
        &self,
        tuned: CutoffAndResonance,
        hertz: f64,
        rate: f64,
    ) -> Response {
        let cutoff = tuned.held(rate);
        let fast = rate * (1usize << self.halfbands) as f64;
        let warped = prewarped(cutoff / fast);
        let integrator = integrator_inverse(hertz, fast);
        let [band_slope, low_slope] = self.unit.rests.map(|rest| 1.0 - rest * rest);
        let [band_speed, low_speed] = self.unit.speeds;
        let GrowlDamping { through_stage, after_stage } =
            GrowlDamping::new(cutoff, tuned.resonance);
        let low_of_band = Response::from(warped * low_speed * low_slope) / integrator;
        let band = Response::from(band_slope)
            / (integrator / (warped * band_speed)
                + (low_of_band + through_stage) * band_slope
                + after_stage);
        let coupled = OnePoleHighpass::new(COUPLING_HERTZ, rate).response(hertz, rate);
        let output =
            if self.mode == FilterMode::Band { band * BAND_GAIN } else { band * low_of_band };
        output * coupled
    }

    /// Seed the unit by a number, such as the instrument's.
    pub(crate) fn seed(&mut self, seed: u64) {
        self.unit = GrowlUnit::seeded(seed, self.uneven);
    }
}

/// The damping, as twice the damping ratio, in its two places: the share the circuit's damping path feeds back
/// through the first input stage, and the share that holds every ring within its longest, taken after that stage.
/// Driven hard, the stage passes a slow movement of the low-pass at only its mean slope, so damping through it alone
/// would leave the loop a slow mode under 20 Hz that rings for tens of seconds; after the stage nothing slews it.
#[derive(Clone, Copy)]
struct GrowlDamping {
    through_stage: f64,
    after_stage: f64,
}

impl GrowlDamping {
    /// At a cutoff in hertz and a Resonance from 0 to 1: in all, from the circuit's most down to the least, raised at
    /// a low cutoff so that the ring dies within its longest.
    #[inline]
    fn new(cutoff: f64, resonance: f64) -> GrowlDamping {
        let ring_floor = 2.0 * SIXTY_DECIBELS_IN_NEPERS / (TAU * cutoff * LONGEST_RING_SECONDS);
        let least = LEAST_DAMPING.max(ring_floor);
        let whole =
            least + (MOST_DAMPING - least) * (1.0 - resonance.clamp(0.0, 1.0)).powi(RESONANCE_BEND);
        GrowlDamping { through_stage: whole - ring_floor, after_stage: ring_floor }
    }
}

/// The rail's pull on an output, and its slope.
#[inline]
fn rail(value: f64) -> (f64, f64) {
    let over = value.abs() - RAIL_KNEE;
    if over <= 0.0 {
        return (0.0, 0.0);
    }
    (RAIL_STIFFNESS * over * over.copysign(value), 2.0 * RAIL_STIFFNESS * over)
}

/// The damping the clamping diodes add to the band-pass, and its slope: none while it is small, the full SOFT_DAMPING
/// once it is well past the knee, smooth between.
#[inline]
fn clamped(band: f64) -> (f64, f64) {
    let bent = fast_tanh(band / SOFT_KNEE);
    (SOFT_DAMPING * (band - SOFT_KNEE * bent), SOFT_DAMPING * bent * bent)
}

/// What one step of the circuit takes: the input, each integrator's gain, the damping, and what the unit and Peak add.
#[derive(Clone, Copy)]
struct GrowlStep {
    gains: [f64; INTEGRATORS],
    damping: GrowlDamping,
    unit: GrowlUnit,
    is_soft: bool,
}

/// An input stage's tangent where the last pass of Newton's method met it: T(u) is about `through + slope * u` near
/// there.
#[derive(Clone, Copy, Debug, Default)]
struct StageLine {
    through: f64,
    slope: f64,
}

impl StageLine {
    /// The tangent of a stage at its input, from the stage's output there (tanh(u + o)) and its rest (tanh(o)).
    #[inline]
    fn new(stage_input: f64, stage_output: f64, rest: f64) -> StageLine {
        let slope = 1.0 - stage_output * stage_output;
        StageLine { through: stage_output - rest - slope * stage_input, slope }
    }
}

/// One pass of Newton's method: how far each output moves, and each input stage's tangent where the pass met it.
struct NewtonPass {
    moves: [f64; INTEGRATORS],
    lines: [StageLine; INTEGRATORS],
}

/// What a Growl keeps from step to step: the integrators' trapezoidal states, and each input stage's tangent where
/// the last step's solve ended, from which the next step's first guess is the circuit's solution.
#[derive(Clone, Copy, Debug, Default)]
struct GrowlCircuit {
    states: [f64; INTEGRATORS],
    lines: [StageLine; INTEGRATORS],
}

impl GrowlCircuit {
    /// One step at the fast rate: both outputs solved by Newton's method, the integrators moved on; the band-pass and
    /// the low-pass.
    #[inline]
    fn step(&mut self, step: &GrowlStep, input: f64) -> [f64; INTEGRATORS] {
        let [band_state, low_state] = self.states;
        let [mut band, mut low] = self.first_guess(step, input);
        for _ in 0..MOST_PASSES {
            let NewtonPass { moves: [band_move, low_move], lines } =
                self.newton_pass(step, input, [band, low]);
            band -= band_move;
            low -= low_move;
            self.lines = lines;
            if band_move.abs().max(low_move.abs()) < CLOSE_ENOUGH {
                break;
            }
        }
        self.states = [flushed(2.0 * band - band_state), flushed(2.0 * low - low_state)];
        [band, low]
    }

    /// The first guess: the circuit solved with each input stage taken as its tangent from the last step, the rails
    /// and the diodes left out, from which Newton's method mostly meets in one or two passes, where the linear
    /// circuit's solution took about one more when driven.
    #[inline]
    fn first_guess(&self, step: &GrowlStep, input: f64) -> [f64; INTEGRATORS] {
        let [band_state, low_state] = self.states;
        let [band_gain, low_gain] = step.gains;
        let [first, second] = self.lines;
        let GrowlDamping { through_stage, after_stage } = step.damping;
        let band = (band_state
            + band_gain
                * (first.through + first.slope * (input - low_state - low_gain * second.through)))
            / (1.0
                + band_gain
                    * (first.slope * (through_stage + low_gain * second.slope) + after_stage));
        [band, low_state + low_gain * (second.through + second.slope * band)]
    }

    /// One pass of Newton's method on the two trapezoidal equations
    /// B = s_B + g_B (T_B(x - L - k B - D(B)) - h B - R(B)) and L = s_L + g_L (T_L(B) - R(L)),
    /// where T is an input stage's tanh(u + o) - tanh(o), k and h the damping through and after it, R the rail and D
    /// the Soft diodes.
    #[inline]
    fn newton_pass(&self, step: &GrowlStep, input: f64, guess: [f64; INTEGRATORS]) -> NewtonPass {
        let [band, low] = guess;
        let [band_gain, low_gain] = step.gains;
        let unit = &step.unit;
        let GrowlDamping { through_stage, after_stage } = step.damping;
        let (diodes, diodes_slope) = if step.is_soft { clamped(band) } else { (0.0, 0.0) };
        let first_input = input - low - through_stage * band - diodes;
        let first_in = fast_tanh(first_input + unit.offsets[BAND]);
        let second_in = fast_tanh(band + unit.offsets[LOW]);
        let first = StageLine::new(first_input, first_in, unit.rests[BAND]);
        let second = StageLine::new(band, second_in, unit.rests[LOW]);
        let (band_rail, band_rail_slope) = rail(band);
        let (low_rail, low_rail_slope) = rail(low);
        let band_error = band
            - self.states[BAND]
            - band_gain * (first_in - unit.rests[BAND] - after_stage * band - band_rail);
        let low_error =
            low - self.states[LOW] - low_gain * (second_in - unit.rests[LOW] - low_rail);
        // The Jacobian [[a, b], [c, e]], turned over in closed form.
        let a = 1.0
            + band_gain
                * (first.slope * (through_stage + diodes_slope) + after_stage + band_rail_slope);
        let b = band_gain * first.slope;
        let c = -low_gain * second.slope;
        let e = 1.0 + low_gain * low_rail_slope;
        let inverse = 1.0 / (a * e - b * c);
        NewtonPass {
            moves: [
                (e * band_error - b * low_error) * inverse,
                (a * low_error - c * band_error) * inverse,
            ],
            lines: [first, second],
        }
    }
}

/// What one note's Growl keeps: its circuit, the halfbands up to eight times the rate and back, and the coupling
/// capacitor.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GrowlState {
    circuit: GrowlCircuit,
    halfbands: StackedHalfbands,
    coupling: OnePoleHighpass,
}

impl GrowlState {
    /// At rest, for a sample rate.
    pub(crate) fn new(rate: f64) -> GrowlState {
        GrowlState {
            circuit: GrowlCircuit::default(),
            halfbands: StackedHalfbands::default(),
            coupling: OnePoleHighpass::new(COUPLING_HERTZ, rate),
        }
    }

    /// One sample through the circuit at its cutoff and Resonance, by its settings and its Mode: the low-pass, or the
    /// band-pass by its one fixed gain.
    #[inline]
    pub(crate) fn process(
        &mut self,
        settings: &CompiledGrowl,
        tuned: CutoffAndResonance,
        sample: FilterInput,
    ) -> f64 {
        let mode = settings.mode;
        let cutoff = tuned.held(sample.rate);
        let fast = sample.rate * (1usize << settings.halfbands) as f64;
        let warped = prewarped(cutoff / fast);
        let unit = settings.unit;
        let step = GrowlStep {
            gains: [warped * unit.speeds[BAND], warped * unit.speeds[LOW]],
            damping: GrowlDamping::new(cutoff, tuned.resonance),
            unit,
            is_soft: settings.peak == GrowlPeak::Soft,
        };
        let (output, scale) = if mode == FilterMode::Band { (BAND, BAND_GAIN) } else { (LOW, 1.0) };
        let GrowlState { circuit, halfbands, coupling } = self;
        let fed = sample.input * settings.gain.input(sample.edit_left);
        // The step is on the output read, after the loop, so that it never feeds the circuit's own states.
        let crossover = GrowlCrossover::new(unit.crossover_at(cutoff));
        let out = halfbands.run(settings.halfbands, fed, &mut |fast_input| {
            crossover.pass(circuit.step(&step, fast_input)[output])
        });
        coupling.process(out * scale * settings.gain.output(sample.edit_left))
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;

    use super::super::constants::{HARD, NAME, PEAK, SOFT, UNEVEN};
    use crate::constants::spec;
    use crate::dsp::spectrum::harmonic_decibels;
    use crate::dsp::testing::{decibels, rms, saw, sine, HALF_SECOND, RATE, SECOND, TWO_SECONDS};
    use crate::dsp::PERCENT;
    use crate::synth::filters::testing::{filter_data, loudness, TONE_LEVEL, TRIED_CUTOFF};
    use crate::synth::filters::{
        CompiledFilter, FilterModulation, FilterState, STARTING_CUTOFF, STARTING_RESONANCE,
    };

    /// The loud sine the harmonics are read from, near full scale, and its note.
    const LOUD: f64 = 0.9;
    const NOTE_HERTZ: usize = 110;
    const SECOND_HARMONIC: usize = 2;
    const THIRD_HARMONIC: usize = 3;
    /// The instrument a test's unit is seeded by.
    const SEED: u64 = 1;

    /// A Growl at a cutoff with the shares and the other settings given, its unit seeded.
    ///
    /// Where a test's Growl stands where it gives no Resonance or Drive: the other filters' starts, a quarter and none,
    /// so that a test hears only what it sets.
    fn growl(cutoff: f64, shares: &[(&str, f64)], others: &[(&str, Data)]) -> CompiledFilter {
        let plain = [(spec::RESONANCE, STARTING_RESONANCE as f64 / PERCENT), (spec::DRIVE, 0.0)];
        let is_left_out = |(key, _): &&(&str, f64)| shares.iter().all(|(given, _)| given != key);
        let mut all: Vec<(&str, f64)> = plain.iter().filter(is_left_out).copied().collect();
        all.extend_from_slice(shares);
        let mut data = filter_data(NAME, cutoff, &all);
        for (key, value) in others {
            data.set(key, value.clone());
        }
        let mut filter = CompiledFilter::compiled(&data, RATE).expect("a Growl");
        filter.seed_unit(SEED);
        filter
    }

    /// What a filter plays from an input, sample by sample, for a number of samples.
    fn played(filter: &CompiledFilter, input: impl Fn(usize) -> f64, samples: usize) -> Vec<f32> {
        let mut state = FilterState::default();
        (0..samples)
            .map(|place| {
                filter.process(&mut state, input(place), FilterModulation::default()) as f32
            })
            .collect()
    }

    /// A harmonic of the loud sine through a filter, in decibels under the note.
    fn harmonic(filter: &CompiledFilter, number: usize) -> f64 {
        let out = played(filter, |place| sine(NOTE_HERTZ as f64, LOUD, place), TWO_SECONDS);
        harmonic_decibels(&out, SECOND, NOTE_HERTZ, number)
    }

    /// The integrators slew at a rate the cutoff sets: at Drive 0 a loud low note through a cutoff of 250 Hz comes out
    /// with its third harmonic far louder than through 4 kHz, where it passes clean.
    #[test]
    fn a_growl_tears_a_loud_note_the_more_the_lower_its_cutoff() {
        let (low, high, far_apart, uneven) = (250.0, 4000.0, 60.0, 0.0);
        let at = |cutoff: f64| harmonic(&growl(cutoff, &[(UNEVEN, uneven)], &[]), THIRD_HARMONIC);
        let (torn, clean) = (at(low), at(high));
        assert!(torn - clean > far_apart, "{torn:.1} dB against {clean:.1} dB");
    }

    /// Drive pushes the note harder into the input stages: at 1 kHz full Drive gives a far louder third harmonic than
    /// none.
    #[test]
    fn drive_adds_grit_to_a_growl() {
        let (louder_by, uneven) = (20.0, 0.0);
        let at = |drive: f64| {
            harmonic(
                &growl(TRIED_CUTOFF, &[(spec::DRIVE, drive), (UNEVEN, uneven)], &[]),
                THIRD_HARMONIC,
            )
        };
        let (none, full) = (at(0.0), at(1.0));
        assert!(full - none > louder_by, "{full:.1} dB against {none:.1} dB");
    }

    /// Uneven gives the even harmonics of offset input stages: none at 0%, a second harmonic at the starting 30%, and a
    /// louder one at 100%.
    #[test]
    fn uneven_gives_a_growl_even_harmonics() {
        let (none, heard, drive, starting_share) = (-120.0, -80.0, 0.5, 0.3);
        let at = |uneven: f64| {
            harmonic(
                &growl(TRIED_CUTOFF, &[(spec::DRIVE, drive), (UNEVEN, uneven)], &[]),
                SECOND_HARMONIC,
            )
        };
        let (matched, starting, most) = (at(0.0), at(starting_share), at(1.0));
        assert!(matched < none, "matched halves: {matched:.1} dB");
        assert!(starting > heard, "at 30%: {starting:.1} dB");
        assert!(most > starting, "{most:.1} dB against {starting:.1} dB");
    }

    /// The low-pass keeps the bass and cuts two poles an octave above; the band-pass takes the bass away.
    #[test]
    fn a_growls_mode_chooses_its_low_pass_or_its_band_pass() {
        let (bass, treble, passed, cut) = (100.0, 8000.0, 0.9, 0.03);
        let low = growl(TRIED_CUTOFF, &[], &[]);
        let band = growl(TRIED_CUTOFF, &[], &[(spec::MODE, Data::text(spec::BAND))]);
        assert!(loudness(&low, bass) > passed, "the low-pass keeps the bass");
        assert!(loudness(&low, treble) < cut, "the low-pass cuts the treble");
        assert!(loudness(&band, bass) < passed / 2.0, "the band-pass takes the bass away");
    }

    /// How loud a loud burst at the cutoff rings once the burst has ended, over the three bursts' lengths after it:
    /// its loudness, not its one loudest sample, which a slewing first stage may leave at the burst's end.
    fn ring_loudness(filter: &CompiledFilter) -> f64 {
        let (bursts_a_second, ring_bursts) = (20, 3);
        let burst = SECOND / bursts_a_second;
        let out = played(
            filter,
            |place| if place < burst { sine(TRIED_CUTOFF, LOUD, place) } else { 0.0 },
            SECOND,
        );
        rms(&out[burst..burst * (1 + ring_bursts)])
    }

    /// A saw's level through a filter once it has settled, in decibels.
    fn saw_level(filter: &CompiledFilter) -> f64 {
        let hertz = 55.0;
        let out = played(filter, |place| saw(hertz, TONE_LEVEL, place), SECOND);
        decibels(rms(&out[HALF_SECOND..]))
    }

    /// Drive 0 already feeds the circuit hotter than its first stage's range: a loud note through the starting cutoff
    /// comes out with a third harmonic no more than 75 dB under it (87 dB before 3619 A).
    #[test]
    fn a_loud_note_leans_on_a_growl_at_drive_0() {
        let (most_under, uneven) = (-75.0, 0.0);
        let filter = growl(STARTING_CUTOFF as f64, &[(UNEVEN, uneven)], &[]);
        let third = harmonic(&filter, THIRD_HARMONIC);
        assert!(third > most_under, "{third:.1} dB");
    }

    /// The band-pass as the circuit has it: at the starting Resonance a saw through it is within a decibel of the
    /// low-pass, and its peak grows with Resonance, full Resonance more than 9 dB louder than none.
    #[test]
    fn a_growls_band_pass_stands_with_its_low_pass_and_grows_with_resonance() {
        let (within, grown_by) = (1.0, 9.0);
        let starting = [(spec::RESONANCE, STARTING_RESONANCE as f64 / PERCENT)];
        let band_mode = [(spec::MODE, Data::text(spec::BAND))];
        let cutoff = STARTING_CUTOFF as f64;
        let low = saw_level(&growl(cutoff, &starting, &[]));
        let band = saw_level(&growl(cutoff, &starting, &band_mode));
        assert!((band - low).abs() < within, "band {band:.1} dB against low {low:.1} dB");
        let at =
            |resonance: f64| saw_level(&growl(cutoff, &[(spec::RESONANCE, resonance)], &band_mode));
        let (none, full) = (at(0.0), at(1.0));
        assert!(full - none > grown_by, "{full:.1} dB against {none:.1} dB");
    }

    /// Drive holds a Growl's level as it rises: at none, half and full Resonance, a saw at every quarter of the knob's
    /// travel is never quieter than at Drive 0 by more than half a decibel, nor louder by 5 dB, though its rails square
    /// it off (7 dB louder at full Drive before 3619 A).
    #[test]
    fn drive_holds_a_growls_level() {
        let (most_quieter, most_louder, quarters) = (-0.5, 5.0, 4);
        let (none, half, full) = (0.0, 0.5, 1.0);
        for resonance in [none, half, full] {
            let level = |drive: f64| {
                saw_level(&growl(
                    TRIED_CUTOFF,
                    &[(spec::RESONANCE, resonance), (spec::DRIVE, drive)],
                    &[],
                ))
            };
            let undriven = level(0.0);
            let levels: Vec<f64> = (1..=quarters)
                .map(|quarter| level(f64::from(quarter) / f64::from(quarters)) - undriven)
                .collect();
            let is_held = levels.iter().all(|apart| (most_quieter..most_louder).contains(apart));
            assert!(is_held, "at Resonance {resonance}: {levels:.1?} dB from Drive 0");
        }
    }

    /// A held low note at Growl's extremes moves a speaker's cone by nothing below 10 Hz: at the lowest cutoff and at
    /// 60 Hz, at no and full Resonance, full Drive, Hard and Soft, from either output, once the note has settled, the
    /// energy below 10 Hz stays 50 dB under the whole. Before the damping that holds every ring was taken after the
    /// input stage, a driven loop at 60 Hz rang a slow mode near 10 Hz for tens of seconds, and at 20 Hz near 5 Hz
    /// with most of the sound's energy.
    #[test]
    fn a_held_low_note_puts_nothing_below_10_hz() {
        use crate::dsp::LOWEST_CUTOFF;
        let (low_cutoff, most_below) = (60.0, -50.0);
        let extremes = [LOWEST_CUTOFF, low_cutoff].into_iter().flat_map(|cutoff| {
            [0.0, 1.0].into_iter().flat_map(move |resonance| {
                [HARD, SOFT].into_iter().flat_map(move |peak| {
                    [spec::LOW, spec::BAND].map(|mode| (cutoff, resonance, peak, mode))
                })
            })
        });
        for (cutoff, resonance, peak, mode) in extremes {
            let below = settled_below_10_hz(cutoff, resonance, peak, mode);
            assert!(
                below < most_below,
                "{cutoff} Hz, Resonance {resonance}, {peak}, {mode}: {below:.1} dB"
            );
        }
    }

    /// The energy below 10 Hz of a loud low note through a fully driven Growl, once the note has settled, against the
    /// whole, in decibels.
    fn settled_below_10_hz(cutoff: f64, resonance: f64, peak: &str, mode: &str) -> f64 {
        use crate::dsp::testing::speaker_limits::below_decibels;
        // A low note of whole hertz, whose saw's folded partials all fall on its own harmonics, none below 10 Hz.
        let (note, settled, top_hertz) = (60.0, TWO_SECONDS, 10.0);
        let shares = [(spec::RESONANCE, resonance), (spec::DRIVE, 1.0), (UNEVEN, 0.0)];
        let others = [(PEAK, Data::text(peak)), (spec::MODE, Data::text(mode))];
        let filter = growl(cutoff, &shares, &others);
        let out = played(&filter, |place| saw(note, LOUD, place), 2 * settled);
        below_decibels(&out[settled..], RATE, top_hertz)
    }

    /// A 20 Hz sine at a level through a Growl at a cutoff, Drive 0, no Resonance and matched halves: its third
    /// harmonic against it once settled, in decibels.
    fn low_third(cutoff: f64, level: f64) -> f64 {
        let (note, settled) = (20, SECOND);
        let shares = [(spec::RESONANCE, 0.0), (UNEVEN, 0.0)];
        let filter = growl(cutoff, &shares, &[]);
        let out = played(&filter, |place| sine(note as f64, level, place), settled + SECOND);
        harmonic_decibels(&out[settled..], SECOND, note, THIRD_HARMONIC)
    }

    /// The output stage's crossover step grits a quiet note at a low cutoff, the more the lower and the quieter: a
    /// 20 Hz sine at -40 dB of full scale has its third harmonic, which a dead zone about zero sounds, over -40 dB
    /// through 40 Hz, under that through 120 Hz, and under -80 dB through 1 kHz, where the stage shows no step; and at
    /// 40 Hz the same sine 20 dB louder has a smaller third, where a saturating stage would give it a larger one
    /// (3731 A).
    #[test]
    fn a_growls_output_step_grits_a_quiet_note_the_more_the_lower_its_cutoff() {
        let (lowest, middle, high) = (40.0, 120.0, 1000.0);
        let (quiet, louder) = (0.01, 0.1);
        let (gritty, clean) = (-40.0, -80.0);
        let [at_lowest, at_middle, at_high] =
            [lowest, middle, high].map(|cutoff| low_third(cutoff, quiet));
        let thirds = [at_lowest, at_middle, at_high];
        assert!(at_lowest > gritty, "{thirds:.1?} dB");
        assert!(at_lowest > at_middle && at_middle > at_high, "{thirds:.1?} dB");
        assert!(at_high < clean, "{thirds:.1?} dB");
        let loud_third = low_third(lowest, louder);
        assert!(loud_third < at_lowest, "{loud_third:.1} against {at_lowest:.1} dB");
    }

    /// Soft's diodes damp the band-pass as it grows: a loud ring at full Resonance is quieter than Hard's, from the
    /// low-pass and the band-pass alike.
    #[test]
    fn a_soft_peak_rings_quieter_than_a_hard_one() {
        let smaller = 0.85;
        for mode in [spec::LOW, spec::BAND] {
            let resonance = [(spec::RESONANCE, 1.0)];
            let hard =
                ring_loudness(&growl(TRIED_CUTOFF, &resonance, &[(spec::MODE, Data::text(mode))]));
            let soft_peak = [(spec::MODE, Data::text(mode)), (PEAK, Data::text(SOFT))];
            let soft = ring_loudness(&growl(TRIED_CUTOFF, &resonance, &soft_peak));
            assert!(soft < smaller * hard, "{mode}: {soft:.3} against {hard:.3}");
        }
    }
}
