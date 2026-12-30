// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The graph of a ramp in and a ramp out over the bars that an object plays, as every front end draws it: its line, the
//! squares at the ends of its ramps with the levels they ramp from and to, the levels up its side and the bars along its
//! foot, placed on a square of whole numbers.

use llamatron_core::editing::ramp_graph::LevelSpacing;
use llamatron_math::constants::units::{PAIR, UNCHANGED_PERCENT};
use llamatron_math::Rational;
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

/// One ramp of a graph: the percent it ramps from or to, over how many bars, whether any of it comes from a level above,
/// and the text of its percent.
#[derive(Clone, Debug, PartialEq)]
pub struct GraphedRamp {
    pub percent: Rational,
    pub over: Rational,
    pub is_from_above: bool,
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

/// A graph as it is drawn: the levels up its side; the bars and the beats along its foot; its line, run by run; its
/// squares; and the texts beside them.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct RampPicture {
    pub levels: Vec<RampPictureLevel>,
    pub bars: Vec<PartPictureMark>,
    pub beats: Vec<u16>,
    pub runs: Vec<RampPictureRun>,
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

/// A part of a graph's line: its points, each a place from the left and one from the top, and whether it is dashed, as a
/// ramp is that comes from a level above.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct RampPictureRun {
    pub points: Vec<(u16, u16)>,
    pub is_dashed: bool,
}

/// A square at an end of a ramp, hollow where the ramp comes from a level above.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct RampPictureSquare {
    pub across: u16,
    pub down: u16,
    pub is_hollow: bool,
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

/// A part of the line as it is worked out, by its places.
struct GraphRun {
    places: Vec<GraphPlace>,
    is_dashed: bool,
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

/// A ramp placed on a graph: its percent and its text, when it starts and ends, in bars, and the end it is at.
struct RampOnGraph<'a> {
    ramp: &'a GraphedRamp,
    from: Rational,
    to: Rational,
    end: GraphEnd,
}

impl RampOnGraph<'_> {
    /// Whether the ramp ramps at a time.
    fn covers(&self, time: Rational) -> bool {
        self.from <= time && time <= self.to
    }

    /// How far along the graph's height the ramp is at a time inside it.
    fn height_at(&self, time: Rational, spacing: LevelSpacing) -> f64 {
        let share = ((time - self.from) / (self.to - self.from)).to_float();
        let share_of_full = if self.end == GraphEnd::Start { share } else { 1.0 - share };
        let full = Rational::whole(FULL.into());
        if spacing == LevelSpacing::Decibels {
            let level = fade_decibels(self.ramp.percent);
            return height_of_decibels(level * (1.0 - share_of_full));
        }
        let percent = self.ramp.percent.to_float();
        height_of(percent + (full.to_float() - percent) * share_of_full, spacing)
    }
}

/// The share of the height that some decibels are at.
fn height_of_decibels(decibels: f64) -> f64 {
    let range = HIGHEST_DECIBELS - QUIETEST_FADE_DECIBELS;
    ((decibels - QUIETEST_FADE_DECIBELS) / range).clamp(0.0, 1.0)
}

/// The share of the height that a percent is at.
fn height_of(percent: f64, spacing: LevelSpacing) -> f64 {
    let share = match spacing {
        LevelSpacing::Decibels => {
            return height_of_decibels(fade_decibels(Rational::from_float(percent)));
        }
        LevelSpacing::Percent => percent / HIGHEST_PERCENT,
        LevelSpacing::Doublings => {
            let doublings = (percent / FULL as f64).log2();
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
                runs: Vec::new(),
                squares: Vec::new(),
                texts: Vec::new(),
            };
        }
        let runs = self.runs();
        RampPicture {
            levels,
            bars: self.numbered_bars(),
            beats: self.beats(),
            squares: self.squares(),
            texts: self.texts(&runs),
            runs: runs.iter().map(GraphRun::picture).collect(),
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
            down: placed_down(height_of(*percent as f64, self.spacing)),
            text: shown::percent(*percent),
            is_full: *percent == FULL,
        };
        percents.iter().map(level).collect()
    }

    /// The ramps placed over the bars, the ramp in first.
    fn ramps(&self) -> impl Iterator<Item = RampOnGraph<'_>> {
        let ramp_in = self.ramp_in.iter().map(|ramp| RampOnGraph {
            ramp,
            from: Rational::ZERO,
            to: ramp.over,
            end: GraphEnd::Start,
        });
        let ramp_out = self.ramp_out.iter().map(|ramp| RampOnGraph {
            ramp,
            from: self.bars - ramp.over,
            to: self.bars,
            end: GraphEnd::Close,
        });
        ramp_in.chain(ramp_out)
    }

    /// The ramps that set the level from one time to another: volumes multiply where two overlap, and of any other the
    /// ramp in is used to its end.
    fn ramps_between(&self, from: Rational, to: Rational) -> Vec<RampOnGraph<'_>> {
        let covering = self.ramps().filter(|ramp| ramp.covers(from) && ramp.covers(to));
        let most = if self.spacing == LevelSpacing::Decibels { PAIR } else { 1 };
        covering.take(most).collect()
    }

    /// The height of the line at a time, by the ramps that set the level there. A volume's height is as far under the
    /// full level as each of its ramps' together, since decibels add where gains multiply.
    fn height_at(&self, ramps: &[RampOnGraph<'_>], time: Rational) -> f64 {
        let full = height_of(FULL as f64, self.spacing);
        let under = ramps.iter().map(|ramp| full - ramp.height_at(time, self.spacing));
        (full - under.sum::<f64>()).max(0.0)
    }

    fn place(&self, time: Rational, height: f64) -> GraphPlace {
        GraphPlace { along: (time / self.bars).to_float(), height }
    }

    /// The line, a run from each start or end of a ramp to the next, each joined to the one before it.
    fn runs(&self) -> Vec<GraphRun> {
        let mut times: Vec<Rational> = self.ramps().flat_map(|ramp| [ramp.from, ramp.to]).collect();
        times.retain(|time| *time > Rational::ZERO && *time < self.bars);
        times.extend([Rational::ZERO, self.bars]);
        times.sort();
        times.dedup();
        let mut runs: Vec<GraphRun> = Vec::new();
        for (from, to) in times.iter().zip(times.iter().skip(1)) {
            let ramps = self.ramps_between(*from, *to);
            let pieces = if ramps.is_empty() { 1 } else { PIECES };
            let time = |piece: i128| *from + (*to - *from) * Rational::new(piece, pieces);
            let before = runs.last().and_then(|run| run.places.last().copied());
            let place = |piece| self.place(time(piece), self.height_at(&ramps, time(piece)));
            let places = before.into_iter().chain((0..=pieces).map(place)).collect();
            let is_dashed = ramps.iter().any(|ramp| ramp.ramp.is_from_above);
            runs.push(GraphRun { places, is_dashed });
        }
        runs
    }

    /// The place of an end of a ramp on the line; none where the line does not show it, as before the start, or under
    /// another ramp that is used in its place.
    fn end_of(&self, ramp: &RampOnGraph<'_>, time: Rational) -> Option<GraphPlace> {
        let inside = if time == ramp.from { ramp.to } else { ramp.from };
        let near = time + (inside - time) * Rational::new(1, PIECES);
        let ramps = self.ramps_between(time.min(near), time.max(near));
        let is_used = ramps.iter().any(|used| used.end == ramp.end);
        let is_shown = is_used && time >= Rational::ZERO && time <= self.bars;
        is_shown.then(|| self.place(time, self.height_at(&ramps, time)))
    }

    /// The square at each end of each ramp that the line shows.
    fn squares(&self) -> Vec<RampPictureSquare> {
        let mut squares = Vec::new();
        for ramp in self.ramps() {
            for place in [ramp.from, ramp.to].iter().filter_map(|time| self.end_of(&ramp, *time)) {
                let (across, down) = place.placed();
                let is_hollow = ramp.ramp.is_from_above;
                squares.push(RampPictureSquare { across, down, is_hollow });
            }
        }
        squares
    }

    /// The text beside the first square of the ramp in and the last of the ramp out, off the line and off each other.
    fn texts(&self, runs: &[GraphRun]) -> Vec<RampPictureText> {
        let mut taken: Vec<TextRoom> = Vec::new();
        let mut texts = Vec::new();
        for ramp in self.ramps() {
            let time = if ramp.end == GraphEnd::Start { ramp.from } else { ramp.to };
            let Some(square) = self.end_of(&ramp, time) else { continue };
            let text = &ramp.ramp.text;
            let is_free = |room: &TextRoom| {
                let is_off_line = !runs.iter().any(|run| run.meets(room));
                is_off_line && !taken.iter().any(|other| other.meets(room))
            };
            let rooms = TextRoom::beside(square, cell_width(text), ramp.end);
            let Some(room) = rooms.into_iter().find(is_free) else { continue };
            taken.push(room);
            let is_leftward = ramp.end == GraphEnd::Close;
            texts.push(RampPictureText {
                across: placed(if is_leftward { room.right } else { room.left }),
                down: placed_down((room.foot + room.top) / 2.0),
                text: text.clone(),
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

impl GraphRun {
    fn picture(&self) -> RampPictureRun {
        RampPictureRun {
            points: self.places.iter().map(|place| place.placed()).collect(),
            is_dashed: self.is_dashed,
        }
    }

    /// Whether the run goes through a text's room.
    fn meets(&self, room: &TextRoom) -> bool {
        self.places.iter().zip(self.places.iter().skip(1)).any(|(from, to)| {
            let (left, right) = (from.along.max(room.left), to.along.min(room.right));
            if left > right {
                return false;
            }
            let rise = (to.height - from.height) / (to.along - from.along).max(f64::MIN_POSITIVE);
            let height_at = |along: f64| from.height + rise * (along - from.along);
            let (one, other) = match from.along < to.along {
                true => (height_at(left), height_at(right)),
                false => (from.height, to.height),
            };
            one.min(other) < room.top && one.max(other) > room.foot
        })
    }
}

impl TextRoom {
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
