// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Multimode filter: a state-variable filter whose damping grows with its peak, as diodes across its damping path make
//! it, so that a loud peak is held round and stays in tune. Its band-pass is solved each step by Newton's method at four
//! times the rate (../llamatron_designs/notes/synthesis/QUALITY_RESEARCH.md, 3.18).

use crate::dsp::cutoff::prewarped;
use crate::dsp::flushed;
use crate::dsp::oversample::StackedHalfbands;
use crate::dsp::response::{integrator_inverse, Response};
use crate::dsp::saturation::{DrivenInput, PushNow};
use crate::dsp::svf::SvfResponse;
use crate::synth::filters::{CutoffAndResonance, FilterInput, FilterMode};

const HALFBANDS: usize = 2;
const LOWEST_Q: f64 = 0.5;
const Q_SPAN: f64 = 19.5;
/// How much the peak's cube adds to the damping.
const PEAK_DAMPING: f64 = 0.06;
const CUBE: f64 = 3.0;
const CLOSE_ENOUGH: f64 = 1e-6;
const MOST_PASSES: usize = 8;

/// What a Multimode is asked for at a sample: its mode, and how hard Drive pushes the sound in, at least 1.
#[derive(Clone, Copy)]
pub(crate) struct CompiledMultimode {
    pub(crate) mode: FilterMode,
    pub(crate) push: PushNow,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct MultimodeState {
    halfbands: StackedHalfbands,
    drive: DrivenInput,
    circuit: MultimodeCircuit,
}

#[derive(Clone, Copy, Debug, Default)]
struct MultimodeCircuit {
    band: f64,
    band_integrator: f64,
    low_integrator: f64,
    gain: f64,
    damping: f64,
}

/// The integrators' gain and the damping of the circuit at a cutoff and a resonance.
#[inline]
fn gain_and_damping(tuned: CutoffAndResonance, rate: f64) -> (f64, f64) {
    let fast = rate * (1usize << HALFBANDS) as f64;
    (prewarped(tuned.held(rate) / fast), 1.0 / (LOWEST_Q + Q_SPAN * tuned.resonance))
}

/// What a mode does to a steady sine of a frequency, so quiet that the peak adds nothing to the damping, what Drive
/// pushes in left out.
pub(crate) fn quiet_response(
    mode: FilterMode,
    tuned: CutoffAndResonance,
    hertz: f64,
    rate: f64,
) -> Response {
    let (gain, damping) = gain_and_damping(tuned, rate);
    let fast = rate * (1usize << HALFBANDS) as f64;
    let SvfResponse { low, band, high } =
        SvfResponse::new(integrator_inverse(hertz, fast) / gain, damping);
    match mode {
        FilterMode::Low => low,
        FilterMode::Band => band * damping,
        FilterMode::High => high,
        FilterMode::Notch => high + low,
    }
}

impl MultimodeState {
    #[inline]
    pub(crate) fn process(
        &mut self,
        settings: CompiledMultimode,
        tuned: CutoffAndResonance,
        sample: FilterInput,
    ) -> f64 {
        (self.circuit.gain, self.circuit.damping) = gain_and_damping(tuned, sample.rate);
        let MultimodeState { halfbands, drive, circuit } = self;
        halfbands.run(HALFBANDS, sample.input, &mut |input| {
            circuit.step(settings.mode, drive.process(input, settings.push))
        })
    }
}

impl MultimodeCircuit {
    #[inline]
    fn step(&mut self, mode: FilterMode, input: f64) -> f64 {
        let gain = self.gain;
        let band = self.solved_band(input);
        let low = self.low_integrator + gain * band;
        let high = (band - self.band_integrator) / gain;
        self.band = flushed(band);
        self.band_integrator = flushed(2.0 * band - self.band_integrator);
        self.low_integrator = flushed(low + gain * band);
        match mode {
            FilterMode::Low => low,
            FilterMode::Band => band * self.damping,
            FilterMode::High => high,
            FilterMode::Notch => high + low,
        }
    }

    /// The band-pass that the integrators' equations settle at: the error rises steadily with it, so there is one.
    #[inline]
    fn solved_band(&self, input: f64) -> f64 {
        let MultimodeCircuit { gain, damping, .. } = *self;
        let fed = self.band_integrator + gain * (input - self.low_integrator);
        let linear = 1.0 + gain * (damping + gain);
        let cubed = gain * PEAK_DAMPING;
        let mut band = self.band;
        for _ in 0..MOST_PASSES {
            let square = band * band;
            let error = band * (linear + cubed * square) - fed;
            let moved = error / (linear + CUBE * cubed * square);
            band -= moved;
            if moved.abs() < CLOSE_ENOUGH {
                break;
            }
        }
        band
    }
}

#[cfg(test)]
mod tests {
    use crate::constants::spec;
    use crate::dsp::testing::{sine, SECOND};
    use crate::synth::filters::testing::{part, TRIED_CUTOFF};
    use crate::synth::filters::{FilterModulation, FilterState};

    /// The state-variable filter's band integrator saturates: at full resonance a loud sine at its cutoff stays within a
    /// few times full scale, while a quiet one still rings up its peak.
    #[test]
    fn a_multimode_peak_is_held_round_when_loud() {
        let multimode = part(spec::MULTIMODE, 1.0);
        let peak = |amplitude: f64| {
            let mut state = FilterState::default();
            (0..SECOND)
                .map(|place| {
                    multimode
                        .process(
                            &mut state,
                            sine(TRIED_CUTOFF, amplitude, place),
                            FilterModulation::default(),
                        )
                        .abs()
                })
                .fold(0.0_f64, f64::max)
        };
        let (quiet, loud, rung_up, held) = (0.01, 1.0, 2.0, 4.0);
        assert!(peak(quiet) / quiet > rung_up, "a quiet sine still rings up");
        assert!(peak(loud) < held, "{}", peak(loud));
    }
}
