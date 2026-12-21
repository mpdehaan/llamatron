// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drone's motion, all of it starting with the note: the slow saw at Speed, the pulse locked to it and slid into its own
//! inverse once each saw cycle, and the free-running envelope (`../llamatron_designs/notes/synthesis/DRONE.md`, sections 4 and 5).

use crate::dsp::{HALF, TWICE};

/// The longest a slide takes, as a share of the saw's cycle.
const SLIDE_MOST: f64 = 0.5;

/// The motion's speeds for one sample, from the settings and the Mod Matrix.
#[derive(Clone, Copy, Default)]
pub(super) struct MotionPace {
    /// The saw's cycles a sample, 0 where the motion pauses.
    saw_step: f64,
    pulses: f64,
    /// The slide's share of a crossfade a sample, infinite where it is instant.
    slide_step: f64,
    /// The envelope's cycles a sample, a rise and a fall a cycle.
    envelope_step: f64,
}

/// The motion's settings: the saw's cycle in seconds (none at 0), how many pulses play in it, the slide as a share of
/// its most, and how long the envelope takes to rise and again to fall, in seconds.
#[derive(Clone, Copy)]
pub(super) struct MotionSettings {
    pub(super) saw_seconds: f64,
    pub(super) pulses: f64,
    pub(super) slide: f64,
    pub(super) envelope_seconds: f64,
}

impl MotionPace {
    /// The pace of the motion's settings at a rate.
    pub(super) fn new(settings: MotionSettings, rate: f64) -> MotionPace {
        let MotionSettings { saw_seconds, pulses, slide, envelope_seconds } = settings;
        let saw_step = if saw_seconds > 0.0 { 1.0 / (saw_seconds * rate) } else { 0.0 };
        let slide_cycles = slide * SLIDE_MOST;
        let slide_step = if slide_cycles > 0.0 { saw_step / slide_cycles } else { f64::INFINITY };
        let envelope_step = 1.0 / (TWICE * envelope_seconds * rate);
        MotionPace { saw_step, pulses, slide_step, envelope_step }
    }
}

/// What the motion gives a sample: the saw falling from 1 to -1 over its cycle, the pulse slid, from 0 to 1, and the
/// envelope from 0 to 1.
#[derive(Clone, Copy, Default)]
pub(super) struct MotionValues {
    pub(super) saw: f64,
    pub(super) pulse: f64,
    pub(super) envelope: f64,
}

/// Where the motion stands in a voice, all at its start where a note begins.
#[derive(Clone, Copy, Default)]
pub(super) struct MotionState {
    saw: f64,
    /// Where the slide's crossfade stands, from 0 (the pulse) to 1 (its inverse), and which way it is heading.
    slide: f64,
    is_inverted: bool,
    envelope: f64,
}

impl MotionState {
    /// The motion's values now, then moved on a sample.
    #[inline]
    pub(super) fn advance(&mut self, pace: &MotionPace) -> MotionValues {
        let pulse_phase = (self.saw * pace.pulses).fract();
        let pulse = if pulse_phase < HALF { 1.0 } else { 0.0 };
        let slid = pulse * (1.0 - self.slide) + (1.0 - pulse) * self.slide;
        let envelope = 1.0 - (1.0 - TWICE * self.envelope).abs();
        let values = MotionValues { saw: 1.0 - TWICE * self.saw, pulse: slid, envelope };
        self.saw += pace.saw_step;
        if self.saw >= 1.0 {
            self.saw -= 1.0;
            self.is_inverted = !self.is_inverted;
        }
        let target = if self.is_inverted { 1.0 } else { 0.0 };
        self.slide += (target - self.slide).clamp(-pace.slide_step, pace.slide_step);
        self.envelope = (self.envelope + pace.envelope_step).fract();
        values
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::RATE;

    const SAW_SECONDS: f64 = 1.0;
    const ENVELOPE_SECONDS: f64 = 0.5;
    const PULSES: f64 = 4.0;
    const NEAR: f64 = 0.01;

    /// The pace of a saw of a cycle in seconds, with the tests' pulses and envelope, slid by a share of its most.
    fn pace(saw_seconds: f64, slide: f64) -> MotionPace {
        let settings = MotionSettings {
            saw_seconds,
            pulses: PULSES,
            slide,
            envelope_seconds: ENVELOPE_SECONDS,
        };
        MotionPace::new(settings, RATE)
    }

    fn run(pace: &MotionPace, seconds: f64) -> Vec<MotionValues> {
        let mut state = MotionState::default();
        (0..(seconds * RATE) as usize).map(|_| state.advance(pace)).collect()
    }

    /// The envelope runs free: it rises over its time from the note's start, falls over the same time, and rises again.
    #[test]
    fn the_envelope_rises_and_falls_over_and_over() {
        let (cycles, risen, fallen, risen_again) = (4.0, 1.0, 2.0, 3.0);
        let values = run(&pace(SAW_SECONDS, 0.0), cycles * ENVELOPE_SECONDS);
        let at = |times: f64| values[(times * ENVELOPE_SECONDS * RATE) as usize].envelope;
        assert!(at(0.0) < NEAR);
        assert!((at(risen) - 1.0).abs() < NEAR);
        assert!(at(fallen) < NEAR);
        assert!((at(risen_again) - 1.0).abs() < NEAR);
    }

    /// At no slide the pulse turns into its inverse at once at each saw cycle; with a slide it crossfades between.
    #[test]
    fn the_slide_crossfades_the_pulse_into_its_inverse_each_saw_cycle() {
        let (cycles, samples_on, full_slide) = (2.0, 2, 1.0);
        let values = run(&pace(SAW_SECONDS, 0.0), cycles * SAW_SECONDS);
        let just_after = (SAW_SECONDS * RATE) as usize + samples_on;
        assert_eq!(values[1].pulse, 1.0);
        assert_eq!(values[just_after].pulse, 0.0);
        let values = run(&pace(SAW_SECONDS, full_slide), cycles * SAW_SECONDS);
        let between = values[just_after].pulse;
        assert!(between > 1.0 - NEAR && between < 1.0, "{between}");
    }

    /// A Speed of 0 pauses the saw and the pulse.
    #[test]
    fn a_speed_of_nothing_pauses_the_saw() {
        let paused = pace(0.0, 0.0);
        let values = run(&paused, SAW_SECONDS);
        assert!(values.iter().all(|value| value.saw == 1.0 && value.pulse == 1.0));
    }
}
