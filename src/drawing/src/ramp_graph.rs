// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The graph of a ramp in and a ramp out over the bars that an object plays, as every front end draws it: its line, the
//! squares at the ends of its ramps with the levels they ramp from and to, the levels up its side and the bars along its
//! foot, placed on a square of whole numbers.

use llamatron_core::editing::ramp_graph::LevelSpacing;
use llamatron_math::constants::units::UNCHANGED_PERCENT;
use llamatron_math::Rational;
use llamatron_model::objects::choices::placed_ramps::{PlacedRamp, PlacedRamps};
use llamatron_strings::shown;
use llamatron_synthesis::dsp::{fade_decibels, QUIETEST_FADE_DECIBELS};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::part_picture::{PartPictureMark, PART_PICTURE_SIDE};
use crate::text::cell_width;

/// The least room that a front end gives the graph's line, in columns and lines of text, by which the texts beside its
/// squares are placed.
pub const RAMP_GRAPH_COLUMNS: u32 = 30;
pub const RAMP_GRAPH_LINES: u32 = 8;

/// The percent of a level that no ramp changes.
const FULL: i64 = UNCHANGED_PERCENT;
/// How many pieces the line of a ramp is drawn in.
const PIECES: i128 = 16;
/// How far apart two heights may be that are one and the same, worked out in two ways.
const SAME_HEIGHT: f64 = 1.0e-9;
/// How far a text beside a square is from it, in columns, and how far apart its places are that are tried, in columns
/// and in lines.
const TEXT_GAP: f64 = 1.2;
const COLUMN_STEP: f64 = 1.0;
const LINE_STEP: f64 = 0.25;
/// How many columns to the side of its square a text is tried at, and how many of them are as far as a line is.
const COLUMNS_TRIED: u32 = 24;
const COLUMNS_A_LINE: f64 = 2.0;
/// Half the height of a text with the room about it, in lines.
const HALF_TEXT: f64 = 0.7;

/// The levels up the side of a graph of a spacing, in percent.
const VOLUME_LEVELS: [i64; 5] = [100, 50, 25, 10, 0];
const VELOCITY_LEVELS: [i64; 3] = [100, 50, 0];
const TEMPO_LEVELS: [i64; 5] = [400, 200, 100, 50, 25];
/// The highest level that a graph of a spacing shows, in its own measure, so that there is a little room over the full
/// level: decibels, percent, and doublings of the full level; and the lowest of the doublings, which is 10%.
const HIGHEST_DECIBELS: f64 = 6.0;
const HIGHEST_PERCENT: f64 = 115.0;
const HIGHEST_DOUBLINGS: f64 = 2.3;
const LOWEST_DOUBLINGS: f64 = -3.33;

/// One ramp of a graph: the percent it ramps from or to, over how many bars, and the text of its percent.
#[derive(Clone, Debug, PartialEq)]
pub struct GraphedRamp {
    pub percent: Rational,
    pub over: Rational,
    pub text: String,
}

/// What a graph is of: how many bars the object plays, how many beats each has, and its ramps, each where it ramps.
#[derive(Clone, Debug, PartialEq)]
pub struct GraphedRamps {
    pub bars: Rational,
    pub beats_a_bar: i128,
    pub ramp_in: Option<GraphedRamp>,
    pub ramp_out: Option<GraphedRamp>,
    pub spacing: LevelSpacing,
}

/// A graph as it is drawn: the levels up its side; the bars and the beats along its foot; the points of its line, each
/// a place from the left and one from the top; its squares; and the texts beside them.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct RampPicture {
    pub levels: Vec<RampPictureLevel>,
    pub bars: Vec<PartPictureMark>,
    pub beats: Vec<u16>,
    pub line: Vec<(u16, u16)>,
    pub squares: Vec<RampPictureSquare>,
    pub texts: Vec<RampPictureText>,
}

/// A level up the side of a graph: where it is from the top, its text, and whether it is the full level.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct RampPictureLevel {
    pub down: u16,
    pub text: String,
    pub is_full: bool,
}

/// The place of the square at an end of a ramp.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct RampPictureSquare {
    pub across: u16,
    pub down: u16,
}

/// The text beside a square, on no line: the place of its middle from the top, and of its near end from the left; it runs
/// to the left where `is_leftward`, else to the right.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct RampPictureText {
    pub across: u16,
    pub down: u16,
    pub text: String,
    pub is_leftward: bool,
}

/// A place on a graph: its share of the graph's width from the left, and of its height from the foot.
#[derive(Clone, Copy, Debug, PartialEq)]
struct GraphPlace {
    along: f64,
    height: f64,
}

/// The room of a text on a graph, as shares of the graph.
#[derive(Clone, Copy)]
struct TextRoom {
    left: f64,
    right: f64,
    foot: f64,
    top: f64,
}

/// Which end of the graph a ramp is at.
#[derive(Clone, Copy, PartialEq, Eq)]
enum GraphEnd {
    Start,
    Close,
}

/// An end of a ramp that the line shows: its place, and the text beside it with the end of the graph that it is at.
struct ShownEnd<'a> {
    place: GraphPlace,
    text: Option<(&'a str, GraphEnd)>,
}

/// A percent in the measure that the ramps of a spacing are straight in: decibels of a volume, and the percent itself of
/// anything else.
fn level_of(percent: Rational, spacing: LevelSpacing) -> f64 {
    match spacing {
        LevelSpacing::Decibels => fade_decibels(percent),
        LevelSpacing::Percent | LevelSpacing::Doublings => percent.to_float(),
    }
}

/// The share of the height that a level in that measure is at.
fn height_of(level: f64, spacing: LevelSpacing) -> f64 {
    let share = match spacing {
        LevelSpacing::Decibels => {
            (level - QUIETEST_FADE_DECIBELS) / (HIGHEST_DECIBELS - QUIETEST_FADE_DECIBELS)
        }
        LevelSpacing::Percent => level / HIGHEST_PERCENT,
        LevelSpacing::Doublings => {
            let doublings = (level / FULL as f64).log2();
            (doublings - LOWEST_DOUBLINGS) / (HIGHEST_DOUBLINGS - LOWEST_DOUBLINGS)
        }
    };
    share.clamp(0.0, 1.0)
}

/// A share as a place on the graph's square.
fn placed(share: f64) -> u16 {
    (share * f64::from(PART_PICTURE_SIDE)).round() as u16
}

/// A share of the height as a place from the top.
fn placed_down(height: f64) -> u16 {
    placed(1.0 - height)
}

impl GraphPlace {
    fn placed(self) -> (u16, u16) {
        (placed(self.along), placed_down(self.height))
    }
}

impl GraphedRamps {
    /// The graph drawn: the levels alone, with no line, where the object plays nothing.
    pub fn picture(&self) -> RampPicture {
        let levels = self.levels();
        if self.bars <= Rational::ZERO {
            return RampPicture {
                levels,
                bars: Vec::new(),
                beats: Vec::new(),
                line: Vec::new(),
                squares: Vec::new(),
                texts: Vec::new(),
            };
        }
        let ramps = self.placed_ramps();
        let line = self.line(&ramps);
        RampPicture {
            levels,
            bars: self.numbered_bars(),
            beats: self.beats(),
            squares: self.squares(&ramps),
            texts: self.texts(&ramps, &line),
            line: line.iter().map(|place| place.placed()).collect(),
        }
    }

    /// The levels up the side, from the highest.
    fn levels(&self) -> Vec<RampPictureLevel> {
        let percents: &[i64] = match self.spacing {
            LevelSpacing::Decibels => &VOLUME_LEVELS,
            LevelSpacing::Percent => &VELOCITY_LEVELS,
            LevelSpacing::Doublings => &TEMPO_LEVELS,
        };
        let level = |percent: &i64| RampPictureLevel {
            down: placed_down(self.height_of_percent(Rational::whole((*percent).into()))),
            text: shown::percent(*percent),
            is_full: *percent == FULL,
        };
        percents.iter().map(level).collect()
    }

    fn full_level(&self) -> f64 {
        level_of(Rational::whole(FULL.into()), self.spacing)
    }

    fn height_of_percent(&self, percent: Rational) -> f64 {
        height_of(level_of(percent, self.spacing), self.spacing)
    }

    /// The ramps placed over the bars, in the measure that they are straight in. The ramp out's last level lasts past the
    /// last bar's end, so that the line has it there.
    fn placed_ramps(&self) -> PlacedRamps<f64> {
        let full = self.full_level();
        let level = |ramp: &GraphedRamp| level_of(ramp.percent, self.spacing);
        let ramp_in = self.ramp_in.as_ref().map(|ramp| PlacedRamp {
            begins: Rational::ZERO,
            ends: ramp.over,
            from: level(ramp),
            to: full,
            lasts_until: ramp.over,
        });
        let ramp_out = self.ramp_out.as_ref().map(|ramp| PlacedRamp {
            begins: self.bars - ramp.over,
            ends: self.bars,
            from: full,
            to: level(ramp),
            lasts_until: self.bars + Rational::whole(1),
        });
        PlacedRamps::new(ramp_in, ramp_out, full)
    }

    /// The place of the line at a time.
    fn place(&self, ramps: &PlacedRamps<f64>, time: Rational) -> GraphPlace {
        let level = ramps.level_at(time).unwrap_or_else(|| self.full_level());
        let along = (time / self.bars).to_float();
        GraphPlace { along, height: height_of(level, self.spacing) }
    }

    /// The places of the line, from each time at which it turns to the next.
    fn line(&self, ramps: &PlacedRamps<f64>) -> Vec<GraphPlace> {
        let mut times = ramps.turning_times();
        times.retain(|time| *time > Rational::ZERO && *time < self.bars);
        times.insert(0, Rational::ZERO);
        times.push(self.bars);
        let mut line = Vec::new();
        for (from, to) in times.iter().zip(times.iter().skip(1)) {
            let pieces = if ramps.level_at(*from).is_some() { PIECES } else { 1 };
            let time = |piece: i128| *from + (*to - *from) * Rational::new(piece, pieces);
            line.extend((0..=pieces).map(|piece| self.place(ramps, time(piece))));
        }
        line
    }

    /// The outer end of each ramp and its end at the full level that the line goes through, the ramp in's first, each with
    /// the text beside it where it is the outer one.
    fn shown_ends(&self, ramps: &PlacedRamps<f64>) -> Vec<ShownEnd<'_>> {
        let full = Rational::whole(FULL.into());
        let of_in = self.ramp_in.iter().flat_map(|ramp| {
            let text = Some((ramp.text.as_str(), GraphEnd::Start));
            [(Rational::ZERO, ramp.percent, text), (ramp.over, full, None)]
        });
        let of_out = self.ramp_out.iter().flat_map(|ramp| {
            let text = Some((ramp.text.as_str(), GraphEnd::Close));
            [(self.bars - ramp.over, full, None), (self.bars, ramp.percent, text)]
        });
        let ends = of_in.chain(of_out);
        let shown = ends.filter_map(|(time, percent, text)| {
            let place = self.place(ramps, time);
            let is_on_line = (place.height - self.height_of_percent(percent)).abs() < SAME_HEIGHT;
            let is_shown = is_on_line && time >= Rational::ZERO && time <= self.bars;
            is_shown.then_some(ShownEnd { place, text })
        });
        shown.collect()
    }

    /// The square at each end of each ramp that the line shows.
    fn squares(&self, ramps: &PlacedRamps<f64>) -> Vec<RampPictureSquare> {
        let square = |end: ShownEnd<'_>| {
            let (across, down) = end.place.placed();
            RampPictureSquare { across, down }
        };
        self.shown_ends(ramps).into_iter().map(square).collect()
    }

    /// The text beside the first square of the ramp in and the last of the ramp out, off the line and off each other.
    fn texts(&self, ramps: &PlacedRamps<f64>, line: &[GraphPlace]) -> Vec<RampPictureText> {
        let mut taken: Vec<TextRoom> = Vec::new();
        let mut texts = Vec::new();
        for shown in self.shown_ends(ramps) {
            let Some((text, end)) = shown.text else { continue };
            let is_free = |room: &TextRoom| {
                !room.is_crossed_by(line) && !taken.iter().any(|other| other.meets(room))
            };
            let rooms = TextRoom::beside(shown.place, cell_width(text), end);
            let Some(room) = rooms.into_iter().find(is_free) else { continue };
            taken.push(room);
            let is_leftward = end == GraphEnd::Close;
            texts.push(RampPictureText {
                across: placed(if is_leftward { room.right } else { room.left }),
                down: placed_down((room.foot + room.top) / 2.0),
                text: text.to_string(),
                is_leftward,
            });
        }
        texts
    }

    /// How many bars apart the numbers along the foot are: twice as far each time that they would run into each other.
    fn bars_apart(&self) -> i128 {
        let columns_each = cell_width(&self.bars.floor().to_string()) as i128 + 1;
        let most = Rational::new(RAMP_GRAPH_COLUMNS.into(), columns_each);
        let mut apart = 1;
        while self.bars / Rational::whole(apart) > most {
            apart *= 2;
        }
        apart
    }

    /// The bars along the foot by their numbers, counted from 0.
    fn numbered_bars(&self) -> Vec<PartPictureMark> {
        let apart = self.bars_apart();
        let mark = |number: i128| PartPictureMark {
            across: placed((Rational::whole(number) / self.bars).to_float()),
            text: number.to_string(),
        };
        (0..=self.bars.floor() / apart).map(|place| mark(place * apart)).collect()
    }

    /// The beats between the bars, where every bar is numbered.
    fn beats(&self) -> Vec<u16> {
        if self.bars_apart() > 1 {
            return Vec::new();
        }
        let beats = Rational::whole(self.beats_a_bar) * self.bars;
        let between = (1..beats.ceil()).filter(|beat| beat % self.beats_a_bar != 0);
        between.map(|beat| placed((Rational::whole(beat) / beats).to_float())).collect()
    }
}

impl TextRoom {
    fn is_crossed_by(&self, line: &[GraphPlace]) -> bool {
        line.iter().zip(line.iter().skip(1)).any(|(from, to)| {
            let (left, right) = (from.along.max(self.left), to.along.min(self.right));
            if left > right {
                return false;
            }
            let rise = (to.height - from.height) / (to.along - from.along).max(f64::MIN_POSITIVE);
            let height_at = |along: f64| from.height + rise * (along - from.along);
            let (one, other) = match from.along < to.along {
                true => (height_at(left), height_at(right)),
                false => (from.height, to.height),
            };
            one.min(other) < self.top && one.max(other) > self.foot
        })
    }

    /// The rooms that a text of some columns may have beside a square, the closest first, under it before over it.
    fn beside(square: GraphPlace, columns: usize, end: GraphEnd) -> Vec<TextRoom> {
        let column = 1.0 / f64::from(RAMP_GRAPH_COLUMNS);
        let line = 1.0 / f64::from(RAMP_GRAPH_LINES);
        let width = columns as f64 * column;
        let mut tried = Vec::new();
        let steps = (f64::from(RAMP_GRAPH_LINES) / LINE_STEP) as i32;
        for to_side in (0..COLUMNS_TRIED).map(|step| f64::from(step) * COLUMN_STEP) {
            for step in -steps..=steps {
                let up = f64::from(step) * LINE_STEP;
                let gap = (TEXT_GAP + to_side) * column;
                let left = match end {
                    GraphEnd::Start => square.along + gap,
                    GraphEnd::Close => square.along - gap - width,
                };
                let middle = square.height + up * line;
                let half = HALF_TEXT * line;
                let room =
                    TextRoom { left, right: left + width, foot: middle - half, top: middle + half };
                if room.is_inside() {
                    tried.push((up.abs() + to_side / COLUMNS_A_LINE, room));
                }
            }
        }
        tried.sort_by(|(one, _), (other, _)| one.total_cmp(other));
        tried.into_iter().map(|(_, room)| room).collect()
    }

    fn is_inside(&self) -> bool {
        self.left >= 0.0 && self.right <= 1.0 && self.foot >= 0.0 && self.top <= 1.0
    }

    fn meets(&self, other: &TextRoom) -> bool {
        self.left < other.right
            && other.left < self.right
            && self.foot < other.top
            && other.foot < self.top
    }
}
