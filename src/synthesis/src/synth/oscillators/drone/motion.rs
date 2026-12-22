// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drone's motion, all of it starting with the note and moving on a span of samples at a time: the slow sweep, from a
//! ramp through a smooth rise and fall to a wandering path; the pulses that fall evenly in each of its cycles, loosened
//! by Drift; the free-running envelope; and Evolve's far slower path (`../llamatron_designs/notes/synthesis/DRONE.md`,
//! sections 5 and 6).

use std::f64::consts::{PI, TAU};

use super::settings::DroneAccent;
use crate::dsp::weather::Weather;
use crate::dsp::{GOLDEN_GAMMA, HALF, TWICE};
use crate::synth::oscillators::free_phase;

/// How many of the sweep's cycles Evolve's path takes to head a new way.
const EVOLVE_CYCLES: f64 = 8.0;
/// How far full Drift sets a pulse early or late at most, as a share of the time between two.
const MOST_LATE: f64 = 0.25;
/// The softest a pulse's own height comes out, the loudest being 1, and how much stronger Accent makes a pulse.
const LEAST_HEIGHT: f64 = 0.5;
const ACCENT_STRENGTH: f64 = 1.5;
/// How long a pulse lasts at no Swell, in seconds, and the share of it that rises there; at full Swell a pulse fills
/// the time to the next, half of it rising.
const TICK_SECONDS: f64 = 0.03;
const TICK_RISE: f64 = 0.1;
/// How far full Drift makes one loop of the envelope longer or shorter than set, as a share of it, and how much lower
/// than full it makes one rise, at the most.
const MOST_LOOP_STRAY: f64 = 0.5;
const MOST_PEAK_STRAY: f64 = 0.5;
/// The least share of an envelope's loop that rises or falls, so that neither jumps: 12 ms of the shortest loop.
const LEAST_EDGE: f64 = 0.02;
/// What sets the motion's draws apart from the same note's drift.
const MOTION_SEED: u64 = 0x4D4F_5449_4F4E;

/// What sets the motion's draws apart from one another, each a note's seed turned by its place.
#[derive(Clone, Copy)]
enum MotionDraw {
    SweepPath,
    EvolvePath,
    PulseTime,
    PulseHeight,
    LoopLength,
    LoopPeak,
}

/// The motion's settings: the sweep's cycle in seconds (none at 0) and its Shape, how many pulses fall in a cycle,
/// their Swell and which of them Accent makes stronger, how long half of the envelope's loop lasts in seconds and the
/// share of it that rises, and Drift, each share from 0 to 1.
#[derive(Clone, Copy)]
pub(super) struct MotionSettings {
    pub(super) sweep_seconds: f64,
    pub(super) sweep_shape: f64,
    pub(super) pulses: f64,
    pub(super) swell: f64,
    pub(super) accent: DroneAccent,
    pub(super) envelope_seconds: f64,
    pub(super) envelope_lean: f64,
    pub(super) drift: f64,
}

impl MotionSettings {
    /// The sweep's cycles a second, none where it is paused.
    fn cycles_a_second(&self) -> f64 {
        if self.sweep_seconds > 0.0 {
            1.0 / self.sweep_seconds
        } else {
            0.0
        }
    }

    /// How much of the time to the next pulse one lasts, that time counted in pulses: a tick's share of it at no Swell
    /// and the whole of it at full.
    fn pulse_length(&self, gap: f64) -> f64 {
        let tick = TICK_SECONDS * self.cycles_a_second() * self.pulses / gap;
        tick.min(1.0).powf(1.0 - self.swell)
    }
}

/// What the motion gives a span: the sweep and Evolve's path from -1 to 1, the pulse from 0 up to its height, and the
/// envelope from 0 to 1.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct MotionValues {
    pub(super) sweep: f64,
    pub(super) evolve: f64,
    pub(super) pulse: f64,
    pub(super) envelope: f64,
}

/// The pulse sounding: its number, counted from the note's first; how many pulses fell in a cycle when it was placed
/// among them; and how much of its own length has passed, from 0 to 1, which goes on from where it stands whatever Speed
/// becomes.
#[derive(Clone, Copy, Debug, Default)]
struct SoundingPulse {
    number: usize,
    pulses: f64,
    passed: f64,
}

/// Where the motion stands among the pulses: the number of the one whose turn it is, how much of the time from it to the
/// next has passed, from 0 to 1, and that time, counted in pulses.
#[derive(Clone, Copy, Debug)]
struct PulsePlace {
    number: usize,
    along: f64,
    gap: f64,
}

/// Where the motion stands in a voice, all at its start where a note begins: the sweep's cycles so far, the pulse
/// sounding, the envelope's loops so far and how far into one it is, and the seed of the note's own draws.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct MotionState {
    cycles: f64,
    pulse: SoundingPulse,
    loops: usize,
    envelope: f64,
    seed: u64,
}

impl MotionState {
    /// A note's motion at its start, its draws seeded by the note's own seed.
    pub(super) fn new(note: u64) -> MotionState {
        MotionState { seed: note ^ MOTION_SEED, ..MotionState::default() }
    }

    /// The motion's values now, then moved on by a span of seconds.
    pub(super) fn advance(&mut self, settings: &MotionSettings, seconds: f64) -> MotionValues {
        let cycles = seconds * settings.cycles_a_second();
        // Paused, the pulse stands where it is.
        let place = (cycles > 0.0).then(|| self.pulse_place(settings));
        if let Some(place) = &place {
            self.place_pulse(settings, place);
        }
        let values = MotionValues {
            sweep: self.sweep(settings.sweep_shape),
            evolve: self.path(MotionDraw::EvolvePath, self.cycles / EVOLVE_CYCLES),
            pulse: self.pulse_height(self.pulse.number, settings.accent)
                * swelled(self.pulse.passed, settings.swell),
            envelope: self.envelope(settings),
        };
        if let Some(place) = &place {
            self.move_pulse(settings, place, cycles * settings.pulses);
        }
        self.cycles += cycles;
        let length = 1.0
            + settings.drift
                * MOST_LOOP_STRAY
                * signed(self.draw(MotionDraw::LoopLength, self.loops));
        self.envelope += seconds / (TWICE * settings.envelope_seconds * length);
        if self.envelope >= 1.0 {
            self.envelope = self.envelope.fract();
            self.loops += 1;
        }
        values
    }

    /// The sweep at a Shape: a ramp from 1 falling to -1 over its cycle at none, a smooth fall and rise at half, and at
    /// full a path that heads a new way about once a cycle, each faded into the next.
    fn sweep(&self, shape: f64) -> f64 {
        let phase = self.cycles.fract();
        let smooth = (TAU * phase).cos();
        if shape < HALF {
            let ramp = 1.0 - TWICE * phase;
            return faded(ramp, smooth, TWICE * shape);
        }
        faded(smooth, self.path(MotionDraw::SweepPath, self.cycles), TWICE * shape - 1.0)
    }

    /// Where the sweep's cycles stand among the pulses.
    fn pulse_place(&self, settings: &MotionSettings) -> PulsePlace {
        let place = self.cycles * settings.pulses;
        let start = |number: usize| self.pulse_start(number, settings.drift);
        let whole = place as usize;
        // Drift moves a pulse by under half the time between two, so that the one sounding is within one of its place.
        let started = |number: &usize| start(*number) <= place;
        let number = (whole.saturating_sub(1)..=whole + 1).rev().find(started).unwrap_or(0);
        let gap = start(number + 1) - start(number);
        PulsePlace { number, along: (place - start(number)) / gap, gap }
    }

    /// Start the pulse whose turn it is, where the one sounding is another, or was placed among more or fewer.
    fn place_pulse(&mut self, settings: &MotionSettings, place: &PulsePlace) {
        let SoundingPulse { number, pulses, .. } = self.pulse;
        if number != place.number || pulses != settings.pulses {
            let passed = (place.along / settings.pulse_length(place.gap)).min(1.0);
            self.pulse = SoundingPulse { number: place.number, pulses: settings.pulses, passed };
        }
    }

    /// Move the pulse sounding on by a span counted in pulses, over its length as it now is, and fast enough to end by
    /// the next one's start.
    fn move_pulse(&mut self, settings: &MotionSettings, place: &PulsePlace, span: f64) {
        let left = (1.0 - self.pulse.passed) / (1.0 - place.along);
        let pace = left.max(1.0 / settings.pulse_length(place.gap));
        self.pulse.passed = (self.pulse.passed + pace * span / place.gap).min(1.0);
    }

    /// When a pulse starts, counted in pulses from the note's start: the first with the note, and the rest evenly, each
    /// moved early or late by Drift.
    fn pulse_start(&self, number: usize, drift: f64) -> f64 {
        if number == 0 {
            return 0.0;
        }
        number as f64 + drift * MOST_LATE * signed(self.draw(MotionDraw::PulseTime, number))
    }

    /// A pulse's own height, and stronger where Accent falls on it, the note's first among them.
    fn pulse_height(&self, number: usize, accent: DroneAccent) -> f64 {
        let own = faded(LEAST_HEIGHT, 1.0, self.draw(MotionDraw::PulseHeight, number));
        if accent.falls_on(number) {
            own * ACCENT_STRENGTH
        } else {
            own
        }
    }

    /// The envelope now: from 0 up to its loop's own peak over the share of the loop Lean gives, and down to 0 again.
    fn envelope(&self, settings: &MotionSettings) -> f64 {
        let rise = settings.envelope_lean.clamp(LEAST_EDGE, 1.0 - LEAST_EDGE);
        let peak =
            1.0 - settings.drift * MOST_PEAK_STRAY * self.draw(MotionDraw::LoopPeak, self.loops);
        if self.envelope < rise {
            peak * self.envelope / rise
        } else {
            peak * (1.0 - self.envelope) / (1.0 - rise)
        }
    }

    /// The seed of one kind of the note's draws.
    fn seed_of(&self, draw: MotionDraw) -> u64 {
        self.seed.wrapping_add((draw as u64 + 1).wrapping_mul(GOLDEN_GAMMA))
    }

    /// A draw from 0 to 1 of a pulse's or a loop's own, by its number.
    fn draw(&self, draw: MotionDraw, number: usize) -> f64 {
        free_phase(f64::from_bits(self.seed_of(draw)), number)
    }

    /// A path of the note's own at a place, from -1 to 1.
    fn path(&self, draw: MotionDraw, place: f64) -> f64 {
        Weather::new(self.seed_of(draw)).path(place)
    }
}

/// A draw from 0 to 1 as one from -1 to 1.
fn signed(draw: f64) -> f64 {
    TWICE * draw - 1.0
}

/// From one value to another, a share of the way.
fn faded(from: f64, to: f64, share: f64) -> f64 {
    from + (to - from) * share
}

/// A smooth rise from 0 to 1 along half a cosine.
fn eased(along: f64) -> f64 {
    HALF - HALF * (PI * along).cos()
}

/// A pulse's level from 0 to 1 with a share of its length passed, more of which rises the more it swells.
fn swelled(passed: f64, swell: f64) -> f64 {
    let rise = faded(TICK_RISE, HALF, swell);
    if passed < rise {
        eased(passed / rise)
    } else {
        1.0 - eased((passed - rise) / (1.0 - rise))
    }
}

#[cfg(test)]
mod tests {
    use llamatron_math::constants::units::PAIR;

    use super::*;

    const SEED: u64 = 7;
    const SWEEP_SECONDS: f64 = 2.0;
    const ENVELOPE_SECONDS: f64 = 0.5;
    const PULSES: f64 = 4.0;
    /// How often the motion is read, in seconds, and how near two readings of one moment lie.
    const READ_SECONDS: f64 = 0.001;
    const NEAR: f64 = 0.02;
    /// How many of the sweep's cycles the pulses are counted over.
    const CYCLES: f64 = 4.0;
    /// How many settings the motion's ends are tried of, each at its least and its most, and the most pulses a cycle.
    const ENDS: u32 = 5;
    const MOST_PULSES: f64 = 16.0;

    /// The tests' motion: a ramp, four even pulses at half Swell with no accent, an even envelope, and no drift.
    fn even() -> MotionSettings {
        MotionSettings {
            sweep_seconds: SWEEP_SECONDS,
            sweep_shape: 0.0,
            pulses: PULSES,
            swell: HALF,
            accent: DroneAccent::None,
            envelope_seconds: ENVELOPE_SECONDS,
            envelope_lean: HALF,
            drift: 0.0,
        }
    }

    fn run(settings: MotionSettings, seconds: f64) -> Vec<MotionValues> {
        let mut state = MotionState::new(SEED);
        let reads = (seconds / READ_SECONDS).round() as usize;
        (0..reads).map(|_| state.advance(&settings, READ_SECONDS)).collect()
    }

    /// When each pulse starts, in seconds, and how high it comes.
    fn pulses(values: &[MotionValues]) -> Vec<(f64, f64)> {
        let mut found: Vec<(f64, f64)> = Vec::new();
        let mut last = 0.0;
        for (read, value) in values.iter().enumerate() {
            if last == 0.0 && value.pulse > 0.0 {
                found.push((read as f64 * READ_SECONDS, 0.0));
            }
            if let Some((_, height)) = found.last_mut() {
                *height = height.max(value.pulse);
            }
            last = value.pulse;
        }
        found
    }

    /// The sweep at no Shape falls in a line and jumps back each cycle, at half it falls and rises smoothly, and at full
    /// it wanders: it never jumps, and no cycle is the last one's again.
    #[test]
    fn the_sweep_morphs_from_a_ramp_through_a_smooth_fall_and_rise_to_a_wandering_path() {
        let cycle = (SWEEP_SECONDS / READ_SECONDS) as usize;
        let (jump, step, cycles) = (1.9, 0.01, 6);
        let swept = |sweep_shape: f64| -> Vec<f64> {
            let settings = MotionSettings { sweep_shape, ..even() };
            let values = run(settings, cycles as f64 * SWEEP_SECONDS);
            values.iter().map(|value| value.sweep).collect()
        };
        let largest_step = |values: &[f64]| {
            values.windows(PAIR).map(|pair| (pair[1] - pair[0]).abs()).fold(0.0, f64::max)
        };
        let (ramp, smooth, wandering) = (swept(0.0), swept(HALF), swept(1.0));
        assert!(largest_step(&ramp) > jump);
        assert!((ramp[cycle / 2]).abs() < NEAR);
        assert!(largest_step(&smooth) < step && largest_step(&wandering) < step);
        assert!((smooth[cycle / 2] + 1.0).abs() < NEAR);
        assert!((smooth[cycle - 1] - 1.0).abs() < NEAR);
        for second in 1..cycles {
            let apart = (0..cycle)
                .map(|at| (wandering[at] - wandering[second * cycle + at]).abs())
                .fold(0.0, f64::max);
            assert!(apart > NEAR, "cycle {second} is the first again");
        }
    }

    /// At no Drift the pulses fall evenly, as many a cycle as asked, each at a height of its own; Drift moves each a
    /// little early or late and drops none.
    #[test]
    fn the_pulses_fall_evenly_and_drift_loosens_them() {
        let (cycles, gap) = (CYCLES, SWEEP_SECONDS / PULSES);
        let whole = (cycles * PULSES) as usize;
        let found = pulses(&run(even(), cycles * SWEEP_SECONDS));
        assert_eq!(found.len(), whole);
        for (number, (start, _)) in found.iter().enumerate() {
            assert!((start - number as f64 * gap).abs() < NEAR, "{number}: {start}");
        }
        let heights: Vec<f64> = found.iter().map(|(_, height)| *height).collect();
        let highest = heights.iter().copied().fold(0.0, f64::max);
        let lowest = heights.iter().copied().fold(1.0, f64::min);
        assert!(highest <= 1.0 && lowest >= LEAST_HEIGHT - NEAR && highest - lowest > NEAR);
        let loose = pulses(&run(MotionSettings { drift: 1.0, ..even() }, cycles * SWEEP_SECONDS));
        assert!(loose.len().abs_diff(whole) <= 1, "{}", loose.len());
        let strays: Vec<f64> = loose
            .iter()
            .enumerate()
            .map(|(number, (start, _))| (start - number as f64 * gap).abs() / gap)
            .collect();
        let furthest = strays.iter().copied().fold(0.0, f64::max);
        assert!(furthest > MOST_LATE / 2.0 && furthest < MOST_LATE + NEAR, "{strays:?}");
    }

    /// Accent makes every second, third or fourth pulse stronger than it is without, and leaves the rest.
    #[test]
    fn accent_makes_every_second_third_or_fourth_pulse_stronger() {
        let seconds = CYCLES * SWEEP_SECONDS;
        let plain = pulses(&run(even(), seconds));
        let accents = [(DroneAccent::Second, 2), (DroneAccent::Third, 3), (DroneAccent::Fourth, 4)];
        for (accent, every) in accents {
            let accented = pulses(&run(MotionSettings { accent, ..even() }, seconds));
            for (number, ((_, own), (_, heard))) in plain.iter().zip(&accented).enumerate() {
                let strength = if number % every == 0 { ACCENT_STRENGTH } else { 1.0 };
                assert!((heard - own * strength).abs() < NEAR, "{accent:?} {number}");
            }
        }
    }

    /// At no Swell each pulse is over within a tick, and at full it sounds until the next.
    #[test]
    fn swell_lengthens_a_pulse_from_a_tick_to_the_whole_time_to_the_next() {
        let sounding = |swell: f64| {
            let values = run(MotionSettings { swell, ..even() }, SWEEP_SECONDS);
            values.iter().filter(|value| value.pulse > 0.0).count() as f64 * READ_SECONDS
        };
        assert!((sounding(0.0) - PULSES * TICK_SECONDS).abs() < NEAR);
        assert!((sounding(1.0) - SWEEP_SECONDS).abs() < NEAR);
    }

    /// The envelope loops over twice its time, rising over the share Lean gives, whatever plays; with Drift each loop
    /// has a length and a peak of its own.
    #[test]
    fn the_envelope_loops_and_drift_varies_its_loops() {
        let (loops, lean) = (6, 0.2);
        let seconds = loops as f64 * TWICE * ENVELOPE_SECONDS;
        let peaks = |drift: f64| -> Vec<(f64, f64)> {
            let settings = MotionSettings { envelope_lean: lean, drift, ..even() };
            let values: Vec<f64> =
                run(settings, seconds).iter().map(|value| value.envelope).collect();
            let is_peak =
                |at: &usize| values[*at] > values[at - 1] && values[*at] >= values[at + 1];
            (1..values.len() - 1)
                .filter(is_peak)
                .map(|at| (at as f64 * READ_SECONDS, values[at]))
                .collect()
        };
        let even_loops = peaks(0.0);
        assert_eq!(even_loops.len(), loops);
        for (number, (at, peak)) in even_loops.iter().enumerate() {
            let expected = (number as f64 + lean) * TWICE * ENVELOPE_SECONDS;
            assert!((at - expected).abs() < NEAR && (peak - 1.0).abs() < NEAR, "{at} {peak}");
        }
        let varied = peaks(1.0);
        let gaps: Vec<f64> = varied.windows(PAIR).map(|pair| pair[1].0 - pair[0].0).collect();
        assert!(
            gaps.windows(PAIR).all(|pair| (pair[0] - pair[1]).abs() > READ_SECONDS),
            "{gaps:?}"
        );
        assert!(varied.iter().any(|(_, peak)| *peak < 1.0 - NEAR), "{varied:?}");
    }

    /// Speed set to 0 in the middle of a pulse pauses the pulse where it stands, at every Swell and with full Drift; set
    /// back, the pulse goes on from there to its end, and set to another Speed, it goes on from there at that one's.
    #[test]
    fn a_speed_of_nothing_pauses_a_pulse_where_it_stands_and_it_goes_on_from_there() {
        let (into_the_pulse, paused_seconds, other_seconds) = (0.012, 3.0, 0.5);
        let read = |state: &mut MotionState, settings: &MotionSettings, seconds: f64| -> Vec<f64> {
            let reads = (seconds / READ_SECONDS).round() as usize;
            (0..reads).map(|_| state.advance(settings, READ_SECONDS).pulse).collect()
        };
        for drift in [0.0, 1.0] {
            for swell in [0.0, HALF, 1.0] {
                let going = MotionSettings { drift, swell, ..even() };
                let mut state = MotionState::new(SEED);
                read(&mut state, &going, into_the_pulse);
                let (mut unpaused, mut quicker) = (state, state);
                let stands = read(&mut unpaused, &going, SWEEP_SECONDS);
                let paused = MotionSettings { sweep_seconds: 0.0, ..going };
                let still = read(&mut state, &paused, paused_seconds);
                assert!(stands[0] > 0.0 && still.iter().all(|pulse| *pulse == stands[0]));
                let at_another = MotionSettings { sweep_seconds: other_seconds, ..going };
                read(&mut quicker, &paused, paused_seconds);
                let on = read(&mut quicker, &at_another, other_seconds);
                assert_eq!(on[0], stands[0], "drift {drift}, swell {swell}");
                assert_eq!(read(&mut state, &going, SWEEP_SECONDS), stands, "{drift} {swell}");
            }
        }
    }

    /// A Speed of 0 pauses the sweep, the pulses and Evolve's path, whatever Drift does to them; the envelope goes on.
    #[test]
    fn a_speed_of_nothing_pauses_all_but_the_envelope() {
        for (drift, swell) in [(0.0, HALF), (1.0, 0.0), (1.0, HALF), (1.0, 1.0)] {
            let paused = MotionSettings { sweep_seconds: 0.0, drift, swell, ..even() };
            let values = run(paused, SWEEP_SECONDS);
            let first = values[0];
            assert!(values.iter().all(|value| value.sweep == first.sweep && value.pulse == 0.0));
            assert!(values.iter().all(|value| value.evolve == first.evolve));
            assert!(values.iter().any(|value| value.envelope > HALF));
        }
    }

    /// Every value stays in its range and moves on, at the ends of every setting.
    #[test]
    fn the_motion_stays_in_range_at_the_ends_of_its_settings() {
        let (shortest, longest) = (0.1, 600.0);
        for sweep_seconds in [0.0, shortest, longest] {
            for ends in 0..1_u32 << ENDS {
                let [sweep_shape, pulses, swell, envelope_lean, drift] =
                    std::array::from_fn(|bit| f64::from(ends >> bit & 1));
                let settings = MotionSettings {
                    sweep_seconds,
                    sweep_shape,
                    pulses: faded(1.0, MOST_PULSES, pulses),
                    swell,
                    accent: DroneAccent::Second,
                    envelope_seconds: ENVELOPE_SECONDS,
                    envelope_lean,
                    drift,
                };
                for value in run(settings, SWEEP_SECONDS) {
                    assert!((-1.0..=1.0).contains(&value.sweep), "{ends} {value:?}");
                    assert!((-1.0..=1.0).contains(&value.evolve), "{ends} {value:?}");
                    assert!((0.0..=ACCENT_STRENGTH).contains(&value.pulse), "{ends} {value:?}");
                    assert!((0.0..=1.0).contains(&value.envelope), "{ends} {value:?}");
                }
            }
        }
    }
}
