// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The shapes the board is drawn with, each added to the element it stands in, its lengths
//! written as SVG reads them.

use llamatron_exporters::xml::Element;

use super::plan::Point;
use crate::constants::board::{
    ANCHOR, CIRCLE, CLASS, CX, CY, D, FILL, FONT_SIZE, GROUP, HEIGHT_NAME, LINE_CAP, LINE_JOIN,
    MIDDLE, NONE, PATH, POINTS, POINTS_JOIN, POINT_JOIN, POLYGON, POLYLINE, R, RECT, ROUND, RX,
    STROKE, STROKE_WIDTH, TEXT, WIDTH_NAME, X, Y,
};

const URL_START: &str = "url(#";
const URL_END: &str = ")";
const MOVE: &str = "M";
const ARC: &str = "A";
const CLOSE: &str = "Z";
/// An arc's flags: no turn, the small arc, drawn counterclockwise, from a chord's top round the
/// left to its bottom.
const LEFTWARD_ARC: &str = "0 0 0";

/// A box: its top left corner, its size, and its corners' radius.
#[derive(Clone, Copy)]
pub(crate) struct Rect {
    pub(crate) corner: Point,
    pub(crate) size: Point,
    pub(crate) radius: f64,
}

impl Rect {
    /// A box by its middle and size, its corners square.
    pub(crate) fn around((x, y): Point, size: Point) -> Rect {
        let corner = (x - size.0 / 2.0, y - size.1 / 2.0);
        Rect {
            corner,
            size,
            radius: 0.0,
        }
    }

    /// The box with its corners rounded.
    pub(crate) fn rounded(self, radius: f64) -> Rect {
        Rect { radius, ..self }
    }

    /// The box grown by a margin on every side.
    pub(crate) fn grown(self, margin: f64) -> Rect {
        let corner = (self.corner.0 - margin, self.corner.1 - margin);
        let size = (self.size.0 + margin * 2.0, self.size.1 + margin * 2.0);
        Rect {
            corner,
            size,
            ..self
        }
    }
}

/// A circle: its middle and its radius.
#[derive(Clone, Copy)]
pub(crate) struct Round {
    pub(crate) at: Point,
    pub(crate) radius: f64,
}

/// A circle by its middle and radius.
pub(crate) fn round(at: Point, radius: f64) -> Round {
    Round { at, radius }
}

/// A line's color and width.
#[derive(Clone, Copy)]
pub(crate) struct LineStroke<'a> {
    pub(crate) color: &'a str,
    pub(crate) width: f64,
}

/// Printed words: where their baseline's middle stands, their size, their ink and their class.
#[derive(Clone, Copy)]
pub(crate) struct Print<'a> {
    pub(crate) at: Point,
    pub(crate) size: f64,
    pub(crate) ink: &'a str,
    pub(crate) class: &'a str,
}

/// A length written as the SVG reads it.
pub(crate) fn number(value: f64) -> String {
    format!("{value:.2}")
}

/// A gradient or a filter named for a fill or a filter attribute.
pub(crate) fn url(name: &str) -> String {
    [URL_START, name, URL_END].concat()
}

/// Points written as a polyline's or a polygon's.
pub(crate) fn points(at: &[Point]) -> String {
    let point = |(x, y): &Point| [number(*x), number(*y)].join(POINT_JOIN);
    let written: Vec<String> = at.iter().map(point).collect();
    written.join(POINTS_JOIN)
}

/// A group of a class.
pub(crate) fn group(class: &str) -> Element {
    Element::new(GROUP, &[(CLASS, class)])
}

pub(crate) fn rect<'a>(parent: &'a mut Element, shape: Rect, fill: &str) -> &'a mut Element {
    let (x, y) = shape.corner;
    let (width, height) = shape.size;
    parent.add(
        RECT,
        &[
            (X, &number(x)),
            (Y, &number(y)),
            (WIDTH_NAME, &number(width)),
            (HEIGHT_NAME, &number(height)),
            (RX, &number(shape.radius)),
            (FILL, fill),
        ],
    )
}

pub(crate) fn circle<'a>(parent: &'a mut Element, round: Round, fill: &str) -> &'a mut Element {
    let (x, y) = round.at;
    parent.add(
        CIRCLE,
        &[
            (CX, &number(x)),
            (CY, &number(y)),
            (R, &number(round.radius)),
            (FILL, fill),
        ],
    )
}

pub(crate) fn polygon<'a>(parent: &'a mut Element, at: &[Point], fill: &str) -> &'a mut Element {
    parent.add(POLYGON, &[(POINTS, &points(at)), (FILL, fill)])
}

/// A line through points, its ends and corners round.
pub(crate) fn polyline(parent: &mut Element, at: &[Point], stroke: LineStroke<'_>) {
    let line = parent.add(POLYLINE, &[(POINTS, &points(at)), (FILL, NONE)]);
    stroked(line, stroke);
    line.set(LINE_CAP, ROUND);
    line.set(LINE_JOIN, ROUND);
}

/// A circle's outline, unfilled.
pub(crate) fn ring(parent: &mut Element, round: Round, stroke: LineStroke<'_>) {
    stroked(circle(parent, round, NONE), stroke);
}

/// A box's outline, unfilled.
pub(crate) fn outline(parent: &mut Element, shape: Rect, stroke: LineStroke<'_>) {
    stroked(rect(parent, shape, NONE), stroke);
}

fn stroked(element: &mut Element, stroke: LineStroke<'_>) {
    element.set(STROKE, stroke.color);
    element.set(STROKE_WIDTH, &number(stroke.width));
}

/// The part of a circle left of a chord a length left of its middle.
pub(crate) fn left_segment(parent: &mut Element, round: Round, chord: f64, fill: &str) {
    let (x, y) = round.at;
    let radius = round.radius;
    let rise = (radius * radius - chord * chord).max(0.0).sqrt();
    let path = [
        MOVE.to_string(),
        points(&[(x - chord, y - rise)]),
        ARC.to_string(),
        number(radius),
        number(radius),
        LEFTWARD_ARC.to_string(),
        points(&[(x - chord, y + rise)]),
        CLOSE.to_string(),
    ];
    parent.add(PATH, &[(D, &path.join(POINTS_JOIN)), (FILL, fill)]);
}

/// Words printed centered on their baseline.
pub(crate) fn words<'a>(parent: &'a mut Element, print: Print<'_>, text: &str) -> &'a mut Element {
    let (x, y) = print.at;
    let element = parent.add(
        TEXT,
        &[
            (X, &number(x)),
            (Y, &number(y)),
            (FONT_SIZE, &number(print.size)),
            (ANCHOR, MIDDLE),
            (FILL, print.ink),
            (CLASS, print.class),
        ],
    );
    element.text = Some(text.to_string());
    element
}
