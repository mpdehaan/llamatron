// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Toy: the talking toys' tenth-order lattice at its clock, reading the frames of the line a note says, its staircase
//! written into the host's rate as band-limited steps and rolled off as the toys' speakers did
//! (`../llamatron_designs/notes/synthesis/SPEECH.md` 7.1, 7.4 and 7.5).
//!
//! The lattice, its 14-bit wrap and 12-bit clip, the chirp, the noise register and the interpolation's steps and
//! withholding follow MAME's sound devices, `src/devices/sound/` (BSD-3-Clause; Frank Palazzolo, Aaron Giles, Jonathan
//! Gevaryahu, Raphael Nabet, Couriersud, Michael Zapf), as the chapter describes them. The voiced pulse restarting at
//! its exact fractional period follows Plaits' `plaits/dsp/speech/lpc_speech_synth.cc` (MIT; Emilie Gillet), and the
//! staircase's steps stmlib's one-sample-delayed BLEP (MIT; Emilie Gillet).

use std::f64::consts::TAU;

use super::constants::chip::{CHIRP, INTERPOLATION_SHIFTS};
use super::gauges::{MovedGauges, SpeechGauges, SpeechMoves};
use super::settings::SpeechGlide;
use super::toy_frames::{
    Rounding, ToyFrame, LOUDEST_ENERGY, ORDER, TABLE_UNIT, TOY_FRAMES_A_SECOND,
};
use super::SpokenLine;
use crate::dsp::blep::{next_sample, this_sample};
use crate::dsp::{Biquad, OCTAVE, SEMITONES_AN_OCTAVE};
use crate::synth::oscillators::{frequency_of, OscillatorSample, SampledNote};

/// The interpolation's steps in a frame.
const STEPS_A_FRAME: usize = 8;
/// The clock the chirp's 52 entries were made for: at another clock it is read faster or slower to keep its length.
const CHIRP_CLOCK: f64 = 8000.0;
/// The fixed-point lattice's running values wrap at 14 bits and its output is clipped to 12.
const RUNNING_BITS: u32 = 14;
const OUTPUT_HIGHEST: i64 = 2047;
const OUTPUT_LOWEST: i64 = -2048;
/// A product's shift back to the running value's units: the coefficients' 1/512.
const PRODUCT_SHIFT: u32 = 9;
/// The excitation's shift up into the running value's units.
const EXCITATION_SHIFT: u32 = 6;
/// The noise register: 13 bits, clocked 20 times a sample, its feedback the XOR of bits 12, 3, 2 and 0; its output
/// sets the unvoiced excitation's sign.
const NOISE_BITS: u32 = 13;
const NOISE_CLOCKS: usize = 20;
const NOISE_TAPS: [u32; 4] = [12, 3, 2, 0];
const NOISE_LEVEL: f64 = 64.0;
/// The chirp's and the noise's signed bytes as a share of full.
const BYTE_FULL: f64 = 128.0;
/// Buzz's level where the chirp plays as the chip's: its starting 50%.
const PLAIN_BUZZ: f64 = 0.5;
/// The speaker's and output filter's roll-off: a gentle two-pole low-pass at a share of the clock.
const SPEAKER_SHARE: f64 = 0.6;
const SPEAKER_QUALITY: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// The chip's longest pitch period at its 8 kHz clock, its lowest pitch (50 Hz), in clock samples (SPEECH.md 7.1).
const LONGEST_CHIP_PERIOD: f64 = 159.0;
/// The shortest pitch period, in clock samples.
const SHORTEST_PERIOD: f64 = 2.0;

/// The breath's one-pole: how much of its last value each new noise value adds to, and the level of its second half
/// of each pitch period, from where it starts (eSpeak NG, GPL-3.0-or-later; SPEECH.md 5.4).
const BREATH_HOLD: f64 = 0.75;
const HALF_PERIOD: f64 = 0.5;
const SECOND_HALF_LEVEL: f64 = 0.5;
/// The breath's power against the noise's: the one-pole's gain over the whole band, `1 / (1 - 0.75^2)`, times the mean
/// of a full first half and a halved second half, `(1 + 0.25) / 2`.
const BREATH_POWER: f64 =
    1.0 / (1.0 - BREATH_HOLD * BREATH_HOLD) * (1.0 + SECOND_HALF_LEVEL * SECOND_HALF_LEVEL) / 2.0;

/// The chirp's power over one period, its signed bytes' squares summed as shares of full.
const CHIRP_POWER: f64 = {
    let mut sum = 0.0;
    let mut at = 0;
    while at < CHIRP.len() {
        let share = CHIRP[at] as f64 / BYTE_FULL;
        sum += share * share;
        at += 1;
    }
    sum
};

/// The root-mean-square level of the lattice's excitation, as a share of a full byte, at Buzz's plain level: the
/// chirp's for a voiced frame, scaled to its period (`pulse_scale`) so the same at every pitch; the noise's for an
/// unvoiced one, about three times the chirp's.
pub(super) fn excitation_level(is_voiced: bool) -> f64 {
    if is_voiced {
        chirp_level()
    } else {
        NOISE_SHARE
    }
}

/// The chirp's power at a frequency, in hertz, as a share of its power where the voice's first formants lie, held above
/// a floor: the coloring the chirp gives every voiced frame, which a frame's target spectrum is divided by so that the
/// lattice and the chirp together give the target's shape, not a voice muffled by the chirp's own fall of about 20 dB
/// from 250 Hz to 3.5 kHz. Taken against the chirp's power at 250 Hz, the low formants keep the level they were heard
/// at against the consonants' noise, and only the upper formants are raised. The floor keeps the lattice from being
/// asked for more gain than its fixed-point arithmetic holds where the chirp has next to nothing.
pub(super) fn chirp_power_at(frequency: f64) -> f64 {
    (chirp_power(frequency) / chirp_power(CHIRP_REFERENCE_HZ)).max(CHIRP_FLOOR)
}

/// The chirp's power at a frequency, in hertz: its transform's square, its entries as shares of a full byte.
fn chirp_power(frequency: f64) -> f64 {
    let angle = TAU * frequency / CHIRP_CLOCK;
    let (mut real, mut imaginary) = (0.0, 0.0);
    for (place, entry) in CHIRP.iter().enumerate() {
        let share = f64::from(*entry) / BYTE_FULL;
        real += share * (angle * place as f64).cos();
        imaginary -= share * (angle * place as f64).sin();
    }
    real * real + imaginary * imaginary
}

/// Where the chirp's power is taken as its own level: 250 Hz, among the voice's first formants, near the chirp's peak.
const CHIRP_REFERENCE_HZ: f64 = 250.0;
/// The least of the chirp's power a frame's spectrum is divided by, 20 dB under its power at the reference.
const CHIRP_FLOOR: f64 = 0.01;

/// The chirp's root-mean-square level a sample, spread over the longest period, as a share of a full byte.
fn chirp_level() -> f64 {
    (CHIRP_POWER / LONGEST_CHIP_PERIOD).sqrt()
}

/// The noise's level, as a share of a full byte.
const NOISE_SHARE: f64 = NOISE_LEVEL / BYTE_FULL;

/// The fixed-point lattice's gain as a share of full: the loudest energy times a full byte of excitation, shifted as
/// the chip shifts it, over the 12-bit output's half range.
const FLOAT_GAIN: f64 = LOUDEST_ENERGY * BYTE_FULL * (1 << EXCITATION_SHIFT) as f64
    / (1 << PRODUCT_SHIFT) as f64
    / (OUTPUT_HIGHEST + 1) as f64;

/// The Toy renderer as compiled: what it is built from, the speaker's filter at rest, the host's rate, and the breath
/// noise's scale, which brings the noise to the chirp's level at Buzz's plain 50%, so that Breath at 100% hisses as
/// loud as the voice buzzes and 20% stands 14 dB under it.
pub struct Toy {
    built: ToyBuild,
    speaker: Biquad,
    rate: f64,
    breath_scale: f64,
}

/// What a voice of Toy holds from sample to sample.
#[derive(Clone, Copy, Default)]
pub(crate) struct ToyState {
    line: Option<usize>,
    /// How far into its line the voice reads, in frames, and how far the lattice's clock has run into its next sample.
    position: f64,
    /// How much faster than built the line is read, so that a line longer than its pass fits it; 1 for one that fits.
    squeeze: f64,
    clock_time: f64,
    /// The frame, counted from the line's start, and the step of its interpolation last worked out.
    step: Option<(u64, usize)>,
    moves: SpeechMoves,
    /// Clock samples since the voiced pulse last began, unrounded, so that the pitch is exact.
    since_pulse: f64,
    /// The values the lattice reads now: energy then K1 to K10, as the chip holds them (units of 1/512) or unrounded.
    values: [f64; ORDER + 1],
    withheld: bool,
    lattice: [f64; ORDER + 1],
    noise: u32,
    /// The breath's one-pole, in signed bytes.
    breath: f64,
    /// The staircase's held value and its band-limited corrections owed to the next host sample.
    held: f64,
    next: f64,
    speaker: Biquad,
    /// Whether the voice has said a line before, so that its speaker filter is running.
    is_started: bool,
}

/// What Toy is built from: each line's frames, the rounding, the gauges the Mod Matrix moves, and Glide.
pub(crate) struct ToyBuild {
    pub(crate) lines: Vec<Vec<ToyFrame>>,
    pub(crate) rounding: Rounding,
    pub(crate) gauges: SpeechGauges,
    pub(crate) glide: SpeechGlide,
}

/// The highest the speaker's roll-off stands, as a share of the host's rate.
const HIGHEST_CUTOFF_SHARE: f64 = 0.45;

impl Toy {
    pub(crate) fn new(built: ToyBuild, rate: f64) -> Toy {
        let clock = built.gauges.clock.value();
        let cutoff = (SPEAKER_SHARE * clock).min(rate * HIGHEST_CUTOFF_SHARE);
        let speaker = Biquad::low_pass(cutoff, SPEAKER_QUALITY, rate);
        let breath_scale = chirp_level() / (NOISE_SHARE * BREATH_POWER.sqrt());
        Toy { built, speaker, rate, breath_scale }
    }

    /// Start a voice saying a line from its first frame, read faster where it is longer than the seconds it must fit;
    /// none where there is no line or the line is empty. The noise register, the output's staircase and speaker and the
    /// Mod Matrix's moves go on as they were, so that a line started on a sounding voice starts without a click.
    pub(crate) fn begin(&self, state: &mut ToyState, spoken: Option<SpokenLine>) {
        let frames = spoken.and_then(|spoken| {
            let at = usize::from(spoken.line);
            self.built.lines.get(at).filter(|frames| !frames.is_empty()).map(|frames| (at, frames))
        });
        let line = frames.map(|(at, _)| at);
        let squeeze = match (frames, spoken) {
            (Some((_, frames)), Some(spoken)) if spoken.seconds > 0.0 => {
                let natural = frames.len() as f64 / TOY_FRAMES_A_SECOND;
                (natural / spoken.seconds).max(1.0)
            }
            _ => 1.0,
        };
        let (speaker, moves) = if state.is_started {
            (state.speaker, state.moves)
        } else {
            (self.speaker, SpeechMoves::at_rest(self.rate))
        };
        *state = ToyState {
            line,
            squeeze,
            noise: state.noise | 1,
            held: state.held,
            next: state.next,
            speaker,
            moves,
            is_started: true,
            ..ToyState::default()
        };
    }

    /// Seed a voice's noise register from the voice's own random number, never all zeros, which would stick.
    pub(crate) fn free_run(state: &mut ToyState, random: f64) {
        let full = f64::from((1u32 << NOISE_BITS) - 1);
        state.noise = ((random.abs().min(1.0) * full) as u32) | 1;
    }

    #[inline]
    pub(crate) fn sample(&self, state: &mut ToyState, note: SampledNote) -> OscillatorSample {
        // A line past the list, which a live edit of the sound can leave a sounding voice on, says nothing.
        let Some(frames) = state.line.and_then(|line| self.built.lines.get(line)) else {
            return OscillatorSample::ending((0.0, true));
        };
        let mut value = state.next;
        state.next = 0.0;
        let live = ToyLive::of(self.built.gauges.moved(&mut state.moves, &note));
        let advance = live.lattice_clock / note.rate;
        state.clock_time += advance;
        let mut is_over = false;
        while state.clock_time >= 1.0 {
            state.clock_time -= 1.0;
            let fraction = (state.clock_time / advance).min(1.0);
            let new = match frame_place(frames, state.position) {
                Some(place) => {
                    let consonant = 1.0 + place.target.noisy * (live.moved.consonant_speed - 1.0);
                    state.position += live.frames_a_sample * consonant * state.squeeze;
                    self.clock_sample(state, place, &live)
                }
                None => {
                    is_over = true;
                    0.0
                }
            };
            let jump = new - state.held;
            value += jump * this_sample(fraction);
            state.next += jump * next_sample(fraction);
            state.held = new;
        }
        state.next += state.held;
        let out = state.speaker.process(value);
        OscillatorSample::ending((out, is_over && state.held == 0.0))
    }

    /// One sample of the lattice at its clock.
    fn clock_sample(&self, state: &mut ToyState, place: FramePlace, live: &ToyLive) -> f64 {
        let excitation = self.excitation(state, place, live);
        let FramePlace { previous, target, share, .. } = place;
        match (self.built.rounding, self.built.glide) {
            (Rounding::ToTables, SpeechGlide::Moves) => {
                self.interpolate_steps(state, place);
                fixed_lattice(state, excitation)
            }
            (Rounding::ToTables, SpeechGlide::Steps) => {
                state.values = values_of(&target).map(to_table_units);
                fixed_lattice(state, excitation)
            }
            (Rounding::Unrounded, SpeechGlide::Moves) => {
                state.values = between(&values_of(&previous), &values_of(&target), share);
                float_lattice(state, excitation)
            }
            (Rounding::Unrounded, SpeechGlide::Steps) => {
                state.values = values_of(&target);
                float_lattice(state, excitation)
            }
        }
    }

    /// The voicing played, from 0 (unvoiced) to 1 (voiced): that of the values the lattice reads. At 4-bit Grain with
    /// Glide on, the frame before's until the chip's interpolation lands, since a change of voicing withholds it, so
    /// that a vowel going into a closure is never played as noise at the vowel's energy; at Fine a share moving from one
    /// frame's to the next's with the values; with Glide off, the frame's own.
    fn voicing(&self, place: FramePlace) -> f64 {
        let FramePlace { previous, target, share, .. } = place;
        match (self.built.rounding, self.built.glide) {
            (Rounding::ToTables, SpeechGlide::Moves) => voicing_of(&previous),
            (Rounding::Unrounded, SpeechGlide::Moves) => {
                voicing_of(&previous) + (voicing_of(&target) - voicing_of(&previous)) * share
            }
            (_, SpeechGlide::Steps) => voicing_of(&target),
        }
    }

    /// The chip's interpolation: at a frame's first step its values land on the frame before's, and each later step
    /// moves them toward the frame's by its shift, unless the frame withholds it: a change between voiced and
    /// unvoiced, speech starting from silence, or unvoiced speech going silent.
    /// A step reached past, as a move of Pace or Consonants reads the line faster, is not taken again.
    fn interpolate_steps(&self, state: &mut ToyState, place: FramePlace) {
        let FramePlace { previous, target, share, count } = place;
        let step = ((share * STEPS_A_FRAME as f64) as usize).min(STEPS_A_FRAME - 1);
        if state.step == Some((count, step)) {
            return;
        }
        let is_new_frame = state.step.is_none_or(|(frame, _)| frame != count);
        state.step = Some((count, step));
        let wanted = values_of(&target).map(to_table_units);
        if is_new_frame {
            state.values = values_of(&previous).map(to_table_units);
            state.withheld = previous.is_voiced != target.is_voiced
                || previous.energy == 0.0
                || (target.energy == 0.0 && !previous.is_voiced);
        }
        if step == 0 || state.withheld {
            return;
        }
        let shift = INTERPOLATION_SHIFTS[step];
        for (value, wanted) in state.values.iter_mut().zip(wanted) {
            let now = *value as i64;
            *value = (now + ((wanted as i64 - now) >> shift)) as f64;
        }
    }

    /// The excitation, in signed bytes: the chirp restarted at each exact pitch period, at Buzz's level, with Breath's
    /// noise under it, at the voicing's share from 0 (unvoiced) to 1 (voiced); and the noise alone at the rest. The pitch
    /// is the note's moved by the frame's own, which moves smoothly between frames. A frame's share of noisy consonant is
    /// made louder or softer by a move of Consonants.
    fn excitation(&self, state: &mut ToyState, place: FramePlace, live: &ToyLive) -> f64 {
        let voicing = self.voicing(place);
        let FramePlace { previous, target: frame, share, .. } = place;
        let spoken = previous.pitch + (frame.pitch - previous.pitch) * share;
        let period =
            (live.lattice_clock / frequency_of(live.moved.pitch + spoken)).max(SHORTEST_PERIOD);
        let noise = if clock_noise(&mut state.noise) { NOISE_LEVEL } else { -NOISE_LEVEL };
        state.since_pulse += 1.0;
        if state.since_pulse >= period {
            state.since_pulse -= period;
        }
        let consonant = 1.0 + frame.noisy * (live.moved.consonant_gain - 1.0);
        let chirp = chirp_at(state.since_pulse * CHIRP_CLOCK / live.lattice_clock);
        let pulse = chirp * live.moved.buzz / PLAIN_BUZZ * pulse_scale(period, live.lattice_clock);
        let breath = self.breath(state, noise, state.since_pulse / period);
        let voiced = pulse + breath * live.moved.breath;
        (noise + (voiced - noise) * voicing) * consonant
    }

    /// The breath under a voiced frame's chirp, from the noise register, at a share of the way through the pitch
    /// period: Klatt's noise, falling about 6 dB an octave, and halved in the second half of each period so that it
    /// pulses with the voice (eSpeak NG's `noise = random + 0.75 x previous` and its halving, SPEECH.md 5.4), at the
    /// chirp's level at Breath's full 100%.
    fn breath(&self, state: &mut ToyState, noise: f64, phase: f64) -> f64 {
        state.breath = noise + BREATH_HOLD * state.breath;
        let pulsing = if phase < HALF_PERIOD { 1.0 } else { SECOND_HALF_LEVEL };
        state.breath * pulsing * self.breath_scale
    }
}

/// Toy's sound for one host sample: the gauges as moved, the lattice's clock, Clock moved and run faster or slower by
/// Size's move, which moves the formants, and the line's frames one lattice sample reads, before a noisy consonant's
/// own speed (SPEECH.md 7.7).
struct ToyLive {
    moved: MovedGauges,
    lattice_clock: f64,
    frames_a_sample: f64,
}

impl ToyLive {
    fn of(moved: MovedGauges) -> ToyLive {
        let lattice_clock = moved.clock * OCTAVE.powf(moved.size_move / SEMITONES_AN_OCTAVE);
        let frames_a_second = TOY_FRAMES_A_SECOND * moved.clock_ratio * moved.pace_ratio;
        ToyLive { moved, lattice_clock, frames_a_sample: frames_a_second / lattice_clock }
    }
}

/// How much a chirp is scaled at a pitch period, at a clock, so that every note above the chip's lowest pitch carries
/// the same power, as many short pulses or few long ones: the square root of the period's share of the lowest pitch's.
fn pulse_scale(period: f64, clock: f64) -> f64 {
    let longest = LONGEST_CHIP_PERIOD * clock / CHIRP_CLOCK;
    (period.min(longest) / longest).sqrt()
}

/// Where a clock sample stands in a line: the frame it reads, the frame before it (silence before the first), its
/// share of the way into the frame, and the frames read before it since the line began, the line's loops counted.
#[derive(Clone, Copy)]
struct FramePlace {
    previous: ToyFrame,
    target: ToyFrame,
    share: f64,
    count: u64,
}

/// Which frame a reading position reads, and how far into it; nothing past the line's end, where the line has been said
/// whole, whatever the notes do (SYN-37.16).
fn frame_place(frames: &[ToyFrame], position: f64) -> Option<FramePlace> {
    let count = position.floor() as u64;
    let frame = count as usize;
    let target = *frames.get(frame)?;
    let previous = frame.checked_sub(1).map_or(ToyFrame::default(), |at| frames[at]);
    Some(FramePlace { previous, target, share: position.fract(), count })
}

/// A frame's voicing as a share: 1 voiced, 0 unvoiced.
fn voicing_of(frame: &ToyFrame) -> f64 {
    if frame.is_voiced {
        1.0
    } else {
        0.0
    }
}

/// A frame's energy and coefficients as one list, energy first.
fn values_of(frame: &ToyFrame) -> [f64; ORDER + 1] {
    let mut values = [frame.energy; ORDER + 1];
    values[1..].copy_from_slice(&frame.coefficients);
    values
}

/// A value of a frame in the chip's units: the energy table's, or the coefficients' 1/512.
fn to_table_units(value: f64) -> f64 {
    (value * TABLE_UNIT).round()
}

fn between(from: &[f64; ORDER + 1], to: &[f64; ORDER + 1], share: f64) -> [f64; ORDER + 1] {
    let mut values = *from;
    for (value, wanted) in values.iter_mut().zip(to) {
        *value += (wanted - *value) * share;
    }
    values
}

/// The chirp read between its entries, nothing past its end.
fn chirp_at(position: f64) -> f64 {
    let whole = position.floor() as usize;
    let here = CHIRP.get(whole).copied().unwrap_or(0) as f64;
    let next = CHIRP.get(whole + 1).copied().unwrap_or(0) as f64;
    here + (next - here) * position.fract()
}

/// Clocks the noise register its 20 times, and gives its lowest bit.
fn clock_noise(register: &mut u32) -> bool {
    let mask = (1 << NOISE_BITS) - 1;
    for _ in 0..NOISE_CLOCKS {
        let feedback = NOISE_TAPS.iter().fold(0, |bit, tap| bit ^ (*register >> tap)) & 1;
        *register = ((*register << 1) | feedback) & mask;
    }
    *register & 1 == 1
}

/// A value wrapped to the running values' 14 bits, as the chip's adders wrap.
fn wrapped(value: i64) -> i64 {
    let half = 1i64 << (RUNNING_BITS - 1);
    ((value + half).rem_euclid(1 << RUNNING_BITS)) - half
}

fn product(coefficient: i64, value: i64) -> i64 {
    (coefficient * value) >> PRODUCT_SHIFT
}

/// The chip's lattice in its fixed-point arithmetic: from the excitation down, then the states up; its output clipped
/// to 12 bits, as a share of full. The energy is the energy table's value, the coefficients in 1/512.
fn fixed_lattice(state: &mut ToyState, excitation: f64) -> f64 {
    let energy = (state.values[0] * LOUDEST_ENERGY / TABLE_UNIT).round() as i64;
    let mut running = wrapped(product(energy, (excitation.round() as i64) << EXCITATION_SHIFT));
    let mut states = state.lattice.map(|value| value as i64);
    for stage in (0..ORDER).rev() {
        let coefficient = state.values[stage + 1] as i64;
        running = wrapped(running - product(coefficient, states[stage]));
        states[stage + 1] = wrapped(states[stage] + product(coefficient, running));
    }
    states[0] = running;
    state.lattice = states.map(|value| value as f64);
    running.clamp(OUTPUT_LOWEST, OUTPUT_HIGHEST) as f64 / (OUTPUT_HIGHEST + 1) as f64
}

/// The same lattice in floating point, as Fine plays it, its output as a share of full and held within it.
fn float_lattice(state: &mut ToyState, excitation: f64) -> f64 {
    let mut running = state.values[0] * excitation / BYTE_FULL * FLOAT_GAIN;
    for stage in (0..ORDER).rev() {
        let coefficient = state.values[stage + 1];
        running -= coefficient * state.lattice[stage];
        state.lattice[stage + 1] =
            crate::dsp::flushed(state.lattice[stage] + coefficient * running);
    }
    state.lattice[0] = running;
    running.clamp(-1.0, 1.0)
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;

    use super::*;
    use crate::constants::spec;
    use crate::dsp::testing::{RATE, SECOND};
    use crate::synth::oscillators::{compiled, OscillatorState};
    use crate::synth::testing::part_of;

    const MIDDLE_C: f64 = 60.0;
    /// A bar longer than any line the tests say, in seconds.
    const ROOMY_BAR: f64 = 10.0;
    const FIRST_LINE: Option<SpokenLine> = Some(SpokenLine { line: 0, seconds: ROOMY_BAR });

    /// A second of Toy saying a line among some lines, at a Grain.
    fn said(lines: &[&str], line: Option<SpokenLine>, grain: &str) -> Vec<f64> {
        let toy = (spec::MODE, Data::text(spec::TOY));
        let mut spec = part_of(spec::SPEECH, &[toy, (spec::SPEECH_GRAIN, Data::text(grain))]);
        spec.set(spec::WORDS, Data::List(lines.iter().map(|line| Data::text(line)).collect()));
        let part = compiled(&spec, RATE);
        let mut state = OscillatorState::default();
        part.begin(&mut state, MIDDLE_C, line);
        let (random, began) = (0.5, 0.0);
        part.free_run(&mut state, random, began);
        (0..SECOND)
            .map(|place| {
                let note =
                    SampledNote { seconds: place as f64 / RATE, ..SampledNote::unmoved(MIDDLE_C) };
                part.sample(&mut state, note).left
            })
            .collect()
    }

    fn loudness(samples: &[f64]) -> f64 {
        (samples.iter().map(|value| value * value).sum::<f64>() / samples.len() as f64).sqrt()
    }

    #[test]
    fn a_note_says_its_line_at_either_grain() {
        let (heard, hello) = (0.01, "hello");
        for grain in [spec::FOUR_BIT, spec::FINE] {
            let samples = said(&[hello], FIRST_LINE, grain);
            assert!(samples.iter().all(|value| value.is_finite()), "{grain}");
            assert!(loudness(&samples) > heard, "{grain}: {}", loudness(&samples));
        }
    }

    #[test]
    fn a_note_with_no_line_or_an_empty_one_or_past_the_list_sounds_nothing() {
        let hello = "hello";
        let past_the_list = Some(SpokenLine { line: 1, seconds: ROOMY_BAR });
        for (lines, line) in
            [(&[hello][..], None), (&[""][..], FIRST_LINE), (&[hello][..], past_the_list)]
        {
            assert_eq!(loudness(&said(lines, line, spec::FOUR_BIT)), 0.0, "{lines:?} {line:?}");
        }
    }

    /// The chirp falls about 20 dB from the voice's first formants to its third, which a voiced frame is divided by so
    /// that the upper formants are heard where Klatt's targets put them, rather than muffled.
    #[test]
    fn the_chirps_fall_toward_the_upper_formants_is_made_up_for() {
        let (first_formants, third_formant) = (CHIRP_REFERENCE_HZ, 3000.0);
        assert_eq!(chirp_power_at(first_formants), 1.0);
        let fallen = 0.1;
        assert!(chirp_power_at(third_formant) < fallen, "{}", chirp_power_at(third_formant));
        assert!(chirp_power_at(third_formant) >= CHIRP_FLOOR);
    }

    /// Where a playing last sounds, in seconds.
    fn last_sound_seconds(samples: &[f64]) -> f64 {
        let silent = 1e-4;
        samples.iter().rposition(|value| value.abs() > silent).unwrap_or(0) as f64 / RATE
    }

    #[test]
    fn a_line_longer_than_its_bar_is_said_whole_within_it_and_a_shorter_one_at_its_own_pace() {
        let line = "hello there";
        let natural = last_sound_seconds(&said(&[line], FIRST_LINE, spec::FOUR_BIT));
        let bar = natural / 2.0;
        let squeezed = Some(SpokenLine { line: 0, seconds: bar });
        let fitted = last_sound_seconds(&said(&[line], squeezed, spec::FOUR_BIT));
        // The speaker's roll-off and the lattice ring on for a moment after the last frame.
        let (ringing, most_of_the_bar) = (0.03, 0.8);
        assert!(fitted <= bar + ringing, "said in {fitted:.3} s, the bar lasting {bar:.3} s");
        let said_whole = fitted > bar * most_of_the_bar;
        assert!(said_whole, "said whole, not cut: {fitted:.3} s of {bar:.3} s");
        let roomy = Some(SpokenLine { line: 0, seconds: natural * 2.0 });
        let unsqueezed = last_sound_seconds(&said(&[line], roomy, spec::FOUR_BIT));
        assert_eq!(unsqueezed, natural, "a line that fits its bar keeps its own pace");
    }
}
