// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pictures of the parts of a built-in sound, such as a filter's response, as every front end draws them: how each
//! is drawn, its curves' points, the lines behind them, the points marked on it and the marks along the foot, placed on
//! a square of whole numbers; and where the note that sounds now is on them.

use llamatron_math::constants::units::PAIR;
use llamatron_model::fields::shown_numbers::shown_number;
use llamatron_strings::synths::{
    MSG_HUNDRED_HERTZ_MARK, MSG_MILLISECONDS_SHOWN, MSG_SECONDS_SHOWN, MSG_TEN_KILOHERTZ_MARK,
    MSG_THOUSAND_HERTZ_MARK,
};
use llamatron_strings::{fill, named};
use llamatron_synthesis::pictures::movement::PictureMoment;
use llamatron_synthesis::pictures::{
    AxisUnit, CurveMarks, HeadedPicture, Picture, PictureAxis, PictureCurve, PictureKind,
    PicturePoint, PictureRoom, PictureText, TextValue,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// The parts a picture's width and its height are counted in.
pub const PART_PICTURE_SIDE: u16 = 2000;

/// The frequencies marked, in hertz, those between the tens with no text.
const FREQUENCY_MARKS: [(f64, &str); 8] = [
    (50.0, ""),
    (100.0, MSG_HUNDRED_HERTZ_MARK),
    (200.0, ""),
    (500.0, ""),
    (1_000.0, MSG_THOUSAND_HERTZ_MARK),
    (2_000.0, ""),
    (5_000.0, ""),
    (10_000.0, MSG_TEN_KILOHERTZ_MARK),
];
/// The marks with no text along an axis that is neither of frequency nor of time: its quarters.
const QUARTERS: [f64; 3] = [0.25, 0.5, 0.75];
/// How far apart the lines of level behind an axis of decibels are, for one that shows as much above nothing as under
/// it and for any other.
const EVEN_LEVELS_APART: f64 = 6.0;
const LEVELS_APART: f64 = 12.0;
/// How long the sounds of a kit are drawn over together, in seconds: a longer one is drawn as wide as this.
const KIT_SECONDS: f64 = 0.6;
/// How many digits a time on a picture has after its point where it is written in seconds.
const SECONDS_ROUNDING: f64 = 10.0;
/// The times apart that marks of time may be, in milliseconds, the most marks that a picture has, and from how many
/// milliseconds apart they are written in seconds.
const TIMES_APART: [u32; 14] =
    [1, 2, 5, 10, 20, 50, 100, 200, 500, 1_000, 2_000, 5_000, 10_000, 20_000];
const MOST_TIME_MARKS: f64 = 6.0;
const LEAST_IN_SECONDS: u32 = 500;
const MILLISECONDS_A_SECOND: f64 = 1_000.0;
/// How far past the end of the axis a mark may be from rounding, in marks.
const MARK_ROUNDING: f64 = 0.001;

/// A picture of a part: its heading; how it is drawn, and at which of the part's two places; the height of the line for
/// nothing, where it is inside the picture, and of the other lines of level; its marks and its curves, the last drawn
/// over the others; the points marked on it; what is written at its foot; and how much of a kit's common time it lasts,
/// in the parts of a picture's width, all of it for any other.
#[derive(Serialize, TS, Clone, Debug, PartialEq, Eq)]
pub struct PartPicture {
    pub heading: &'static str,
    pub kind: PartPictureKind,
    pub is_on_tile: bool,
    pub is_in_panel: bool,
    pub base: Option<u16>,
    pub levels: Vec<u16>,
    pub marks: Vec<PartPictureMark>,
    pub curves: Vec<PartCurve>,
    pub points: Vec<PartPicturePoint>,
    pub caption: Option<String>,
    pub time_share: u16,
}

/// How a picture's curves are drawn together: over one another; one behind another, the first at the back; mirrored
/// about the middle, as bands; as the bars of echoes; as the two edges of an outline; or as a path, drawn as wide as it
/// is high, that a point goes along once in some milliseconds.
#[derive(Serialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(tag = "kind", content = "round_milliseconds")]
pub enum PartPictureKind {
    Curves,
    Surface,
    Bands,
    Echoes,
    Outline,
    Path(u32),
}

/// A mark along a picture's foot: where it is from the left, and what it says, empty for one that is only a line.
#[derive(Serialize, TS, Clone, Debug, PartialEq, Eq)]
pub struct PartPictureMark {
    pub across: u16,
    pub text: String,
}

/// A point marked on a picture: its place from the picture's left and from its top, and what is written beside it.
#[derive(Serialize, TS, Clone, Debug, PartialEq, Eq)]
pub struct PartPicturePoint {
    pub across: u16,
    pub down: u16,
    pub text: String,
}

/// What a curve shows: the part's own sound or movement; what it is compared with, such as the sound that goes in; or
/// one of the several that a movement passes through.
#[derive(Serialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartCurveRole {
    Own,
    Compared,
    Passed,
}

/// How a curve's points are drawn: joined by a line; joined, with the room to the picture's foot or to its line for
/// nothing filled; each a bar from the foot; or each a mark.
#[derive(Serialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartCurveShape {
    Line,
    FilledToFoot,
    FilledToBase,
    Bars,
    Marks,
}

/// Where the note that sounds now is on one of a part's pictures, by the picture's place among them: at a point; on a
/// curve of its own with a point and what the point says; or at one of the picture's curves.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct PartPictureMoment {
    pub picture: usize,
    pub point: Option<(u16, u16)>,
    pub text: Option<String>,
    pub curve: Vec<(u16, u16)>,
    pub row: Option<usize>,
}

/// A curve of a picture: its points in order, each a place from the picture's left and one from its top.
#[derive(Serialize, TS, Clone, Debug, PartialEq, Eq)]
pub struct PartCurve {
    pub role: PartCurveRole,
    pub shape: PartCurveShape,
    pub points: Vec<(u16, u16)>,
}

impl PartPicture {
    /// A picture worked out by its component, placed.
    pub(crate) fn of(headed: &HeadedPicture) -> PartPicture {
        let picture = &headed.picture;
        let axes = &PlacedAxes::of(picture);
        let count = picture.curves.len();
        let placed = |(at, curve)| axes.curve(curve, role_of(at, count));
        let mut curves: Vec<PartCurve> = axes.unmoved_line(picture.kind).into_iter().collect();
        curves.extend(picture.curves.iter().enumerate().map(placed));
        let point = |point: &PicturePoint| {
            let (across, down) = axes.place(&point.place);
            PartPicturePoint { across, down, text: shown_text(&point.text) }
        };
        PartPicture {
            heading: headed.heading,
            kind: kind_of(picture.kind),
            is_on_tile: picture.room != PictureRoom::Panel,
            is_in_panel: picture.room != PictureRoom::Tile,
            base: axes.base(),
            levels: axes.levels(),
            marks: marks_of(&axes.across),
            curves,
            points: picture.points.iter().map(point).collect(),
            caption: picture.caption.as_ref().map(shown_text),
            time_share: time_share(picture),
        }
    }

    /// Where a sounding note is on a picture, placed.
    pub(crate) fn placed_moment(
        (at, moment): (usize, PictureMoment),
        picture: &Picture,
    ) -> PartPictureMoment {
        let axes = PlacedAxes::of(picture);
        let nowhere = PartPictureMoment {
            picture: at,
            point: None,
            text: None,
            curve: Vec::new(),
            row: None,
        };
        match moment {
            PictureMoment::Point(point) => {
                PartPictureMoment { point: Some(axes.place(&point)), ..nowhere }
            }
            PictureMoment::Curve { points, cutoff } => PartPictureMoment {
                point: Some(axes.place(&cutoff.place)),
                text: Some(shown_text(&cutoff.text)),
                curve: points.iter().map(|point| axes.place(point)).collect(),
                ..nowhere
            },
            PictureMoment::Row(row) => PartPictureMoment { row: Some(row), ..nowhere },
        }
    }
}

/// The two axes that a picture is placed on.
struct PlacedAxes {
    across: PictureAxis,
    up: PictureAxis,
}

impl PlacedAxes {
    /// A picture's axes, that of a wave or an outline only as far as its own peak, so that a quiet one is seen.
    fn of(picture: &Picture) -> PlacedAxes {
        let Picture { across, up, curves, .. } = picture;
        let is_wave = across.unit == AxisUnit::Seconds && up.unit == AxisUnit::FullScale;
        let heights = curves.iter().flat_map(|curve| &curve.points).map(|(_, up)| up.abs());
        let peak = heights.fold(0.0, f64::max);
        let up = match is_even(up) && is_wave && peak > 0.0 {
            true => PictureAxis { low: -peak, high: peak, ..*up },
            false => *up,
        };
        PlacedAxes { across: *across, up }
    }

    fn place(&self, (along, height): &(f64, f64)) -> (u16, u16) {
        (place_across(&self.across, *along), place_down(&self.up, *height))
    }

    /// A curve of a role, placed.
    fn curve(&self, curve: &PictureCurve, role: PartCurveRole) -> PartCurve {
        let shape = match curve.marks {
            CurveMarks::Bars => PartCurveShape::Bars,
            CurveMarks::Marks => PartCurveShape::Marks,
            CurveMarks::Line if role != PartCurveRole::Own => PartCurveShape::Line,
            CurveMarks::Line if is_even(&self.up) => PartCurveShape::FilledToBase,
            CurveMarks::Line => PartCurveShape::FilledToFoot,
        };
        let points = curve.points.iter().map(|point| self.place(point)).collect();
        PartCurve { role, shape, points }
    }

    /// The height of the line for nothing, where it is between the picture's edges.
    fn base(&self) -> Option<u16> {
        let is_inside = self.up.low < 0.0 && self.up.high > 0.0;
        is_inside.then(|| place_down(&self.up, 0.0))
    }

    /// The heights of the other lines of level: those of an axis of decibels that shows some above nothing.
    fn levels(&self) -> Vec<u16> {
        if self.up.unit != AxisUnit::Decibels || self.base().is_none() {
            return Vec::new();
        }
        let apart = if is_even(&self.up) { EVEN_LEVELS_APART } else { LEVELS_APART };
        let (first, last) = ((self.up.low / apart) as i32 + 1, (self.up.high / apart) as i32);
        let numbers = (first..last).filter(|number| *number != 0);
        numbers.map(|number| place_down(&self.up, f64::from(number) * apart)).collect()
    }

    /// The line of a sound that comes out as it goes in, behind the curve of a level from what goes in to what comes
    /// out.
    fn unmoved_line(&self, kind: PictureKind) -> Option<PartCurve> {
        let is_from_level_to_level = kind == PictureKind::Curves
            && [self.across, self.up]
                .iter()
                .all(|axis| axis.unit == AxisUnit::FullScale && is_even(axis));
        let ends = [self.across.low, self.across.high];
        is_from_level_to_level.then(|| PartCurve {
            role: PartCurveRole::Compared,
            shape: PartCurveShape::Line,
            points: ends.map(|level| self.place(&(level, level))).to_vec(),
        })
    }
}

/// Whether an axis shows as much above nothing as under it.
fn is_even(axis: &PictureAxis) -> bool {
    axis.low == -axis.high
}

fn kind_of(kind: PictureKind) -> PartPictureKind {
    match kind {
        PictureKind::Curves => PartPictureKind::Curves,
        PictureKind::Surface => PartPictureKind::Surface,
        PictureKind::Bands => PartPictureKind::Bands,
        PictureKind::Echoes => PartPictureKind::Echoes,
        PictureKind::Outline => PartPictureKind::Outline,
        PictureKind::Path { round_seconds } => {
            PartPictureKind::Path((round_seconds * MILLISECONDS_A_SECOND) as u32)
        }
    }
}

/// How much of a kit's common time a sound's outline lasts, in the parts of a picture's width; all of it for any other
/// picture.
fn time_share(picture: &Picture) -> u16 {
    let seconds =
        if picture.kind == PictureKind::Outline { picture.across.high } else { KIT_SECONDS };
    ((seconds / KIT_SECONDS).min(1.0) * f64::from(PART_PICTURE_SIDE)).round() as u16
}

/// A text of a picture with its value filled in.
fn shown_text(text: &PictureText) -> String {
    let value = match &text.value {
        TextValue::Setting(format, number) => shown_number(format, *number),
        TextValue::Seconds(seconds) => shown_seconds(*seconds),
    };
    named(text.text, &[(fill::VALUE, value.as_str().into())])
}

/// A time as a picture writes it: a short one in whole milliseconds, a longer one in seconds to a tenth.
fn shown_seconds(seconds: f64) -> String {
    if seconds < 1.0 {
        let milliseconds = (seconds * MILLISECONDS_A_SECOND).round() as i64;
        return named(MSG_MILLISECONDS_SHOWN, &[(fill::NUMBER, milliseconds.into())]);
    }
    let rounded = (seconds * SECONDS_ROUNDING).round() / SECONDS_ROUNDING;
    named(MSG_SECONDS_SHOWN, &[(fill::NUMBER, rounded.to_string().as_str().into())])
}

/// A value's place on an axis from its low end, in a picture's parts.
fn place_across(axis: &PictureAxis, value: f64) -> u16 {
    (axis.share(value) * f64::from(PART_PICTURE_SIDE)).round() as u16
}

/// A value's place on an axis from its high end, in a picture's parts.
fn place_down(axis: &PictureAxis, value: f64) -> u16 {
    PART_PICTURE_SIDE - place_across(axis, value)
}

/// What a curve shows, by its place among a picture's: the last is the part's own, the other of two is what it is
/// compared with, and the others of several are what a movement passes through.
fn role_of(at: usize, count: usize) -> PartCurveRole {
    match count - at {
        1 => PartCurveRole::Own,
        _ if count == PAIR => PartCurveRole::Compared,
        _ => PartCurveRole::Passed,
    }
}

/// The marks along an axis of frequency or of time, and lines at the quarters of any other.
pub(crate) fn marks_of(axis: &PictureAxis) -> Vec<PartPictureMark> {
    match axis.unit {
        AxisUnit::Hertz => {
            let mark = |(hertz, text): &(f64, &str)| PartPictureMark {
                across: place_across(axis, *hertz),
                text: (*text).to_string(),
            };
            FREQUENCY_MARKS.iter().filter(|(hertz, _)| axis.contains(*hertz)).map(mark).collect()
        }
        AxisUnit::Seconds => time_marks(axis),
        AxisUnit::Decibels
        | AxisUnit::FullScale
        | AxisUnit::Cents
        | AxisUnit::Semitones
        | AxisUnit::TurnsASecond => {
            let place = |share: f64| (share * f64::from(PART_PICTURE_SIDE)) as u16;
            let mark = |share| PartPictureMark { across: place(share), text: String::new() };
            QUARTERS.map(mark).to_vec()
        }
    }
}

/// The marks of an axis of time that starts at nothing, as close as fits the most that a picture has.
fn time_marks(axis: &PictureAxis) -> Vec<PartPictureMark> {
    let milliseconds = axis.high * MILLISECONDS_A_SECOND;
    let marks_at = |apart: u32| milliseconds / f64::from(apart);
    let Some(apart) = TIMES_APART.into_iter().find(|apart| marks_at(*apart) <= MOST_TIME_MARKS)
    else {
        return Vec::new();
    };
    let mark = |number: u32| {
        let time = number * apart;
        let seconds = f64::from(time) / MILLISECONDS_A_SECOND;
        let text = if apart < LEAST_IN_SECONDS {
            named(MSG_MILLISECONDS_SHOWN, &[(fill::NUMBER, i64::from(time).into())])
        } else {
            named(MSG_SECONDS_SHOWN, &[(fill::NUMBER, seconds.to_string().as_str().into())])
        };
        PartPictureMark { across: place_across(axis, seconds.min(axis.high)), text }
    };
    (1..=(marks_at(apart) + MARK_ROUNDING) as u32).map(mark).collect()
}

#[cfg(test)]
mod tests {
    use llamatron_synthesis::pictures::DrawnAt;
    use llamatron_synthesis::synth::oscillators;

    use super::*;

    const AT: DrawnAt = DrawnAt { rate: 48_000.0, tempo: 120.0 };

    /// The placed pictures of the first preset of a type, each part's one after another.
    fn first_presets_pictures(kind: &str) -> Vec<PartPicture> {
        let preset = oscillators::presets(kind).first().expect("a preset");
        let parts = preset.sound().drawn_parts();
        let pictures = parts.iter().flat_map(|part| part.pictures(AT));
        pictures.map(|headed| PartPicture::of(&headed)).collect()
    }

    /// Every type's first preset is placed inside its pictures, each curve from left to right, no two marks of a
    /// picture at one place.
    #[test]
    fn every_picture_is_inside_its_square_from_left_to_right() {
        for entry in oscillators::REGISTRY {
            for picture in first_presets_pictures(entry.name) {
                let named = format!("{}, {}", entry.name, picture.heading);
                for curve in &picture.curves {
                    let is_inside =
                        |(across, down): &(u16, u16)| *across.max(down) <= PART_PICTURE_SIDE;
                    assert!(curve.points.iter().all(is_inside), "{named}");
                }
                let places = picture.marks.iter().map(|mark| mark.across);
                assert!(
                    places.is_sorted_by(|one, next| one < next),
                    "{named}: {:?}",
                    picture.marks
                );
            }
        }
    }
}
