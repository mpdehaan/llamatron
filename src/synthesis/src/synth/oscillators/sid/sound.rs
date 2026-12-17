// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The SID chip's oscillator: its triangle, saw, pulse and noise through the chip's own converter, Ring and Sync from a
//! second oscillator, each a switch of its own as on the chip, and its arpeggio.

use llamatron_core::editing::described::HasSettings;

use super::settings::SidOscillators;
use super::{ARPEGGIO, FRAMES_PER_SECOND, INTERVAL, PULSE_WIDTH, RING_ON, SYNC_ON, WAVE};
use crate::dsp::PERCENT;
use crate::synth::oscillators::{
    blep, frequency_of, read, tables, wrapped, CompiledOscillators, OscillatorState, SampledNote,
    SidWave, MOST_STEP, NARROWEST, SID_NOISE_STEPS_PER_CYCLE, TABLE_SIZE, WIDEST,
};

/// Half a cycle, where a ring's sign flips; and a full jump of a wave from -1 to 1, or back.
const HALF_CYCLE: f64 = 0.5;
const FULL_JUMP: f64 = 2.0;

/// The SID's oscillator from its settings, its pulse width a share of a cycle.
pub(crate) fn compiled(settings: &SidOscillators, rate: f64) -> CompiledOscillators {
    let (chip_saw, triangle) = tables::sid_wave_tables(rate);
    CompiledOscillators::Sid {
        wave: settings.get(&WAVE),
        chip_saw,
        triangle,
        noise: tables::sid_noise(),
        pulse_width: settings.get(&PULSE_WIDTH) as f64 / PERCENT,
        ring: settings.get(&RING_ON),
        sync: settings.get(&SYNC_ON),
        interval: settings.get(&INTERVAL) as f64,
        arpeggio: settings
            .own(&ARPEGGIO)
            .unwrap_or_default()
            .into_iter()
            .map(|step| step.map(|step| step as f64))
            .collect(),
    }
}

impl CompiledOscillators {
    pub(crate) fn sid_sample(&self, state: &mut OscillatorState, note: SampledNote) -> f64 {
        let SampledNote { pitch, seconds, moves, rate, .. } = note;
        let CompiledOscillators::Sid {
            wave,
            chip_saw,
            triangle,
            noise,
            pulse_width,
            ring,
            sync,
            interval,
            arpeggio,
        } = self
        else {
            return 0.0;
        };
        let mut base = pitch + moves.pitch;
        if !arpeggio.is_empty() {
            // A blank step is silent for its frame, as an Arp's blank step is for its step.
            let Some(step) = arpeggio[(seconds * FRAMES_PER_SECOND) as usize % arpeggio.len()]
            else {
                return 0.0;
            };
            base += step;
        }
        let frequency = frequency_of(base);
        let width = (*pulse_width + moves.width).clamp(NARROWEST, WIDEST);
        if *sync {
            // A synced wave repeats at its master's period, so the master runs at the note, and the wave heard, reset
            // by it, runs at the note plus the Interval, as the chip's synced oscillator is tuned above its master.
            let heard = SyncedWave {
                wave: *wave,
                width,
                frequency: frequency_of(base + interval + moves.interval),
                master: frequency,
            };
            let synced = sid_synced(state, heard, rate);
            // With Ring on as well, the chip rings the synced wave by its master: the sign flips in the master's
            // second half, whose phase the sync keeps.
            if *ring && state.second_phase >= HALF_CYCLE {
                return -synced;
            }
            return synced;
        }
        let speed = frequency * TABLE_SIZE as f64 / rate;
        let position = state.phases[0];
        state.phases[0] = wrapped(position + speed);
        let band = state.band;
        let mut out = match wave {
            SidWave::Saw => read(&chip_saw[band], position),
            SidWave::Triangle => read(&triangle[band], position),
            SidWave::Noise => {
                noise[(position * SID_NOISE_STEPS_PER_CYCLE / TABLE_SIZE as f64) as usize
                    % noise.len()] as f64
                    + 0.0 * state.phases[1]
            }
            // The chip's pulse is a comparator on its accumulator, never its DAC: a band-limited pulse of its own.
            SidWave::Pulse => blep::pulse(
                position / TABLE_SIZE as f64,
                (speed / TABLE_SIZE as f64).min(MOST_STEP),
                width,
            ),
        };
        if *wave == SidWave::Noise {
            // Noise steps through the register as the cycle turns, so it must count whole cycles, not wrap at one.
            state.phases[1] += speed * SID_NOISE_STEPS_PER_CYCLE / TABLE_SIZE as f64;
            out = noise[state.phases[1] as usize % noise.len()] as f64;
        }
        if *ring {
            state.second_phase =
                (state.second_phase + frequency_of(base + interval + moves.interval) / rate) % 1.0;
            if state.second_phase >= HALF_CYCLE {
                out = -out;
            }
        }
        out
    }
}

/// One sample of the SID's wave hard-synced to its second oscillator: the wave starts its cycle again each time the
/// second's ends, and each jump, its own or the sync's, falling between samples is smoothed by the one-sample-delayed
/// BLEP, a share in this sample and a share in the next, so that a swept sync lead does not alias.
// After the hard sync of Plaits' VariableShapeOscillator (plaits/dsp/oscillator/variable_shape_oscillator.h) and
// stmlib's ThisBlepSample and NextBlepSample (stmlib/dsp/polyblep.h), Emilie Gillet, MIT; the implementation is our own.
/// A SID wave hard-synced to the chip's second oscillator: its kind and pulse width, the frequency it runs at, and its
/// master's, each in cycles a second.
#[derive(Clone, Copy)]
pub(crate) struct SyncedWave {
    pub(crate) wave: SidWave,
    pub(crate) width: f64,
    pub(crate) frequency: f64,
    pub(crate) master: f64,
}

pub(crate) fn sid_synced(state: &mut OscillatorState, synced: SyncedWave, rate: f64) -> f64 {
    let SyncedWave { wave, width, frequency, master } = synced;
    let naive = |place: f64| match wave {
        SidWave::Triangle => blep::naive_triangle(place),
        SidWave::Pulse => {
            if place < width {
                1.0
            } else {
                -1.0
            }
        }
        _ => FULL_JUMP * place - 1.0,
    };
    let step = (frequency / rate).min(MOST_STEP);
    let master_step = (master / rate).min(MOST_STEP);
    let mut this = state.sync_next;
    let mut next = 0.0;
    let mut place = state.sync_phase + step;
    state.second_phase += master_step;
    // A jump of the wave's own: the saw's at the cycle's end, the pulse's at its width and at the cycle's end.
    let own_jump = |from: f64, to: f64, edge: f64, size: f64, this: &mut f64, next: &mut f64| {
        if from < edge && to >= edge {
            let after = (to - edge) / step;
            *this += size * blep::this_sample(after);
            *next += size * blep::next_sample(after);
        }
    };
    if matches!(wave, SidWave::Pulse) {
        own_jump(state.sync_phase, place, width, -FULL_JUMP, &mut this, &mut next);
    }
    if place >= 1.0 {
        place -= 1.0;
        let after = place / step;
        let size = match wave {
            SidWave::Saw | SidWave::Noise => -FULL_JUMP,
            SidWave::Pulse => FULL_JUMP,
            SidWave::Triangle => 0.0,
        };
        this += size * blep::this_sample(after);
        next += size * blep::next_sample(after);
    }
    if state.second_phase >= 1.0 {
        // The master ends its cycle a share of a sample ago: the wave jumps from where it was then back to its start.
        state.second_phase -= 1.0;
        let after = (state.second_phase / master_step).min(1.0);
        let at_reset = (place - after * step).rem_euclid(1.0);
        let size = naive(0.0) - naive(at_reset);
        this += size * blep::this_sample(after);
        next += size * blep::next_sample(after);
        place = after * step;
    }
    state.sync_phase = place;
    next += naive(place);
    state.sync_next = next;
    this
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;

    use crate::constants::spec;
    use crate::dsp::testing::SECOND;
    use crate::synth::oscillators::testing::played;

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
