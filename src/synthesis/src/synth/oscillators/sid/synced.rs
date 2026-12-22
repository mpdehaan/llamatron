// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A SID wave hard-synced to the chip's second oscillator, and rung by it where Ring is on as well: it starts its cycle
//! again each time the second's ends, and every jump and every corner, its own, the sync's or the ring's, is smoothed at
//! its own moment between samples, a share in this sample and a share in the next.
//!
//! After the hard sync of Plaits' VariableShapeOscillator (plaits/dsp/oscillator/variable_shape_oscillator.h) and
//! stmlib's ThisBlepSample and NextBlepSample (stmlib/dsp/polyblep.h), Emilie Gillet, MIT; the implementation is our own.

use crate::dsp::HALF;
use crate::synth::oscillators::phases::{Paces, Phases};
use crate::synth::oscillators::{blep, OscillatorState, SidWave};

/// A synced wave: which, its pulse's width, how far it and the second oscillator move a sample, and whether the second
/// rings it too.
#[derive(Clone, Copy)]
pub(crate) struct SyncedWave {
    pub(crate) wave: SidWave,
    pub(crate) width: f64,
    pub(crate) paces: Paces,
    pub(crate) is_rung: bool,
}

/// A straight segment of a wave: the level its line has at the cycle's start, its slope a cycle, and the phase it ends at.
#[derive(Clone, Copy)]
struct WaveSegment {
    level: f64,
    slope: f64,
    end: f64,
}

impl WaveSegment {
    #[inline]
    fn at(self, place: f64) -> f64 {
        self.level + self.slope * place
    }
}

impl SyncedWave {
    /// The segment of the wave its phases stand on, turned over where the ring turns it.
    #[inline]
    fn segment(self, phases: Phases) -> WaveSegment {
        let place = phases.own;
        let segment = match self.wave {
            SidWave::Pulse if place < self.width => {
                WaveSegment { level: 1.0, slope: 0.0, end: self.width }
            }
            SidWave::Pulse => WaveSegment { level: -1.0, slope: 0.0, end: 1.0 },
            SidWave::Triangle if place < HALF => {
                WaveSegment { level: -1.0, slope: blep::TRIANGLE_SLOPE, end: HALF }
            }
            SidWave::Triangle => WaveSegment {
                level: blep::TRIANGLE_SLOPE - 1.0,
                slope: -blep::TRIANGLE_SLOPE,
                end: 1.0,
            },
            SidWave::Saw | SidWave::Noise => {
                WaveSegment { level: -1.0, slope: blep::JUMP, end: 1.0 }
            }
        };
        if self.is_rung && phases.turns_over() {
            WaveSegment { level: -segment.level, slope: -segment.slope, ..segment }
        } else {
            segment
        }
    }
}

/// One sample of a synced wave, one sample late.
#[inline]
pub(crate) fn synced_sample(state: &mut OscillatorState, synced: SyncedWave) -> f64 {
    let own_pace = synced.paces.own;
    let mut phases = Phases { own: state.phases[0], second: state.second_phase };
    let (mut this, mut next, mut left) = (state.sync_next, 0.0, 1.0);
    let mut segment = synced.segment(phases);
    loop {
        let (from, was_left) = (phases.own, left);
        if phases.move_to_edge(synced.paces, segment.end, &mut left).is_none() {
            break;
        }
        let before = segment;
        segment = synced.segment(phases);
        let jump = segment.at(phases.own) - before.at(from + (was_left - left) * own_pace);
        let turn = (segment.slope - before.slope) * own_pace;
        this += jump * blep::this_sample(left) + turn * blep::this_corner(left);
        next += jump * blep::next_sample(left) + turn * blep::next_corner(left);
    }
    (state.phases[0], state.second_phase) = (phases.own, phases.second);
    state.sync_next = next + segment.at(phases.own);
    this
}
