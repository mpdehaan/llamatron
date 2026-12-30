// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The curves measured from samples that a component plays: a wave, thinned so that no peak is lost; the outline of a
//! long sound; the level of each frequency in it; and how loud a component passes each frequency of a click.

use std::f64::consts::TAU;

use super::{
    text, Picture, PictureAxis, PictureCurve, PictureKind, CURVE_POINTS, FREQUENCY, RESPONSE_POINTS,
};
use crate::dsp::blep::{saw, sine};
use crate::dsp::response::{decibels_of, Response};
use crate::dsp::windowed_spectrum::SpectrumReader;
use crate::dsp::HALF;

/// How far under the loudest frequency a sound's harmonics are drawn, in decibels.
const HARMONICS_FLOOR: f64 = -72.0;
/// The axis of a sound's harmonics, the loudest at its top.
const HARMONICS_LEVEL: PictureAxis = PictureAxis::decibels(HARMONICS_FLOOR, 0.0);
/// Each column of a thinned wave gives two points: its lowest sample and its highest.
const POINTS_A_COLUMN: usize = 2;

/// A steady tone that a component is drawn with: its frequency, its wave at a place in its cycle and a step a sample,
/// and how many of its cycles go by before the two that are drawn, so that the component has settled.
pub(crate) struct Tone {
    hertz: f64,
    wave: fn(f64, f64) -> f64,
    settling_cycles: f64,
}

/// How many of a tone's cycles are drawn.
const DRAWN_CYCLES: f64 = 2.0;

impl Tone {
    /// A sine at full level, an octave under the tuning note.
    pub(crate) const SINE: Tone =
        Tone { hertz: 220.0, wave: |place, _| sine(place), settling_cycles: 2.0 };
    /// A saw at full level, C2, whose many harmonics show what a filter takes out.
    pub(crate) const SAW: Tone = Tone { hertz: 65.406, wave: saw, settling_cycles: 4.0 };

    /// The tone as it goes into a component and as it comes out, over its drawn cycles.
    pub(crate) fn through(&self, rate: f64, process: impl FnMut(f64) -> f64) -> Picture {
        let ToneThrough { input, output } = self.settled(rate, process);
        pair_picture(&input, &output, rate)
    }

    /// The tone as it goes into a component and as it comes out, turned up or down to be as loud as it went in, as a
    /// component does that matches its loudness slowly.
    pub(crate) fn through_matched(&self, rate: f64, process: impl FnMut(f64) -> f64) -> Picture {
        let ToneThrough { input, mut output } = self.settled(rate, process);
        let power = |samples: &[f64]| samples.iter().map(|sample| sample * sample).sum::<f64>();
        let match_gain = (power(&input) / power(&output).max(f64::MIN_POSITIVE)).sqrt();
        for sample in &mut output {
            *sample *= match_gain;
        }
        pair_picture(&input, &output, rate)
    }

    /// The drawn cycles' samples, in and out, once the component has settled.
    fn settled(&self, rate: f64, mut process: impl FnMut(f64) -> f64) -> ToneThrough {
        let step = self.hertz / rate;
        let first = (self.settling_cycles / step) as usize;
        let count = first + (DRAWN_CYCLES / step) as usize;
        let input = |place: usize| (self.wave)((place as f64 * step).fract(), step);
        let mut played = ToneThrough { input: Vec::new(), output: Vec::new() };
        for place in 0..count {
            let (sample, out) = (input(place), process(input(place)));
            if place >= first {
                played.input.push(sample);
                played.output.push(out);
            }
        }
        played
    }
}

/// A tone's samples as they went into a component and as they came out.
struct ToneThrough {
    input: Vec<f64>,
    output: Vec<f64>,
}

/// The picture of a sound in and out of a component, up to full level or past it as far as the sound goes.
fn pair_picture(input: &[f64], output: &[f64], rate: f64) -> Picture {
    let highest = input.iter().chain(output).map(|sample| sample.abs()).fold(1.0, f64::max);
    let curves = vec![
        wave_curve(text::MSG_SOUND_IN, input, rate),
        wave_curve(text::MSG_SOUND_OUT, output, rate),
    ];
    let across = PictureAxis::time(input.len() as f64 / rate);
    Picture::new(across, PictureAxis::wave(highest), curves)
}

/// A wave's samples as at most CURVE_POINTS points over time: every sample where there are few enough, else the lowest
/// and the highest of each of an even number of columns, in the order that they come, so that no peak is lost.
pub(crate) fn wave_curve(label: &'static str, samples: &[f64], rate: f64) -> PictureCurve {
    let point = |place: usize| (place as f64 / rate, samples[place]);
    if samples.len() <= CURVE_POINTS {
        return PictureCurve::line(label, (0..samples.len()).map(point).collect());
    }
    let points = columns(samples.len(), CURVE_POINTS / POINTS_A_COLUMN)
        .flat_map(|column| {
            let mut ends = extremes(samples, column);
            ends.sort_unstable();
            ends
        })
        .map(point);
    PictureCurve::line(label, points.collect())
}

/// The picture of a long sound's outline, to its end: the highest and the lowest sample of each of CURVE_POINTS
/// columns.
pub(crate) fn outline_picture(samples: &[f64], rate: f64) -> Picture {
    let highest = samples.iter().map(|sample| sample.abs()).fold(1.0, f64::max);
    let ends: Vec<(f64, [usize; POINTS_A_COLUMN])> = columns(samples.len(), CURVE_POINTS)
        .map(|column| (column.start as f64 / rate, extremes(samples, column)))
        .collect();
    let edge = |label: &'static str, which: usize| {
        let points = ends.iter().map(|(time, places)| (*time, samples[places[which]]));
        PictureCurve::line(label, points.collect())
    };
    let curves = vec![edge(text::MSG_HIGHEST, HIGHEST), edge(text::MSG_LOWEST, LOWEST)];
    let across = PictureAxis::time(samples.len() as f64 / rate);
    Picture::new(across, PictureAxis::wave(highest), curves).drawn_as(PictureKind::Outline)
}

/// The ranges of samples of a number of even columns, each with at least one sample, fewer columns where there are
/// fewer samples.
fn columns(samples: usize, count: usize) -> impl Iterator<Item = std::ops::Range<usize>> {
    let count = count.min(samples);
    (0..count).map(move |column| column * samples / count..(column + 1) * samples / count)
}

const LOWEST: usize = 0;
const HIGHEST: usize = 1;

/// The places of the lowest and of the highest sample of a column.
fn extremes(samples: &[f64], column: std::ops::Range<usize>) -> [usize; POINTS_A_COLUMN] {
    let mut ends = [column.start; POINTS_A_COLUMN];
    for place in column {
        if samples[place] < samples[ends[LOWEST]] {
            ends[LOWEST] = place;
        }
        if samples[place] > samples[ends[HIGHEST]] {
            ends[HIGHEST] = place;
        }
    }
    ends
}

/// How many samples a sound's harmonics are read from at most: a third of a second, where a long hit is loudest.
const HARMONICS_SAMPLES: usize = 16_384;

/// How far from a line, in lines, every other is quieter where it is the peak of a frequency: as far as the raised-cosine
/// window spreads one frequency.
const PEAK_REACH: usize = 2;

/// The lines of the frequencies in a sound's first samples, read through a raised-cosine window, each against the
/// loudest of all.
struct SoundLines {
    gains: Vec<f64>,
    hertz_a_line: f64,
}

impl SoundLines {
    fn new(samples: &[f64], rate: f64) -> SoundLines {
        let samples = &samples[..samples.len().min(HARMONICS_SAMPLES)];
        let sides = samples.iter().map(|sample| [*sample, 0.0]);
        let mut gains = SpectrumReader::new(samples.len()).line_sizes(sides);
        let loudest = gains.iter().copied().fold(f64::MIN_POSITIVE, f64::max);
        for gain in &mut gains {
            *gain /= loudest;
        }
        SoundLines { gains, hertz_a_line: rate / samples.len().max(1) as f64 }
    }

    /// The loudest of some lines, in decibels.
    fn loudest_of(&self, lines: std::ops::Range<usize>) -> f64 {
        let count = self.gains.len();
        let band = self.gains.get(lines.start.min(count)..lines.end.min(count));
        let gain = band.unwrap_or_default().iter().copied().fold(0.0, f64::max);
        decibels_of(Response::new(gain, 0.0))
    }

    /// The lines that are louder than those beside them, but the first, which is no frequency.
    fn peaks(&self) -> impl Iterator<Item = usize> + '_ {
        (1..self.gains.len()).filter(|line| {
            let beside =
                line.saturating_sub(PEAK_REACH)..(line + PEAK_REACH + 1).min(self.gains.len());
            let (gain, others) = (self.gains[*line], beside.filter(|other| other != line));
            others.into_iter().all(|other| self.gains[other] < gain)
        })
    }
}

/// The picture of the level of each frequency in a sound: the loudest line of each of RESPONSE_POINTS even steps of
/// pitch.
pub(super) fn harmonics_picture(samples: &[f64], rate: f64) -> Picture {
    let lines = SoundLines::new(samples, rate);
    let half_step =
        (FREQUENCY.high / FREQUENCY.low).powf(HALF / RESPONSE_POINTS.saturating_sub(1) as f64);
    let level = |hertz: f64| {
        let from = (hertz / half_step / lines.hertz_a_line).round() as usize;
        let to = ((hertz * half_step / lines.hertz_a_line).round() as usize).max(from + 1);
        lines.loudest_of(from..to)
    };
    let curve = PictureCurve::along(text::MSG_ONLY_CURVE, &FREQUENCY, RESPONSE_POINTS, level);
    Picture::new(FREQUENCY, HARMONICS_LEVEL, vec![curve])
}

/// The picture of the level of each frequency in a hit. The window that a sound is read through is 0 at its start, where a
/// hit has its click and most of its high frequencies: as long a silence goes before the hit, so that the window is at
/// its highest as the hit begins.
pub(super) fn hit_harmonics_picture(samples: &[f64], rate: f64) -> Picture {
    let read = &samples[..samples.len().min(HARMONICS_SAMPLES / 2)];
    let after_silence: Vec<f64> =
        std::iter::repeat_n(0.0, read.len()).chain(read.iter().copied()).collect();
    harmonics_picture(&after_silence, rate)
}

/// The picture of the frequencies in a sound that repeats: a bar at each, as high as it is loud.
pub(super) fn harmonic_bars(samples: &[f64], rate: f64) -> Picture {
    let lines = SoundLines::new(samples, rate);
    let bar = |line: usize| (line as f64 * lines.hertz_a_line, lines.loudest_of(line..line + 1));
    let is_drawn = |bar: &(f64, f64)| FREQUENCY.contains(bar.0) && HARMONICS_LEVEL.contains(bar.1);
    let bars = lines.peaks().map(bar).filter(is_drawn).collect();
    let curves = vec![PictureCurve::bars(text::MSG_ONLY_CURVE, bars)];
    Picture::new(FREQUENCY, HARMONICS_LEVEL, curves)
}

/// How a component passes each frequency, read from what it plays after a click of a small height, small enough that
/// nothing in it saturates: the sum of what it played against a steady sine of the frequency, for each frequency asked.
pub(crate) struct ClickResponse {
    played: Vec<f64>,
    rate: f64,
}

/// The height of the click, and its inverse, by which what is played is scaled back.
const CLICK: f64 = 1.0 / 4096.0;

impl ClickResponse {
    /// What a component plays after a click, for a number of samples.
    pub(crate) fn measured(
        samples: usize,
        rate: f64,
        mut process: impl FnMut(f64) -> f64,
    ) -> ClickResponse {
        let click = |place: usize| if place == 0 { CLICK } else { 0.0 };
        let played = (0..samples).map(|place| process(click(place)) / CLICK).collect();
        ClickResponse { played, rate }
    }

    /// The response at a frequency.
    pub(crate) fn at(&self, hertz: f64) -> Response {
        let turn = Response::from_polar(1.0, -TAU * hertz / self.rate);
        // The sum of each sample by the turn to its place, from the last back, as a polynomial of the turn is summed.
        self.played.iter().rev().fold(Response::new(0.0, 0.0), |sum, sample| sum * turn + sample)
    }
}
