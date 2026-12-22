// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drone's analog drift: each instrument's oscillators and band set a little off by its own parts, Drift's weather that
//! never repeats moving the pitches (a part shared by every oscillator and a part each its own, which Spread makes larger
//! for the swarm's further oscillators) and every gauge, and each oscillator's cycle a hair longer or shorter than the
//! last, its height with it, and rougher by Rasp
//! (`../llamatron_designs/notes/research/virtual_analog.md`, sections 2.1 and P1; `../llamatron_designs/notes/synthesis/DRONE.md`, section 5).

use super::gauges::{freq_range_octaves, DroneGauge, GAUGES};
use super::swarm::{slot, Swarm, COMPANION_SLOT, MOST_VOICES};
use crate::dsp::four_stages::draw;
use crate::dsp::weather::Weather;
use crate::dsp::{CENTS_A_SEMITONE, GOLDEN_GAMMA, HALF};
use crate::synth::oscillators::free_phase;

/// How many oscillators drift: every one the ring can hold.
const DRIFTING: usize = MOST_VOICES;
/// How far each instrument's oscillators sit off their tuning for good at most, in cents, and its band, in octaves.
const MOST_SPREAD_CENTS: f64 = 3.0;
const MOST_BAND_SPREAD: f64 = 0.1;
/// Drift at full: the pitches' weather's spread in cents, the band's Freq's in octaves, how far every other gauge's
/// weather moves it, as a share of its whole range, about 1% at the starting 35%; and how far a cycle's length strays, as
/// a share of it.
const DRIFT_CENTS: f64 = 12.0;
const BAND_DRIFT_OCTAVES: f64 = 0.6;
const GAUGE_DRIFT: f64 = 0.03;
const MOST_JITTER: f64 = 0.001;
/// Rasp at full: how far a cycle's length strays, as a share of it, about 50 cents either way, and its height, as a
/// share of it; a rough voice's jitter and shimmer, at the starting 20% 0.6% and 6%.
const RASP_JITTER: f64 = 0.03;
const RASP_SHIMMER: f64 = 0.3;
/// What sets the draws of Rasp's roughness apart from Drift's strays, so that the two never draw alike.
const ROUGH_SEED: u64 = 0x5241_5350;
/// The share of each oscillator's drift that both share, as one supply moves them together.
const SHARED: f64 = 1.0 / 3.0;
/// The weathers the pitches read: the shared one, then one for each draw of the swarm's, the oscillators' own, the
/// companion's slot unread; the gauges' weathers are seeded after them.
const WEATHERS: usize = DRIFTING + 2;
const SHARED_WEATHER: usize = 0;

/// What sets one instrument's Drone apart from another's: each oscillator's tuning in cents, and its band's in octaves.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct DriftUnit {
    spread_cents: [f64; DRIFTING],
    band_spread: f64,
    seed: u64,
}

impl DriftUnit {
    /// An instrument's parts, drawn from its number.
    pub(super) fn seeded(number: u64) -> DriftUnit {
        let seed = number.wrapping_mul(GOLDEN_GAMMA) | 1;
        let random = f64::from_bits(seed);
        let signed = |place: usize| 2.0 * free_phase(random, place) - 1.0;
        DriftUnit {
            spread_cents: std::array::from_fn(|place| MOST_SPREAD_CENTS * signed(slot(place))),
            band_spread: MOST_BAND_SPREAD * signed(COMPANION_SLOT),
            seed,
        }
    }

    /// The seed of everything a note of the instrument draws, from the note's own random number, so that every export is
    /// alike.
    pub(super) fn note_seed(&self, random: f64) -> u64 {
        random.to_bits() ^ self.seed
    }

    /// How far the instrument's band sits off its Freq for good, in octaves.
    pub(super) fn band_spread(&self) -> f64 {
        self.band_spread
    }
}

/// Where the drift moves the pitches and the gauges at a moment: each oscillator in half steps, and each gauge by a
/// share of its whole range.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Drifted {
    pub(super) semitones: [f64; DRIFTING],
    gauges: [f64; GAUGES],
}

impl Drifted {
    /// How far a gauge has drifted, as a share of its whole range.
    #[inline]
    pub(super) fn gauge(&self, gauge: DroneGauge) -> f64 {
        self.gauges[gauge as usize]
    }
}

/// How far Drift reaches, from 0 to 1, and over which of the ring's oscillators, each moved by its own weather some
/// times, as the swarm's Voices and Spread set them now, so that an edit of either is heard on a sounding note.
#[derive(Clone, Copy, Debug)]
pub(super) struct DriftReach {
    drift: f64,
    voices: usize,
    own_scales: [f64; DRIFTING],
}

impl DriftReach {
    /// A Drift's reach over the oscillators of a swarm.
    pub(super) fn new(drift: f64, swarm: &Swarm) -> DriftReach {
        DriftReach { drift, voices: swarm.voices(), own_scales: *swarm.drift_scales() }
    }
}

/// How far a gauge's weather moves it at full Drift, as a share of its whole range: Freq the furthest, by its octaves;
/// Drift itself not at all.
fn gauge_reach(gauge: usize) -> f64 {
    if gauge == DroneGauge::Freq as usize {
        return BAND_DRIFT_OCTAVES / freq_range_octaves();
    }
    if gauge == DroneGauge::Drift as usize {
        return 0.0;
    }
    GAUGE_DRIFT
}

/// How rough each cycle of the ring is, from Drift's slight jitter and from Rasp.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Roughness {
    pub(super) drift: f64,
    pub(super) rasp: f64,
}

/// A voice's drift from sample to sample: the note's weathers, the draws of its cycles' strays and of Rasp's roughness,
/// and each oscillator's stray for the cycle it is in, as a share of its step, and Rasp's share of its height.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct DriftState {
    weathers: [Weather; WEATHERS],
    gauge_weathers: [Weather; GAUGES],
    noise: u64,
    rough: u64,
    strays: [f64; DRIFTING],
    shimmers: [f64; DRIFTING],
}

impl DriftState {
    /// A note's drift for a ring, its weathers seeded by the note's own seed.
    pub(super) fn begin(&mut self, note: u64) {
        let weather = |place: usize| {
            Weather::new(note.wrapping_add((place as u64 + 1).wrapping_mul(GOLDEN_GAMMA)))
        };
        self.weathers = std::array::from_fn(weather);
        self.gauge_weathers = std::array::from_fn(|gauge| weather(WEATHERS + gauge));
        self.noise = note | 1;
        self.rough = (note ^ ROUGH_SEED.wrapping_mul(GOLDEN_GAMMA)) | 1;
        self.strays = [0.0; DRIFTING];
        self.shimmers = [0.0; DRIFTING];
    }

    /// Where Drift moves the ring's pitches and the gauges, seconds into the note: each oscillator by its own weather
    /// some times its own, the instrument's spread added, and each gauge by its own weather.
    pub(super) fn drifted(&self, seconds: f64, reach: DriftReach, unit: &DriftUnit) -> Drifted {
        let shared = self.weathers[SHARED_WEATHER].at(seconds);
        let semitones = std::array::from_fn(|place| {
            if place >= reach.voices {
                return 0.0;
            }
            let own = reach.own_scales[place] * self.weathers[1 + slot(place)].at(seconds);
            let weather = SHARED.sqrt() * shared + (1.0 - SHARED).sqrt() * own;
            (unit.spread_cents[place] + reach.drift * DRIFT_CENTS * weather) / CENTS_A_SEMITONE
        });
        let gauges = std::array::from_fn(|gauge| {
            reach.drift * gauge_reach(gauge) * self.gauge_weathers[gauge].at(seconds)
        });
        Drifted { semitones, gauges }
    }

    /// An oscillator's cycle begun: its length strays anew, by a share of full Drift's stray and of full Rasp's, and
    /// its height by Rasp's.
    #[inline]
    pub(super) fn begin_cycle(&mut self, place: usize, roughness: Roughness) {
        let jitter = roughness.rasp * RASP_JITTER * draw(&mut self.rough);
        self.strays[place] = roughness.drift * MOST_JITTER * draw(&mut self.noise) + jitter;
        self.shimmers[place] = roughness.rasp * RASP_SHIMMER * draw(&mut self.rough);
    }

    /// The share an oscillator's step strays by this cycle.
    #[inline]
    pub(super) fn stray(&self, place: usize) -> f64 {
        self.strays[place]
    }

    /// Its height this cycle: strayed by half its step's stray, as a comparator's threshold moves both, and by Rasp's
    /// shimmer.
    #[inline]
    pub(super) fn height(&self, place: usize) -> f64 {
        1.0 + HALF * self.strays[place] + self.shimmers[place]
    }
}

#[cfg(test)]
mod tests {
    use super::super::settings::DroneTuning;
    use super::*;

    /// The instruments and the note's draw the drift is read for, how long and how often it is read, in seconds, and
    /// Drift's start as a share.
    const INSTRUMENT: u64 = 1;
    const OTHER_INSTRUMENT: u64 = 2;
    const NOTE_DRAW: f64 = 0.37;
    const READ_SECONDS: usize = 30;
    const READS_A_SECOND: usize = 10;
    const STARTING_DRIFT: f64 = 0.35;
    /// The least a gauge strays over the reading at the starting Drift, from its lowest to its highest, as a share of
    /// its range, and the least two gauges' strays lie apart at some moment.
    const LEAST_STRAY: f64 = 0.01;
    const LEAST_APART: f64 = 0.005;

    /// Each gauge's stray read over thirty seconds, for an instrument at a Drift.
    fn strays(instrument: u64, drift: f64) -> Vec<[f64; GAUGES]> {
        let unit = DriftUnit::seeded(instrument);
        let swarm = Swarm::new(MOST_VOICES, DroneTuning::Unison, 0.0);
        let mut state = DriftState::default();
        state.begin(unit.note_seed(NOTE_DRAW));
        let reach = DriftReach::new(drift, &swarm);
        (0..READ_SECONDS * READS_A_SECOND)
            .map(|read| state.drifted(read as f64 / READS_A_SECOND as f64, reach, &unit).gauges)
            .collect()
    }

    /// The largest difference between two reads of the strays at the same moment.
    fn most_apart(first: &[f64], second: &[f64]) -> f64 {
        first.iter().zip(second).map(|(first, second)| (first - second).abs()).fold(0.0, f64::max)
    }

    /// At Drift 0 no gauge strays.
    #[test]
    fn at_no_drift_no_gauge_strays() {
        assert!(strays(INSTRUMENT, 0.0).iter().flatten().all(|stray| *stray == 0.0));
    }

    /// At the starting Drift each gauge but Drift itself strays by at least a hundredth of its range over thirty
    /// seconds, every gauge its own way, and another instrument's gauges another way.
    #[test]
    fn at_the_starting_drift_each_gauge_strays_its_own_way() {
        let read = strays(INSTRUMENT, STARTING_DRIFT);
        let other = strays(OTHER_INSTRUMENT, STARTING_DRIFT);
        let gauge = |reads: &[[f64; GAUGES]], place: usize| -> Vec<f64> {
            reads.iter().map(|strays| strays[place]).collect()
        };
        let straying: Vec<usize> =
            (0..GAUGES).filter(|place| *place != DroneGauge::Drift as usize).collect();
        for (at, place) in straying.iter().copied().enumerate() {
            let own = gauge(&read, place);
            let lowest = own.iter().copied().fold(f64::MAX, f64::min);
            let highest = own.iter().copied().fold(f64::MIN, f64::max);
            assert!(highest - lowest > LEAST_STRAY, "{place}: {lowest} to {highest}");
            assert!(most_apart(&own, &gauge(&other, place)) > LEAST_APART, "{place}");
            for second in straying[at + 1..].iter().copied() {
                assert!(most_apart(&own, &gauge(&read, second)) > LEAST_APART, "{place}, {second}");
            }
        }
    }
}
