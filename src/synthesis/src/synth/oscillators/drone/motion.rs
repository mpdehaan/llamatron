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
    use super::*;

    const SEED: u64 = 7;
    const ENVELOPE_SECONDS: f64 = 0.5;
    /// How often the motion is read, in seconds, and how many times.
    const READ_SECONDS: f64 = 0.001;
    const READS: usize = 2_000;
    /// How many settings the motion's ends are tried of, each at its least and its most, and the most pulses a cycle.
    const ENDS: u32 = 5;
    const MOST_PULSES: f64 = 16.0;

    fn run(settings: MotionSettings) -> Vec<MotionValues> {
        let mut state = MotionState::new(SEED);
        (0..READS).map(|_| state.advance(&settings, READ_SECONDS)).collect()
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
                for value in run(settings) {
                    assert!((-1.0..=1.0).contains(&value.sweep), "{ends} {value:?}");
                    assert!((-1.0..=1.0).contains(&value.evolve), "{ends} {value:?}");
                    assert!((0.0..=ACCENT_STRENGTH).contains(&value.pulse), "{ends} {value:?}");
                    assert!((0.0..=1.0).contains(&value.envelope), "{ends} {value:?}");
                }
            }
        }
    }
}
