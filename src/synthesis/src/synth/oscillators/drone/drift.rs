// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drone's analog drift: each instrument's oscillators and band set a little off by its own parts, Wander's weather that
//! never repeats moving the pitches (a part shared by every oscillator and a part each its own, which Spread makes larger
//! for the swarm's further oscillators) and the band, and each
//! oscillator's cycle a hair longer or shorter than the last, its height with it, and rougher by Rasp
//! (`../llamatron_designs/notes/research/virtual_analog.md`, sections 2.1 and P1; `../llamatron_designs/notes/synthesis/DRONE.md`, section 5).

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
/// Wander at full: the pitches' weather's spread in cents; Parameter drift at full, the band's in octaves; and Wander
/// at full, how far a cycle's length strays, as a share of it.
const WANDER_CENTS: f64 = 12.0;
const BAND_DRIFT_OCTAVES: f64 = 0.6;
const MOST_JITTER: f64 = 0.001;
/// Rasp at full: how far a cycle's length strays, as a share of it, about 50 cents either way, and its height, as a
/// share of it; a rough voice's jitter and shimmer, at the starting 20% 0.6% and 6%.
const RASP_JITTER: f64 = 0.03;
const RASP_SHIMMER: f64 = 0.3;
/// What sets the draws of Rasp's roughness apart from Wander's strays, so that the two never draw alike.
const ROUGH_SEED: u64 = 0x5241_5350;
/// The share of each oscillator's wander that both share, as one supply moves them together.
const SHARED: f64 = 1.0 / 3.0;
/// The weathers a note reads: the shared one, then one for each draw of the swarm's, the oscillators' own and, in the
/// companion's slot, the band's.
const WEATHERS: usize = DRIFTING + 2;
const SHARED_WEATHER: usize = 0;
const BAND_WEATHER: usize = 1 + COMPANION_SLOT;

/// How far Parameter drift at full moves a gauge, as a share of its whole range: the spread of its weather, about 1%
/// at the starting 35%.
const GAUGE_DRIFT: f64 = 0.03;

/// The gauges Parameter drift moves, each by a weather of its own; the band's Freq drifts by the band's weather.
#[derive(Clone, Copy, Debug)]
pub(super) enum DroneGauge {
    Glide,
    Detune,
    Balance,
    CrossMod,
    Rasp,
    Spread,
    Pull,
    Dirt,
    Reso,
    Howl,
    EnvTime,
    EnvAmount,
    SubLevel,
    Speed,
    Sweep,
    PulseAmount,
    Slide,
}

/// How many gauges drift.
const GAUGES: usize = DroneGauge::Slide as usize + 1;

/// What sets one instrument's Drone apart from another's: each oscillator's tuning in cents, and its band's in octaves.
#[derive(Clone, Copy, Debug, Default)]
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
}

/// Where the drift moves the pitches, the band and the gauges at a moment: each oscillator in half steps, the band in
/// octaves, and each gauge by a share of its whole range.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Drifted {
    pub(super) semitones: [f64; DRIFTING],
    pub(super) octaves: f64,
    gauges: [f64; GAUGES],
}

impl Drifted {
    /// How far a gauge has drifted, as a share of its whole range.
    #[inline]
    pub(super) fn gauge(&self, gauge: DroneGauge) -> f64 {
        self.gauges[gauge as usize]
    }
}

/// How far each of the drifts reaches, from 0 to 1: Wander's (Pitch drift's) over the pitches and Parameter drift's over
/// the band and the gauges; and over which of the ring's oscillators, each moved by its own weather some times, as the
/// swarm's Voices and Spread set them now, so that an edit of either is heard on a sounding note.
#[derive(Clone, Copy, Debug)]
pub(super) struct DriftAmounts {
    wander: f64,
    parameters: f64,
    voices: usize,
    own_scales: [f64; DRIFTING],
}

impl DriftAmounts {
    /// The drifts' reach at a Wander and a Parameter drift, over the oscillators of a swarm.
    pub(super) fn new(wander: f64, parameters: f64, swarm: &Swarm) -> DriftAmounts {
        DriftAmounts {
            wander,
            parameters,
            voices: swarm.voices(),
            own_scales: *swarm.drift_scales(),
        }
    }
}

/// How rough each cycle of the ring is, from Wander's slight jitter and from Rasp.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Roughness {
    pub(super) wander: f64,
    pub(super) rasp: f64,
}

/// What a voice's drift keeps: the note's weathers, the draws of its cycles' strays and of Rasp's roughness, and each oscillator's stray for the
/// cycle it is in, as a share of its step, and Rasp's share of its height.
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
    /// A note's drift for a ring, its weathers seeded by the note and the instrument, so that every export is alike.
    pub(super) fn begin(&mut self, random: f64, unit: &DriftUnit) {
        let note = random.to_bits() ^ unit.seed;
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

    /// Where the drifts move the ring's pitches, the band and the gauges, seconds into the note: Wander the pitches, each
    /// oscillator's own weather some times its own, the instrument's spread added; Parameter drift the band and each
    /// gauge by its own weather.
    pub(super) fn drifted(&self, seconds: f64, amounts: DriftAmounts, unit: &DriftUnit) -> Drifted {
        let wander = amounts.wander;
        let shared = self.weathers[SHARED_WEATHER].at(seconds);
        let semitones = std::array::from_fn(|place| {
            if place >= amounts.voices {
                return 0.0;
            }
            let own = amounts.own_scales[place] * self.weathers[1 + slot(place)].at(seconds);
            let weather = SHARED.sqrt() * shared + (1.0 - SHARED).sqrt() * own;
            (unit.spread_cents[place] + wander * WANDER_CENTS * weather) / CENTS_A_SEMITONE
        });
        let parameters = amounts.parameters;
        let octaves = unit.band_spread
            + parameters * BAND_DRIFT_OCTAVES * self.weathers[BAND_WEATHER].at(seconds);
        let gauges =
            self.gauge_weathers.map(|weather| parameters * GAUGE_DRIFT * weather.at(seconds));
        Drifted { semitones, octaves, gauges }
    }

    /// An oscillator's cycle begun: its length strays anew, by a share of full Wander's stray and of full Rasp's, and
    /// its height by Rasp's.
    #[inline]
    pub(super) fn begin_cycle(&mut self, place: usize, roughness: Roughness) {
        let jitter = roughness.rasp * RASP_JITTER * draw(&mut self.rough);
        self.strays[place] = roughness.wander * MOST_JITTER * draw(&mut self.noise) + jitter;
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
    /// Parameter drift's start as a share.
    const INSTRUMENT: u64 = 1;
    const OTHER_INSTRUMENT: u64 = 2;
    const NOTE_DRAW: f64 = 0.37;
    const READ_SECONDS: usize = 30;
    const READS_A_SECOND: usize = 10;
    const STARTING_PARAMETERS: f64 = 0.35;
    /// The least a gauge strays over the reading at the starting Parameter drift, from its lowest to its highest, as a
    /// share of its range, and the least two gauges' strays lie apart at some moment.
    const LEAST_STRAY: f64 = 0.01;
    const LEAST_APART: f64 = 0.005;

    /// Each gauge's stray read over thirty seconds, for an instrument at a Parameter drift.
    fn strays(instrument: u64, parameters: f64) -> Vec<[f64; GAUGES]> {
        let unit = DriftUnit::seeded(instrument);
        let swarm = Swarm::new(MOST_VOICES, DroneTuning::Unison, 0.0);
        let mut drift = DriftState::default();
        drift.begin(NOTE_DRAW, &unit);
        let amounts = DriftAmounts::new(0.0, parameters, &swarm);
        (0..READ_SECONDS * READS_A_SECOND)
            .map(|read| drift.drifted(read as f64 / READS_A_SECOND as f64, amounts, &unit).gauges)
            .collect()
    }

    /// The largest difference between two reads of the strays at the same moment.
    fn most_apart(first: &[f64], second: &[f64]) -> f64 {
        first.iter().zip(second).map(|(first, second)| (first - second).abs()).fold(0.0, f64::max)
    }

    /// At Parameter drift 0 no gauge strays, nor the band past the instrument's own spread.
    #[test]
    fn at_no_parameter_drift_no_gauge_strays() {
        assert!(strays(INSTRUMENT, 0.0).iter().flatten().all(|stray| *stray == 0.0));
        let unit = DriftUnit::seeded(INSTRUMENT);
        let mut drift = DriftState::default();
        drift.begin(NOTE_DRAW, &unit);
        let swarm = Swarm::new(MOST_VOICES, DroneTuning::Unison, 0.0);
        let still = DriftAmounts::new(0.0, 0.0, &swarm);
        for read in 0..READ_SECONDS {
            assert_eq!(drift.drifted(read as f64, still, &unit).octaves, unit.band_spread);
        }
    }

    /// At the starting Parameter drift each gauge strays by at least a hundredth of its range over thirty seconds,
    /// every gauge its own way, and another instrument's gauges another way.
    #[test]
    fn at_the_starting_parameter_drift_each_gauge_strays_its_own_way() {
        let read = strays(INSTRUMENT, STARTING_PARAMETERS);
        let other = strays(OTHER_INSTRUMENT, STARTING_PARAMETERS);
        let gauge = |reads: &[[f64; GAUGES]], place: usize| -> Vec<f64> {
            reads.iter().map(|strays| strays[place]).collect()
        };
        for place in 0..GAUGES {
            let own = gauge(&read, place);
            let lowest = own.iter().copied().fold(f64::MAX, f64::min);
            let highest = own.iter().copied().fold(f64::MIN, f64::max);
            assert!(highest - lowest > LEAST_STRAY, "{place}: {lowest} to {highest}");
            assert!(most_apart(&own, &gauge(&other, place)) > LEAST_APART, "{place}");
            for second in place + 1..GAUGES {
                assert!(most_apart(&own, &gauge(&read, second)) > LEAST_APART, "{place}, {second}");
            }
        }
    }
}
