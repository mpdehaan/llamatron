// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The SID chip's oscillator: its triangle, saw, pulse and noise through the chip's own converter, Ring and Sync from a
//! second oscillator, each a switch of its own as on the chip, and its arpeggio.

use llamatron_core::editing::described::HasSettings;

use super::settings::SidOscillators;
use super::synced::{synced_sample, SyncedWave};
use super::{
    converter, noise, ARPEGGIO, ARPEGGIO_SPEED, FRAME_RATE, INTERVAL, PULSE_WIDTH, RING_ON,
    SYNC_ON, WAVE,
};
use crate::dsp::steps::StepKernel;
use crate::dsp::{HALF, PERCENT};
use crate::synth::oscillators::phases::{Paces, PhaseEdge, Phases};
use crate::synth::oscillators::wave_tables::WaveTables;
use crate::synth::oscillators::{
    blep, frequency_of, CompiledOscillators, OscillatorState, SampledNote, SidWave, MOST_STEP,
    NARROWEST, TABLE_SIZE, WIDEST,
};

/// The SID's oscillator from its settings, its pulse width a share of a cycle.
pub(crate) fn compiled(settings: &SidOscillators, rate: f64) -> CompiledOscillators {
    CompiledOscillators::Sid {
        wave: settings.get(&WAVE),
        chip_saw: WaveTables::shared(converter::saw_cycle(), rate),
        triangle: WaveTables::shared(converter::triangle_cycle(), rate),
        noise_levels: Box::new(converter::noise_levels()),
        steps: StepKernel::shared(),
        pulse_width: settings.get(&PULSE_WIDTH) as f64 / PERCENT,
        ring: settings.get(&RING_ON),
        sync: settings.get(&SYNC_ON),
        interval: settings.get(&INTERVAL) as f64,
        arpeggio: Arpeggio::compiled(settings),
    }
}

/// The arpeggio: its steps in half steps, a blank step silent, and how many of them play in a second.
pub struct Arpeggio {
    steps: Vec<Option<f64>>,
    steps_a_second: f64,
}

impl Arpeggio {
    pub(super) fn compiled(settings: &SidOscillators) -> Arpeggio {
        let steps = settings.own(&ARPEGGIO).unwrap_or_default();
        Arpeggio {
            steps: steps.into_iter().map(|step| step.map(|step| step as f64)).collect(),
            steps_a_second: settings.get(&FRAME_RATE) as f64 / settings.get(&ARPEGGIO_SPEED) as f64,
        }
    }

    /// How far it moves the note some seconds into it, in half steps; none on a blank step, which is silent for its
    /// turn, as an Arp's blank step is for its step.
    #[inline]
    pub(super) fn step(&self, seconds: f64) -> Option<f64> {
        if self.steps.is_empty() {
            return Some(0.0);
        }
        self.steps[(seconds * self.steps_a_second) as usize % self.steps.len()]
    }

    /// Its highest step, or the note where none is higher.
    pub(crate) fn highest(&self) -> f64 {
        self.steps.iter().flatten().copied().fold(0.0, f64::max)
    }

    /// How long one pass of its steps lasts, in seconds; one step's time where it has none.
    pub(super) fn pass_seconds(&self) -> f64 {
        self.steps.len().max(1) as f64 / self.steps_a_second
    }
}

impl CompiledOscillators {
    #[inline]
    pub(crate) fn sid_sample(&self, state: &mut OscillatorState, note: SampledNote) -> f64 {
        let SampledNote { pitch, seconds, moves, rate, .. } = note;
        let CompiledOscillators::Sid { wave, pulse_width, ring, sync, interval, arpeggio, .. } =
            self
        else {
            return 0.0;
        };
        let Some(step) = arpeggio.step(seconds) else {
            return 0.0;
        };
        let base = pitch + moves.pitch + step;
        let step_of = |pitch: f64| (frequency_of(pitch) / rate).min(MOST_STEP);
        let apart = base + interval + moves.interval;
        // A synced wave repeats at the second oscillator's period, so the second runs at the note, and the wave heard,
        // reset by it, runs at the note plus the Interval, as the chip's synced oscillator is tuned above its master.
        let paces = if *sync {
            Paces { own: step_of(apart), second: step_of(base), synced_to: Some(0.0) }
        } else {
            let second = if *ring { step_of(apart) } else { 0.0 };
            Paces { own: step_of(base), second, synced_to: None }
        };
        let width = (*pulse_width + moves.width).clamp(NARROWEST, WIDEST);
        match wave {
            SidWave::Noise => self.sid_noise_sample(state, paces),
            _ if *sync => {
                synced_sample(state, SyncedWave { wave: *wave, width, paces, is_rung: *ring })
            }
            _ => self.sid_wave_sample(state, width, paces),
        }
    }

    /// One sample of the triangle, the saw or the pulse, turned over by the second oscillator where it rings.
    #[inline]
    fn sid_wave_sample(&self, state: &mut OscillatorState, width: f64, paces: Paces) -> f64 {
        let CompiledOscillators::Sid { wave, chip_saw, triangle, ring, .. } = self else {
            return 0.0;
        };
        let band = state.band;
        let level_at = |place: f64| match wave {
            SidWave::Saw => chip_saw.read(band, place * TABLE_SIZE as f64),
            // The chip's pulse is a comparator on its accumulator, never its DAC: a band-limited pulse of its own.
            SidWave::Pulse => blep::pulse(place, paces.own, width),
            SidWave::Triangle | SidWave::Noise => triangle.read(band, place * TABLE_SIZE as f64),
        };
        let phases = Phases { own: state.phases[0], second: state.second_phase };
        state.phases[0] = turned(phases.own + paces.own);
        state.second_phase = turned(phases.second + paces.second);
        if *ring {
            rung(level_at, phases, paces)
        } else {
            level_at(phases.own)
        }
    }

    /// One sample of the noise: its register's level at each moment of it, turned over by the second oscillator where it
    /// rings, each change a band-limited step.
    #[inline]
    fn sid_noise_sample(&self, state: &mut OscillatorState, paces: Paces) -> f64 {
        let CompiledOscillators::Sid { noise_levels, steps, ring, .. } = self else {
            return 0.0;
        };
        // The voice's own phase counts the wait from one shift to the next.
        let paces = Paces {
            own: paces.own * noise::SHIFTS_A_CYCLE,
            synced_to: paces.synced_to.map(|_| noise::CYCLE_START),
            ..paces
        };
        let mut phases = Phases { own: state.phases[0], second: state.second_phase };
        let mut left = 1.0;
        loop {
            let level = noise_levels[state.noise_register.word()];
            let turned = if *ring && phases.turns_over() { -level } else { level };
            state.stepped.jump_to(steps, turned, left);
            match phases.move_to_edge(paces, 1.0, &mut left) {
                Some(PhaseEdge::Own) => state.noise_register.shift(),
                Some(PhaseEdge::Second) => {}
                None => break,
            }
        }
        (state.phases[0], state.second_phase) = (phases.own, phases.second);
        state.stepped.next()
    }
}

/// A phase brought back into its cycle, which it never leaves by a whole one.
#[inline]
fn turned(phase: f64) -> f64 {
    if phase >= 1.0 {
        phase - 1.0
    } else {
        phase
    }
}

/// A wave turned over through the second half of the second oscillator's cycle: at each turn it jumps by twice its
/// height there and its slope turns round, so each takes a step's correction and a corner's, sized by the wave at the
/// turn's own moment between samples.
#[inline]
fn rung(level_at: impl Fn(f64) -> f64, phases: Phases, paces: Paces) -> f64 {
    let sign = if phases.turns_over() { -1.0 } else { 1.0 };
    let mut out = sign * level_at(phases.own);
    for (turn, after) in [(0.0, 1.0), (HALF, -1.0)] {
        let past = (phases.second - turn).rem_euclid(1.0);
        let corner = blep::wide_blamp(past, paces.second, 1.0 / paces.second);
        let step = blep::wide_blep(past, paces.second);
        if corner == 0.0 && step == 0.0 {
            continue;
        }
        let nearest = if past < HALF { past } else { past - 1.0 };
        let samples_past = nearest / paces.second;
        let wave_at = |samples: f64| {
            level_at((phases.own + (samples - samples_past) * paces.own).rem_euclid(1.0))
        };
        // Its slope a sample at the turn, over the half samples either side.
        let slope = wave_at(HALF) - wave_at(-HALF);
        out += after * (wave_at(0.0) * step + 2.0 * slope * corner);
    }
    out
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;

    use crate::constants::spec;
    use crate::dsp::spectrum::{band_decibels, stray_decibels};
    use crate::dsp::testing::SECOND;
    use crate::synth::oscillators::testing::{played, played_keys};

    /// The noise's register shifts sixteen times a cycle of the note, so that its spectrum's first gap stands at sixteen
    /// times the note: at 252 Hz in the third of an octave about 4032 Hz, far under the one an octave lower.
    #[test]
    fn the_noise_follows_the_note_at_sixteen_shifts_a_cycle() {
        let (at_252_hertz, at_4032_hertz, an_octave_lower, gap) = (59.352, 18, 15, 12.0);
        let noise = vec![(spec::TYPE, Data::from(spec::SID)), (spec::WAVE, spec::NOISE.into())];
        let bands = band_decibels(&played(noise, at_252_hertz), SECOND);
        let deep = bands[an_octave_lower] - bands[at_4032_hertz];
        assert!(deep > gap, "{deep:.1} dB");
    }

    #[test]
    fn two_notes_of_noise_start_at_different_places_of_the_register() {
        let a3 = 57.0;
        let noise = vec![(spec::TYPE, Data::from(spec::SID)), (spec::WAVE, spec::NOISE.into())];
        let notes = played_keys(noise, &[a3, a3], 0.0);
        assert_ne!(notes[0], notes[1]);
    }

    /// Ring turns a wave over cleanly: with the second oscillator an octave up, every tone of a high note is one of its
    /// harmonics, and what is not lies far under them.
    #[test]
    fn a_rung_wave_stays_clean_on_a_high_note() {
        let (a5, hertz, octave, quiet) = (81.0, 880, 12, -30.0);
        for wave in [spec::TRIANGLE, spec::SAW, spec::PULSE] {
            let rung = vec![
                (spec::TYPE, Data::from(spec::SID)),
                (spec::WAVE, wave.into()),
                (spec::RING_ON, Data::from(true)),
                (spec::INTERVAL, Data::whole(octave)),
            ];
            let samples: Vec<f32> =
                played(rung, a5).into_iter().map(|sample| sample as f32).collect();
            let stray = stray_decibels(&samples, SECOND, hertz);
            assert!(stray < quiet, "{wave}: {stray:.1} dB");
        }
    }

    /// The triangle rung and synced at once turns its corners cleanly too.
    #[test]
    fn a_triangle_rung_and_synced_stays_clean_on_a_high_note() {
        let (a5, hertz, a_fifth, quiet) = (81.0, 880, 7, -40.0);
        let both = vec![
            (spec::TYPE, Data::from(spec::SID)),
            (spec::WAVE, spec::TRIANGLE.into()),
            (spec::RING_ON, Data::from(true)),
            (spec::SYNC_ON, Data::from(true)),
            (spec::INTERVAL, Data::whole(a_fifth)),
        ];
        let samples: Vec<f32> = played(both, a5).into_iter().map(|sample| sample as f32).collect();
        let stray = stray_decibels(&samples, SECOND, hertz);
        assert!(stray < quiet, "{stray:.1} dB");
    }

    /// A synced SID wave sounds at the note played: its master runs at the note, so that its lowest strong partial is the
    /// note's, whatever the Interval tunes the synced wave to.
    #[test]
    fn a_synced_sid_wave_sounds_at_its_note() {
        let a_fifth = 7;
        let (pitch, hertz) = (57.0, 220usize);
        let pairs = vec![
            (spec::TYPE, Data::from(spec::SID)),
            (spec::WAVE, Data::from(spec::SAW)),
            (spec::SYNC_ON, Data::from(true)),
            (spec::INTERVAL, Data::whole(a_fifth)),
        ];
        let out: Vec<f64> = played(pairs, pitch);
        let mut bins: Vec<rustfft::num_complex::Complex<f64>> =
            out.iter().map(|sample| rustfft::num_complex::Complex::new(*sample, 0.0)).collect();
        rustfft::FftPlanner::new().plan_fft_forward(SECOND).process(&mut bins);
        let (strong_share, half, lowest_read, highest_read, near) = (0.05, 2.0, 20, 2000, 2);
        let strong = strong_share * SECOND as f64 / half;
        let lowest = (lowest_read..highest_read).find(|bin| bins[*bin].norm() > strong);
        assert!(
            lowest.is_some_and(|bin| bin.abs_diff(hertz) <= near),
            "lowest strong partial {lowest:?} Hz"
        );
    }
}
