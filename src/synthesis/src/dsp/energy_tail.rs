// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How long the energy of a click takes to fall 60 dB in a reverb made of all-passes and delays. The energies of the
//! echoes are added up, not their waves, as the sum of many echoes in no step with one another comes to, so that a tail
//! shorter than a few trips round the reverb is followed echo by echo.

/// How many steps the shortest all-pass of a reverb's loops takes, how many trips round them a tail is followed for,
/// and the energy that is 60 dB under another.
const STEPS_AN_ALLPASS: usize = 4;
const FOLLOWED_TRIPS: f64 = 3.0;
const FALLEN_ENERGY: f64 = 1e-6;

/// The steps that a reverb's energy is followed in, each a number of samples at a rate.
#[derive(Clone, Copy)]
pub(crate) struct EnergySteps {
    samples: usize,
    rate: f64,
}

impl EnergySteps {
    /// Steps short enough for the shortest all-pass of a reverb's loops, in samples at a rate.
    pub(crate) fn new(shortest_allpass: usize, rate: f64) -> EnergySteps {
        EnergySteps { samples: (shortest_allpass / STEPS_AN_ALLPASS).max(1), rate }
    }

    /// How many steps a number of samples takes, one at least.
    pub(crate) fn count(self, samples: usize) -> usize {
        (samples as f64 / self.samples as f64).round().max(1.0) as usize
    }

    /// When the energy heard after a click has fallen 60 dB under its loudest, in seconds: followed for the first few
    /// of the longest trips round the reverb, by what is heard at each step for the energy that enters at it, and from
    /// there, where more is left, falling as a steady sine does.
    pub(crate) fn fallen_seconds(
        self,
        trip_samples: usize,
        steady_seconds: f64,
        mut next_heard: impl FnMut(f64) -> f64,
    ) -> f64 {
        let count = (FOLLOWED_TRIPS * trip_samples as f64 / self.samples as f64) as usize;
        let click = |step: usize| if step == 0 { 1.0 } else { 0.0 };
        let heard: Vec<f64> = (0..count).map(|step| next_heard(click(step))).collect();
        let quiet = heard.iter().copied().fold(0.0, f64::max) * FALLEN_ENERGY;
        let Some(last) = heard.iter().rposition(|energy| *energy > quiet) else { return 0.0 };
        let ended = (last * self.samples) as f64 / self.rate;
        if last + 1 < heard.len() {
            return ended;
        }
        ended + steady_seconds * (heard[last] / quiet).log10() / -FALLEN_ENERGY.log10()
    }
}

/// The energies in a delay, one a step.
pub(crate) struct EnergyDelay {
    taken: Vec<f64>,
    length: usize,
}

impl EnergyDelay {
    /// A silent delay of a number of steps.
    pub(crate) fn new(length: usize) -> EnergyDelay {
        EnergyDelay { taken: Vec::new(), length }
    }

    /// What went in a number of steps before the one that goes in next.
    pub(crate) fn ago(&self, steps: usize) -> f64 {
        self.taken.len().checked_sub(steps).map_or(0.0, |place| self.taken[place])
    }

    /// What comes out at the step that goes in next.
    pub(crate) fn end(&self) -> f64 {
        self.ago(self.length)
    }

    pub(crate) fn push(&mut self, energy: f64) {
        self.taken.push(energy);
    }
}

/// The energies in an all-pass, which passes a share of each at once and the rest as its ring.
pub(crate) struct EnergyAllpass {
    delay: EnergyDelay,
    passed: f64,
}

impl EnergyAllpass {
    /// A silent all-pass of a number of steps and a coefficient.
    pub(crate) fn new(length: usize, coefficient: f64) -> EnergyAllpass {
        EnergyAllpass { delay: EnergyDelay::new(length), passed: coefficient * coefficient }
    }

    /// A step's energy through it.
    pub(crate) fn process(&mut self, energy: f64) -> f64 {
        let (ringing, passed) = (self.delay.end(), self.passed);
        self.delay.push((1.0 - passed) * energy + passed * ringing);
        (1.0 - passed) * ringing + passed * energy
    }
}

/// A line of a network: its all-pass, its delay, the steps into it that it is heard at, and the share of the energy
/// that comes back from its end.
pub(crate) struct EnergyLine {
    pub(crate) allpass: EnergyAllpass,
    pub(crate) delay: EnergyDelay,
    pub(crate) heard_at: Vec<usize>,
    pub(crate) returned: f64,
}

/// A network of lines, what comes back from all of them shared alike among them.
pub(crate) struct EnergyNetwork {
    pub(crate) lines: Vec<EnergyLine>,
}

impl EnergyNetwork {
    /// The energy heard at a step, some energy fed to each line by its place.
    pub(crate) fn next_heard(&mut self, fed: impl Fn(usize) -> f64) -> f64 {
        let back: f64 = self.lines.iter().map(|line| line.delay.end() * line.returned).sum();
        let share = back / self.lines.len().max(1) as f64;
        let mut heard = 0.0;
        for (place, line) in self.lines.iter_mut().enumerate() {
            heard += line.heard_at.iter().map(|steps| line.delay.ago(*steps)).sum::<f64>();
            let spread = line.allpass.process(share + fed(place));
            line.delay.push(spread);
        }
        heard
    }
}
