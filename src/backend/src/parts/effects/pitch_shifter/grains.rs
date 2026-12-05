// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Granulate's engine, which Vocalize shifts by too: overlapping, windowed grains read from the sound just heard, each
//! stream of them at its own pitch ratio. A stream is one Swarm voice of one note of the shifted chord. A grain that
//! reads faster than the sound was written reads from a low-passed copy of it, so that shifting up folds nothing of
//! the top back down. When the note's period is known, each new grain starts a whole number of periods from where the
//! last one stands, so the splices fall in phase and a steady note shifts cleanly (notes, Five Kinds of Synthesis,
//! 4.11).

use std::f64::consts::PI;

use crate::dsp::delay_line::DelayLine;
use crate::dsp::svf::{integrator_gain, Svf, SvfCoefficients};
use crate::dsp::Random;

/// How much of the sound is kept to read grains from, in seconds: room for the longest grain read four times faster.
const KEPT_SECONDS: f64 = 2.5;
/// The longest a grain lasts, in seconds; a slower grain rate leaves gaps between its grains.
const LONGEST_GRAIN_SECONDS: f64 = 0.5;
/// How many grains of one stream overlap: each lasts two of its spacings, so two windows always sum to one.
const OVERLAP: f64 = 2.0;
/// The most streams, six Swarm voices of a note and a chord of three above it, and the grains one stream may have
/// sounding at once.
pub(super) const MOST_STREAMS: usize = 24;
const GRAINS_A_STREAM: usize = 3;
const MOST_GRAINS: usize = MOST_STREAMS * GRAINS_A_STREAM;
/// The most ratios a stream plays in turn: a note and its chord of three, which Climb steps through.
pub(super) const MOST_RATIOS: usize = 4;
/// The copies of the sound the grains read: whole; low-passed for grains read up to twice as fast; and low-passed
/// again for faster ones. Each low pass is an eighth-order Butterworth of four sections, its corner a share of the
/// rate, each section's damping twice the sine of an odd sixteenth of a half turn.
const BANDS: usize = 3;
const FILTERED_BANDS: usize = BANDS - 1;
const LAST_BAND: usize = BANDS - 1;
const BAND_CORNERS: [f64; FILTERED_BANDS] = [0.225, 0.1125];
/// How far a grain is thrown from its place at full scatter, a share of its spacing either way.
const SCATTER_REACH: f64 = 0.5;
const SECTIONS: usize = 4;
const SECTION_DAMPINGS: [f64; SECTIONS] = [
    1.961_570_560_806_461,
    1.662_939_224_605_09,
    1.111_140_466_039_204_4,
    0.390_180_644_032_256_5,
];
const FASTEST_UNFILTERED: f64 = 1.0;
const FASTEST_FIRST_BAND: f64 = 2.0;
/// The shortest delay a grain reads at, in samples, so that it never reads what is not yet written.
const LEAST_DELAY: f64 = 4.0;
/// How many points the window's rise is kept at, read between them.
const RISE_POINTS: usize = 256;

/// How one stream's grains are timed: their spacing in samples; the note's period in samples, where one is followed;
/// each fade's share of a grain, from a smooth half to a hard edge; and how far grains are thrown from their places,
/// a share from none to all.
#[derive(Clone, Copy, Debug)]
pub(super) struct GrainTiming {
    pub(super) spacing: f64,
    pub(super) period: Option<f64>,
    pub(super) fade: f64,
    pub(super) scatter: f64,
}

/// What one stream plays: the ratios it reads at, in turn; the extra delay it reads at, in samples; and its level.
#[derive(Clone, Copy, Debug)]
pub(super) struct StreamPlan {
    pub(super) ratios: [f64; MOST_RATIOS],
    pub(super) ratio_count: usize,
    pub(super) offset: f64,
    pub(super) level: f64,
}

impl StreamPlan {
    /// A stream that reads at one ratio.
    pub(super) fn at(ratio: f64, offset: f64, level: f64) -> StreamPlan {
        StreamPlan {
            ratios: [ratio; MOST_RATIOS],
            ratio_count: 1,
            offset,
            level,
        }
    }
}

/// A stream's place in time: when its next grain starts, which ratio it takes, and the delay its newest grain reads
/// at now and that grain's ratio.
#[derive(Clone, Copy, Debug, Default)]
struct StreamClock {
    countdown: f64,
    next_ratio: usize,
    head: Option<f64>,
    head_ratio: f64,
}

/// One grain sounding: the copy it reads, the delay it reads at and how that changes each sample, how far through it
/// is of how long, its fades and its level.
#[derive(Clone, Copy, Debug, Default)]
struct Grain {
    is_sounding: bool,
    band: usize,
    delay: f64,
    step: f64,
    age: f64,
    length: f64,
    fade: f64,
    level: f64,
}

/// The sound kept, its low-passed copies, the streams and their grains.
pub(super) struct Grains {
    bands: [DelayLine; BANDS],
    filters: [[Svf; SECTIONS]; FILTERED_BANDS],
    coefficients: [[SvfCoefficients; SECTIONS]; FILTERED_BANDS],
    plans: [StreamPlan; MOST_STREAMS],
    clocks: [StreamClock; MOST_STREAMS],
    stream_count: usize,
    pool: [Grain; MOST_GRAINS],
    rise: Vec<f64>,
    random: Random,
    kept: f64,
    longest: f64,
}

impl Grains {
    pub(super) fn new(rate: f64, seed: u64) -> Grains {
        let kept = (KEPT_SECONDS * rate) as usize;
        let coefficients = BAND_CORNERS.map(|corner| low_pass_sections(corner, rate));
        let rise = (0..=RISE_POINTS)
            .map(|point| (1.0 - (PI * point as f64 / RISE_POINTS as f64).cos()) / 2.0)
            .collect();
        Grains {
            bands: std::array::from_fn(|_| DelayLine::new(kept)),
            filters: [[Svf::default(); SECTIONS]; FILTERED_BANDS],
            coefficients,
            plans: [StreamPlan::at(1.0, 0.0, 0.0); MOST_STREAMS],
            clocks: [StreamClock::default(); MOST_STREAMS],
            stream_count: 0,
            pool: [Grain::default(); MOST_GRAINS],
            rise,
            random: Random::new(seed),
            kept: kept as f64,
            longest: LONGEST_GRAIN_SECONDS * rate,
        }
    }

    /// The streams to play from now on; a stream already playing keeps its clock, so its grains go on in time, and
    /// grains already sounding finish as they began.
    pub(super) fn set_streams(&mut self, plans: &[StreamPlan]) {
        let count = plans.len().min(MOST_STREAMS);
        self.plans[..count].copy_from_slice(&plans[..count]);
        for clock in &mut self.clocks[self.stream_count.min(count)..count] {
            *clock = StreamClock::default();
        }
        self.stream_count = count;
    }

    /// How many samples it goes on sounding after its input falls silent.
    pub(super) fn tail_samples(&self) -> usize {
        self.kept as usize
    }

    pub(super) fn reset(&mut self) {
        for band in &mut self.bands {
            band.reset();
        }
        self.filters = [[Svf::default(); SECTIONS]; FILTERED_BANDS];
        self.clocks = [StreamClock::default(); MOST_STREAMS];
        self.pool = [Grain::default(); MOST_GRAINS];
    }

    /// Keep one sample, start the grains now due, and give every grain's sound summed.
    #[inline]
    pub(super) fn process(&mut self, input: f64, timing: &GrainTiming) -> f64 {
        self.keep(input);
        for stream in 0..self.stream_count {
            self.advance_stream(stream, timing);
        }
        let mut sum = 0.0;
        for grain in &mut self.pool {
            if grain.is_sounding {
                sum += grain_sample(grain, &self.bands, &self.rise);
            }
        }
        sum
    }

    /// One sample into the kept sound and its low-passed copies.
    #[inline]
    fn keep(&mut self, input: f64) {
        self.bands[0].push(input);
        let mut passed = input;
        for (band, (filters, coefficients)) in
            self.filters.iter_mut().zip(&self.coefficients).enumerate()
        {
            for (filter, section) in filters.iter_mut().zip(coefficients) {
                passed = filter.process(passed, section).low;
            }
            self.bands[band + 1].push(passed);
        }
    }

    /// One sample of a stream's time: its newest grain's delay moves on, and a grain starts when one is due.
    #[inline]
    fn advance_stream(&mut self, stream: usize, timing: &GrainTiming) {
        let clock = &mut self.clocks[stream];
        if let Some(head) = clock.head.as_mut() {
            *head += 1.0 - clock.head_ratio;
        }
        clock.countdown -= 1.0;
        if clock.countdown > 0.0 {
            return;
        }
        // The grain was due part of a sample ago; it starts that far in, so that grains stand exactly a spacing apart
        // and their windows sum evenly.
        let late = -clock.countdown;
        let thrown = timing.scatter * self.random.between(-SCATTER_REACH, SCATTER_REACH);
        self.clocks[stream].countdown += timing.spacing * (1.0 + thrown);
        self.start_grain(stream, timing, late);
    }

    /// Start a stream's next grain at its next ratio, some samples late, where the kept sound lets it read for the
    /// whole grain.
    fn start_grain(&mut self, stream: usize, timing: &GrainTiming, late: f64) {
        let plan = self.plans[stream];
        let clock = &mut self.clocks[stream];
        let ratio = plan.ratios[clock.next_ratio % plan.ratio_count.max(1)];
        clock.next_ratio = (clock.next_ratio + 1) % plan.ratio_count.max(1);
        let length = (timing.spacing * OVERLAP).min(self.longest).max(1.0);
        let least = (ratio - 1.0).max(0.0) * length + LEAST_DELAY + plan.offset;
        let most = self.kept - LEAST_DELAY - (1.0 - ratio).max(0.0) * length;
        let start = match (timing.period, clock.head) {
            (Some(period), Some(head)) => head + ((least - head) / period).ceil() * period,
            _ => least + timing.scatter * self.random.uniform() * length,
        };
        // The delay is where the grain reads now, a whole number of periods from the grain before it; only its window
        // starts late.
        let step = 1.0 - ratio;
        let now = start.min(most).max(LEAST_DELAY);
        let clock = &mut self.clocks[stream];
        clock.head = Some(now);
        clock.head_ratio = ratio;
        let Some(free) = self.pool.iter_mut().find(|grain| !grain.is_sounding) else {
            return;
        };
        *free = Grain {
            is_sounding: true,
            band: band_for(ratio),
            delay: now,
            step,
            age: late,
            length,
            fade: timing.fade,
            level: plan.level / (OVERLAP * (1.0 - timing.fade)),
        };
    }
}

/// An eighth-order Butterworth low pass's four sections, its corner a share of the rate.
fn low_pass_sections(corner: f64, rate: f64) -> [SvfCoefficients; SECTIONS] {
    let gain = integrator_gain(corner * rate, rate);
    SECTION_DAMPINGS.map(|damping| SvfCoefficients::new(gain, damping))
}

/// The copy of the sound a grain read at a ratio reads, so that what it reads is under half the rate once sped up.
fn band_for(ratio: f64) -> usize {
    if ratio <= FASTEST_UNFILTERED {
        0
    } else if ratio <= FASTEST_FIRST_BAND {
        1
    } else {
        LAST_BAND
    }
}

/// One sample of a grain, through its window, moving it on and ending it at its end.
#[inline]
fn grain_sample(grain: &mut Grain, bands: &[DelayLine; BANDS], rise: &[f64]) -> f64 {
    let place = grain.age / grain.length;
    let value = bands[grain.band].read(grain.delay) * window(place, grain.fade, rise) * grain.level;
    grain.delay += grain.step;
    grain.age += 1.0;
    if grain.age >= grain.length {
        grain.is_sounding = false;
    }
    value
}

/// A grain's window at a place through it, from 0 to 1: a raised-cosine fade in and out over a share of it each, full
/// between.
#[inline]
fn window(place: f64, fade: f64, rise: &[f64]) -> f64 {
    let edge = place.min(1.0 - place);
    if edge >= fade {
        return 1.0;
    }
    let point = (edge / fade).max(0.0) * RISE_POINTS as f64;
    let whole = point as usize;
    let share = point - whole as f64;
    let low = rise[whole.min(RISE_POINTS)];
    let high = rise[(whole + 1).min(RISE_POINTS)];
    low + (high - low) * share
}
