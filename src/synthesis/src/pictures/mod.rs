// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a component of a built-in sound is drawn: the plan each registered component declares beside its own code, and
//! the picture a plan's entry works out from the component's data, as points against two axes, with no size, color or
//! place on a screen. A picture comes from the function that the sound calls or from a formula beside it, or it is
//! measured by running the component itself; where a component has neither, its plan says so and why.

mod constants;
pub mod figure;
pub(crate) mod measures;
pub(crate) mod responses;
pub mod text;

use std::cell::Cell;

use llamatron_core::data::Data;
use llamatron_core::editing::control::Growth;
use llamatron_core::editing::setting::SettingId;

use self::figure::FigurePlan;
use self::measures::harmonics_picture;

/// How a component is drawn: by its pictures; by a figure made from its settings, which no picture could show; as what
/// flows from each source of a route to what the route moves; as the frequencies in what it plays now; as a block of its
/// values, with the reason; or not at all, with the reason.
#[derive(Clone, Copy)]
pub enum PicturePlan {
    Pictures(&'static [PictureEntry]),
    Figure(FigurePlan),
    Flows,
    Spectrum,
    Values(&'static str),
    Nothing(&'static str),
}

impl PicturePlan {
    /// The pictures of the plan, none for a component drawn otherwise or not at all.
    pub fn entries(&self) -> &'static [PictureEntry] {
        match self {
            PicturePlan::Pictures(entries) => entries,
            PicturePlan::Figure(_)
            | PicturePlan::Flows
            | PicturePlan::Spectrum
            | PicturePlan::Values(_)
            | PicturePlan::Nothing(_) => &[],
        }
    }
}

/// One picture of a component: its heading, where its points come from, the settings that move it, and what works it
/// out from the component's data.
#[derive(Clone, Copy)]
pub struct PictureEntry {
    pub heading: &'static str,
    pub source: PointsSource,
    pub moved_by: MovedBy,
    pub(crate) draw: DrawFunction,
}

/// What an entry works out: some curves; or a sound, drawn as its wave or its outline with its harmonics beside it,
/// both from the one run of it.
#[derive(Clone, Copy)]
pub(crate) enum DrawFunction {
    Curves(fn(&PictureInputs<'_>) -> Picture),
    Sound(fn(&PictureInputs<'_>) -> DrawnSound),
}

/// A sound made for a picture: its samples at their rate, and the picture of them over time.
pub(crate) struct DrawnSound {
    pub(crate) picture: Picture,
    pub(crate) samples: Vec<f64>,
    pub(crate) rate: f64,
}

/// A picture under its heading, with where its points come from.
pub struct HeadedPicture {
    pub heading: &'static str,
    pub source: PointsSource,
    pub picture: Picture,
}

impl PictureEntry {
    /// The entry's pictures of a component's data: one, or a sound's and its harmonics'.
    pub fn pictures(&self, inputs: &PictureInputs<'_>) -> Vec<HeadedPicture> {
        let headed = |heading, picture| HeadedPicture { heading, source: self.source, picture };
        match self.draw {
            DrawFunction::Curves(draw) => vec![headed(self.heading, draw(inputs))],
            DrawFunction::Sound(draw) => {
                let DrawnSound { picture, samples, rate } = draw(inputs);
                let harmonics = harmonics_picture(&samples, rate);
                vec![headed(self.heading, picture), headed(text::MSG_HARMONICS, harmonics)]
            }
        }
    }
}

/// Where a picture's points come from: a formula, which is the function that the sound itself calls or the exact
/// response of its circuit worked out beside it; or a run of the component, its output measured.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointsSource {
    Formula,
    Measured,
}

/// Which of a component's settings move a picture: every one, every one but those named, or only those named.
#[derive(Clone, Copy)]
pub enum MovedBy {
    Every,
    EveryBut(&'static [SettingId]),
    Only(&'static [SettingId]),
}

impl PointsSource {
    /// The source's word in a written picture.
    pub const fn word(self) -> &'static str {
        match self {
            PointsSource::Formula => constants::FORMULA,
            PointsSource::Measured => constants::MEASURED,
        }
    }
}

impl MovedBy {
    /// Whether a setting moves the picture.
    pub fn includes(&self, setting: SettingId) -> bool {
        match self {
            MovedBy::Every => true,
            MovedBy::EveryBut(unmoved) => !unmoved.contains(&setting),
            MovedBy::Only(moved) => moved.contains(&setting),
        }
    }
}

/// What every picture of a sound is worked out at: the sample rate it plays at and the song's tempo, in quarter notes a
/// minute.
#[derive(Clone, Copy)]
pub struct DrawnAt {
    pub rate: f64,
    pub tempo: f64,
}

/// What a picture is worked out from: the component's data, the sample rate it would play at, the song's tempo, with
/// whether the picture asked for it, and the highest level that Env 2 sends to the filter, none where nothing sweeps it.
pub struct PictureInputs<'a> {
    pub part: &'a Data,
    pub rate: f64,
    pub sweep: f64,
    tempo: f64,
    is_tempo_read: Cell<bool>,
}

impl PictureInputs<'_> {
    pub(crate) fn new(part: &Data, at: DrawnAt, sweep: f64) -> PictureInputs<'_> {
        let DrawnAt { rate, tempo } = at;
        PictureInputs { part, rate, sweep, tempo, is_tempo_read: Cell::new(false) }
    }

    /// The song's tempo, in quarter notes a minute, of which the picture is then made.
    pub(crate) fn tempo(&self) -> f64 {
        self.is_tempo_read.set(true);
        self.tempo
    }

    /// Whether a picture worked out from these asked for the tempo.
    pub(crate) fn is_tempo_read(&self) -> bool {
        self.is_tempo_read.get()
    }
}

#[cfg(test)]
impl PictureInputs<'_> {
    /// What the tests draw a component's data from: the tests' rate, a new song's tempo and Env 2 at its highest.
    pub(crate) fn testing(part: &Data) -> PictureInputs<'_> {
        let at = DrawnAt { rate: crate::dsp::testing::RATE, tempo: crate::dsp::FIRST_TEMPO };
        PictureInputs::new(part, at, 1.0)
    }
}

/// A picture: its two axes and its curves.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub across: PictureAxis,
    pub up: PictureAxis,
    pub curves: Vec<PictureCurve>,
}

/// One axis of a picture: what it measures, the unit of its numbers, its ends, and whether equal distances on it are
/// equal differences or equal ratios.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PictureAxis {
    pub heading: &'static str,
    pub unit: AxisUnit,
    pub low: f64,
    pub high: f64,
    pub growth: Growth,
}

/// The unit of an axis's numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AxisUnit {
    Hertz,
    Decibels,
    Seconds,
    /// A share of full scale, 1 the loudest sample.
    FullScale,
    Cents,
    Semitones,
    TurnsASecond,
}

impl AxisUnit {
    /// The unit's word in a written picture.
    pub const fn word(self) -> &'static str {
        match self {
            AxisUnit::Hertz => constants::HERTZ,
            AxisUnit::Decibels => constants::DECIBELS,
            AxisUnit::Seconds => constants::SECONDS,
            AxisUnit::FullScale => constants::FULL_SCALE,
            AxisUnit::Cents => constants::CENTS,
            AxisUnit::Semitones => constants::SEMITONES,
            AxisUnit::TurnsASecond => constants::TURNS_A_SECOND,
        }
    }
}

/// One curve of a picture: its name, empty where the picture has only one; how its points are drawn; and its points,
/// each a place across and a place up.
#[derive(Clone, Debug, PartialEq)]
pub struct PictureCurve {
    pub label: &'static str,
    pub marks: CurveMarks,
    pub points: Vec<(f64, f64)>,
}

/// How a curve's points are drawn: joined by a line, each a bar of its own from the bottom of the picture, each a mark
/// joined to no other, as a piece of a path over a plane, whose every part is drawn as wide as it is high, or each a
/// ring at a place on that plane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurveMarks {
    Line,
    Bars,
    Marks,
    Path,
    Ring,
}

impl CurveMarks {
    /// The marks' word in a written picture.
    pub const fn word(self) -> &'static str {
        match self {
            CurveMarks::Line => constants::LINE,
            CurveMarks::Bars => constants::BARS,
            CurveMarks::Marks => constants::MARKS,
            CurveMarks::Path => constants::PATH,
            CurveMarks::Ring => constants::RING,
        }
    }
}

/// How many points a curve over time or level has, and how many frequencies a response is worked out at.
pub(crate) const CURVE_POINTS: usize = 240;
pub(crate) const RESPONSE_POINTS: usize = 192;
/// The ends of hearing, which every axis of frequency runs between, in hertz.
const LOWEST_HEARD: f64 = 20.0;
const HIGHEST_HEARD: f64 = 20_000.0;

/// The axes of a curve from each level that goes into a component to the level that comes out, limited to full scale or
/// up to twice it, where a component's loudness is matched after its curve.
pub(crate) const LEVEL_IN: PictureAxis =
    PictureAxis::even(text::MSG_SOUND_IN, AxisUnit::FullScale, -1.0, 1.0);
pub(crate) const LEVEL_OUT: PictureAxis =
    PictureAxis::even(text::MSG_SOUND_OUT, AxisUnit::FullScale, -1.0, 1.0);
pub(crate) const LEVEL_OUT_PAST_FULL: PictureAxis =
    PictureAxis::even(text::MSG_SOUND_OUT, AxisUnit::FullScale, -2.0, 2.0);

/// The axis of frequency, over hearing, each octave as wide as the next.
pub const FREQUENCY: PictureAxis = PictureAxis {
    heading: text::MSG_FREQUENCY,
    unit: AxisUnit::Hertz,
    low: LOWEST_HEARD,
    high: HIGHEST_HEARD,
    growth: Growth::Logarithmic,
};

impl PictureAxis {
    /// An axis on which equal distances are equal differences.
    pub(crate) const fn even(
        heading: &'static str,
        unit: AxisUnit,
        low: f64,
        high: f64,
    ) -> PictureAxis {
        PictureAxis { heading, unit, low, high, growth: Growth::Even }
    }

    /// The axis of time, from a start to some seconds after it.
    pub(crate) const fn time(seconds: f64) -> PictureAxis {
        PictureAxis::even(text::MSG_TIME, AxisUnit::Seconds, 0.0, seconds)
    }

    /// The axis of a level in decibels.
    pub(crate) const fn decibels(low: f64, high: f64) -> PictureAxis {
        PictureAxis::even(text::MSG_LEVEL, AxisUnit::Decibels, low, high)
    }

    /// The axis of a level as a share of full scale.
    pub(crate) const fn level(low: f64, high: f64) -> PictureAxis {
        PictureAxis::even(text::MSG_LEVEL, AxisUnit::FullScale, low, high)
    }

    /// The axis of a wave, as far below nothing as above it.
    pub(crate) const fn wave(reach: f64) -> PictureAxis {
        PictureAxis::level(-reach, reach)
    }

    /// A number of values spread evenly on the axis, from its low end to its high.
    pub(crate) fn places(&self, count: usize) -> impl Iterator<Item = f64> {
        let PictureAxis { low, high, growth, .. } = *self;
        (0..count).map(move |place| {
            let along = place as f64 / count.saturating_sub(1).max(1) as f64;
            match growth {
                Growth::Even => low + (high - low) * along,
                Growth::Logarithmic => low * (high / low).powf(along),
            }
        })
    }

    /// How far along the axis a value on it is, from 0 at its low end to 1 at its high.
    pub fn share(&self, value: f64) -> f64 {
        let PictureAxis { low, high, growth, .. } = *self;
        match growth {
            Growth::Even => (value - low) / (high - low),
            Growth::Logarithmic => (value / low).ln() / (high / low).ln(),
        }
    }

    /// Whether a value is on the axis.
    pub fn contains(&self, value: f64) -> bool {
        (self.low..=self.high).contains(&value)
    }
}

impl Picture {
    /// A picture of some curves, each point limited to the picture's axes, as a drawing is cut off at its edge.
    pub(crate) fn new(across: PictureAxis, up: PictureAxis, curves: Vec<PictureCurve>) -> Picture {
        let mut picture = Picture { across, up, curves };
        for (place, height) in picture.curves.iter_mut().flat_map(|curve| &mut curve.points) {
            *place = place.clamp(across.low, across.high);
            *height = height.clamp(up.low, up.high);
        }
        picture
    }
}

impl PictureCurve {
    /// A line through some points.
    pub(crate) fn line(label: &'static str, points: Vec<(f64, f64)>) -> PictureCurve {
        PictureCurve { label, marks: CurveMarks::Line, points }
    }

    /// A line through what a function gives at a number of places spread evenly on an axis.
    pub(crate) fn along(
        label: &'static str,
        axis: &PictureAxis,
        count: usize,
        mut value: impl FnMut(f64) -> f64,
    ) -> PictureCurve {
        PictureCurve::line(label, axis.places(count).map(|place| (place, value(place))).collect())
    }

    /// A bar at each of some points.
    pub(crate) fn bars(label: &'static str, points: Vec<(f64, f64)>) -> PictureCurve {
        PictureCurve { marks: CurveMarks::Bars, ..PictureCurve::line(label, points) }
    }

    /// A mark at each of some points.
    pub(crate) fn marks(label: &'static str, points: Vec<(f64, f64)>) -> PictureCurve {
        PictureCurve { marks: CurveMarks::Marks, ..PictureCurve::line(label, points) }
    }

    /// A piece of a path over a plane.
    pub(crate) fn path(label: &'static str, points: Vec<(f64, f64)>) -> PictureCurve {
        PictureCurve { marks: CurveMarks::Path, ..PictureCurve::line(label, points) }
    }

    /// A ring at a place on a plane.
    pub(crate) fn ring(label: &'static str, place: (f64, f64)) -> PictureCurve {
        PictureCurve { marks: CurveMarks::Ring, ..PictureCurve::line(label, vec![place]) }
    }
}
