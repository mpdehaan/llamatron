// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the filters' tests share, those of every filter and those of each one: filters made at a cutoff, resonance
//! and drive, and how loud and how close what they play is.

use super::*;
use crate::dsp::smoother::SETTLED;
use crate::dsp::testing::{
    difference_decibels, saw, sine, HALF_SECOND, QUARTER_SECOND, RATE, SECOND,
};
use crate::dsp::PERCENT;

/// The cutoff the tests' filters stand at where a test names none, in hertz, and the level of the quiet sine a
/// filter's loudness is read by.
pub(crate) const TRIED_CUTOFF: f64 = 1000.0;

pub(crate) const QUIET_LEVEL: f64 = 0.1;

/// The level of the tones the tests' spectra are read from, half of full scale.
pub(crate) const TONE_LEVEL: f64 = 0.5;

pub(crate) fn moved(octaves: f64) -> FilterModulation {
    FilterModulation { octaves, ..FilterModulation::default() }
}

/// A filter of a kind as a set holds it, at a cutoff in hertz with shares given as their percentages, its envelope
/// and key tracking turned off so that a test hears only what it sets.
pub(crate) fn filter_data(kind: &str, cutoff: f64, shares: &[(&str, f64)]) -> Data {
    let mut settings = vec![
        (spec::TYPE, Data::text(kind)),
        (spec::CUTOFF, Data::whole(cutoff.round() as i64)),
        (spec::ENV_AMOUNT, Data::whole(0)),
        (spec::KEY_TRACK, Data::whole(0)),
    ];
    let percents =
        shares.iter().map(|(key, share)| (*key, Data::whole((share * PERCENT).round() as i64)));
    settings.extend(percents);
    Data::map_of(settings)
}

/// A filter of a kind at a Resonance, at the tried cutoff.
pub(crate) fn part(kind: &str, resonance: f64) -> CompiledFilter {
    let data = filter_data(kind, TRIED_CUTOFF, &[(spec::RESONANCE, resonance)]);
    CompiledFilter::compiled(&data, RATE).unwrap()
}

/// A filter of a kind at a Resonance, a Drive and a cutoff.
pub(crate) fn part_at(kind: &str, resonance: f64, drive: f64, cutoff: f64) -> CompiledFilter {
    let shares = [(spec::RESONANCE, resonance), (spec::DRIVE, drive)];
    CompiledFilter::compiled(&filter_data(kind, cutoff, &shares), RATE).unwrap()
}

/// How loud a quiet sine at a frequency comes out of a filter once it has settled, as a share of how loud it went in.
pub(crate) fn loudness(filter: &CompiledFilter, frequency: f64) -> f64 {
    let mut state = FilterState::default();
    let mut peak: f64 = 0.0;
    for place in 0..SECOND {
        let out = filter.process(
            &mut state,
            sine(frequency, QUIET_LEVEL, place),
            FilterModulation::default(),
        );
        if place > HALF_SECOND {
            peak = peak.max(out.abs());
        }
    }
    peak / QUIET_LEVEL
}

/// The settings a speed-up is measured over: cutoffs from the bass to the treble, Resonance from none to full,
/// Drive from none to full, and a quiet and a loud input.
pub(crate) const MEASURED_CUTOFFS: [f64; 4] = [80.0, 300.0, 1000.0, 9000.0];

pub(crate) const MEASURED_RESONANCES: [f64; 4] = [0.0, 0.5, 0.9, 1.0];

pub(crate) const MEASURED_DRIVES: [f64; 3] = [0.0, 0.5, 1.0];

pub(crate) const MEASURED_LEVELS: [f64; 2] = [0.1, 0.9];

/// The measured saw's note, and the cutoff's sweep: slowly by an octave and a half, as an envelope or an LFO moves
/// it, and at audio rate by most of an octave, as Filter FM does.
pub(crate) const MEASURED_NOTE: f64 = 110.0;

pub(crate) const SLOW_SWEEP: (f64, f64) = (3.0, 1.5);

pub(crate) const AUDIO_SWEEP: (f64, f64) = (220.0, 0.7);

/// A saw at a level through a filter for a quarter of a second, its cutoff swept slowly and at audio rate.
pub(crate) fn swept_saw(filter: &CompiledFilter, level: f64) -> Vec<f64> {
    let mut state = FilterState::default();
    let (slow_hertz, slow_octaves) = SLOW_SWEEP;
    let (audio_hertz, audio_octaves) = AUDIO_SWEEP;
    (0..QUARTER_SECOND)
        .map(|place| {
            let octaves = slow_octaves * sine(slow_hertz, 1.0, place)
                + audio_octaves * sine(audio_hertz, 1.0, place);
            filter.process(&mut state, saw(MEASURED_NOTE, level, place), moved(octaves))
        })
        .collect()
}

/// A filter of a kind at every measured setting.
pub(crate) fn measured_filters(kind: &str) -> Vec<CompiledFilter> {
    let mut filters = Vec::new();
    for cutoff in MEASURED_CUTOFFS {
        for resonance in MEASURED_RESONANCES {
            for drive in MEASURED_DRIVES {
                filters.push(part_at(kind, resonance, drive, cutoff));
            }
        }
    }
    filters
}

/// How far a nudge moves a filter's cutoff, as a share: a part in a trillion, far under any curve's own error.
const NUDGE: f64 = 1e-12;

/// Whether a filter's sound at its settings holds still under a nudge of its cutoff, straying by under a level: where
/// it does not, its motion is chaotic there, as a driven circuit's at a high Q may be, and no change of how its
/// coefficients are worked out can be judged by its samples.
pub(crate) fn is_steady(filter: &CompiledFilter, unheard: f64) -> bool {
    let nudged = |filter: &CompiledFilter, level: f64| {
        let nudged = GlidingValue::new(filter.cutoff.value(SETTLED) * (1.0 + NUDGE));
        swept_saw(&CompiledFilter { cutoff: nudged, ..*filter }, level)
    };
    largest_at(filter, &nudged) < unheard
}

/// The largest any of some filters strays from a reference render of it, over the measured levels, in decibels under
/// the sound's level: the reference the swept saw at a level through the filter, as a test renders it more exactly.
/// The filters are rendered side by side, one thread each.
pub(crate) fn largest_difference(
    filters: &[CompiledFilter],
    reference: impl Fn(&CompiledFilter, f64) -> Vec<f64> + Sync,
) -> f64 {
    let reference = &reference;
    std::thread::scope(|scope| {
        let running: Vec<_> = filters
            .iter()
            .map(|filter| scope.spawn(move || largest_at(filter, reference)))
            .collect();
        running
            .into_iter()
            .map(|thread| thread.join().expect("a setting renders to its end"))
            .fold(f64::NEG_INFINITY, f64::max)
    })
}

/// The largest a filter at one setting strays from its reference render, over the measured levels.
pub(crate) fn largest_at(
    filter: &CompiledFilter,
    reference: &impl Fn(&CompiledFilter, f64) -> Vec<f64>,
) -> f64 {
    let mut largest = f64::NEG_INFINITY;
    for level in MEASURED_LEVELS {
        let moved = difference_decibels(&swept_saw(filter, level), &reference(filter, level));
        largest = largest.max(moved);
    }
    largest
}
