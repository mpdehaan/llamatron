// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pictures of the parts of a built-in sound, such as a filter's response, as every front end draws them: each
//! curve's points and the marks along the foot, placed on a square of whole numbers.

use llamatron_strings::synths::{
    MSG_HUNDRED_HERTZ_MARK, MSG_MILLISECONDS_SHOWN, MSG_SECONDS_SHOWN, MSG_TEN_KILOHERTZ_MARK,
    MSG_THOUSAND_HERTZ_MARK,
};
use llamatron_strings::{fill, named};
use llamatron_synthesis::pictures::{
    text, AxisUnit, CurveMarks, HeadedPicture, Picture, PictureAxis, PictureCurve,
};
use serde::Serialize;
use ts_rs::TS;

/// The parts a picture's width and its height are counted in.
pub const PART_PICTURE_SIDE: u16 = 2000;

/// The frequencies marked, in hertz.
const FREQUENCY_MARKS: [(f64, &str); 3] = [
    (100.0, MSG_HUNDRED_HERTZ_MARK),
    (1_000.0, MSG_THOUSAND_HERTZ_MARK),
    (10_000.0, MSG_TEN_KILOHERTZ_MARK),
];
/// The times apart that marks of time may be, in milliseconds, the most marks that a picture has, and from how many
/// milliseconds apart they are written in seconds.
const TIMES_APART: [u32; 14] =
    [1, 2, 5, 10, 20, 50, 100, 200, 500, 1_000, 2_000, 5_000, 10_000, 20_000];
const MOST_TIME_MARKS: f64 = 6.0;
const LEAST_IN_SECONDS: u32 = 500;
const MILLISECONDS_A_SECOND: f64 = 1_000.0;
/// How far past the end of the axis a mark may be from rounding, in marks.
const MARK_ROUNDING: f64 = 0.001;

/// A picture of a part: its heading, the height of the line for nothing, its marks and its curves, the last drawn over
/// the others; and whether it is of a path over a plane, drawn as wide as it is high in any room, with no line for
/// nothing.
#[derive(Serialize, TS, Clone, Debug, PartialEq, Eq)]
pub struct PartPicture {
    pub heading: &'static str,
    pub base: u16,
    pub marks: Vec<PartPictureMark>,
    pub curves: Vec<PartCurve>,
    pub is_path: bool,
}

/// A mark along a picture's foot: where it is from the left, and what it says.
#[derive(Serialize, TS, Clone, Debug, PartialEq, Eq)]
pub struct PartPictureMark {
    pub across: u16,
    pub text: String,
}

/// What a curve shows: the part's own sound or movement; or what it is compared with, such as the sound that goes in.
#[derive(Serialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartCurveRole {
    Own,
    Compared,
    Past,
}

/// How a curve's points are drawn: joined by a line; joined, with the room to the picture's foot or to its line for
/// nothing filled; each a bar from the line for nothing; each a mark; or each a ring.
#[derive(Serialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartCurveShape {
    Line,
    FilledToFoot,
    FilledToBase,
    Bars,
    Marks,
    Rings,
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
        let Picture { across, up, curves } = &headed.picture;
        let mut placed = Vec::new();
        for (at, curve) in curves.iter().enumerate() {
            let role = role_of(curve, &curves[at + 1..]);
            placed.push(PartCurve::of(curve, role, (across, up)));
        }
        PartPicture {
            is_path: curves.iter().any(|curve| curve.marks == CurveMarks::Ring),
            heading: headed.heading,
            base: place_down(up, 0.0_f64.clamp(up.low, up.high)),
            marks: marks_of(across),
            curves: placed,
        }
    }
}

impl PartCurve {
    /// A curve of a role, placed on its picture's axes.
    fn of(
        curve: &PictureCurve,
        role: PartCurveRole,
        (across, up): (&PictureAxis, &PictureAxis),
    ) -> PartCurve {
        let place =
            |(along, height): &(f64, f64)| (place_across(across, *along), place_down(up, *height));
        PartCurve {
            role,
            shape: shape_of(curve, role, (across, up)),
            points: curve.points.iter().map(place).collect(),
        }
    }
}

/// A value's place on an axis from its low end, in a picture's parts.
fn place_across(axis: &PictureAxis, value: f64) -> u16 {
    (axis.share(value) * f64::from(PART_PICTURE_SIDE)).round() as u16
}

/// A value's place on an axis from its high end, in a picture's parts.
fn place_down(axis: &PictureAxis, value: f64) -> u16 {
    PART_PICTURE_SIDE - place_across(axis, value)
}

/// What a curve shows, by those after it: the last of a picture is its own, as both edges of an outline are and the last
/// piece of a path; and a piece of a path with several after it is one long past.
fn role_of(curve: &PictureCurve, after: &[PictureCurve]) -> PartCurveRole {
    let is_edge = [text::MSG_HIGHEST, text::MSG_LOWEST].contains(&curve.label);
    let is_path = curve.marks == CurveMarks::Path;
    let pieces_after = after.iter().filter(|curve| curve.marks == CurveMarks::Path).count();
    match pieces_after {
        _ if is_edge || after.is_empty() => PartCurveRole::Own,
        0 if is_path => PartCurveRole::Own,
        0 | 1 => PartCurveRole::Compared,
        _ => PartCurveRole::Past,
    }
}

/// How a curve is drawn: a line of the part's own over time or frequency is filled, a level in decibels to the
/// picture's foot and any other to the line for nothing; but for a speed over time, which is no amount of sound.
fn shape_of(
    curve: &PictureCurve,
    role: PartCurveRole,
    (across, up): (&PictureAxis, &PictureAxis),
) -> PartCurveShape {
    let is_filled = role == PartCurveRole::Own
        && matches!(across.unit, AxisUnit::Hertz | AxisUnit::Seconds)
        && up.unit != AxisUnit::TurnsASecond;
    match curve.marks {
        CurveMarks::Bars => PartCurveShape::Bars,
        CurveMarks::Marks => PartCurveShape::Marks,
        CurveMarks::Path => PartCurveShape::Line,
        CurveMarks::Ring => PartCurveShape::Rings,
        CurveMarks::Line if !is_filled => PartCurveShape::Line,
        CurveMarks::Line if up.unit == AxisUnit::Decibels => PartCurveShape::FilledToFoot,
        CurveMarks::Line => PartCurveShape::FilledToBase,
    }
}

/// The marks along an axis of frequency or of time; none along any other.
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
        | AxisUnit::TurnsASecond => Vec::new(),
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
