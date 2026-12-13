// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The red display: a module of four slanted seven-segment digits behind a red window. Every
//! segment and point is drawn unlit, faintly seen through the window; the page lights a segment
//! by its class, and the lit ones bloom through the window's red.

use llamatron_exporters::xml::Element;
use llamatron_strings::text::window::MSG_BOARD_DISPLAY;

use super::copper::BoardArea;
use super::parts::SILK_STROKE;
use super::plan::Point;
use super::svg::{circle, group, number, outline, polygon, rect, url, Rect, Round};
use super::CircuitBoard;
use crate::constants::board::{
    BLOOM, BODY_CORNER, CLASS, DIGITS, DIGIT_CLASS, DIGIT_HEIGHT, DIGIT_PITCH, DIGIT_WIDTH,
    DISPLAY_BODY, DISPLAY_CLASS, DISPLAY_FACE, DISPLAY_UNLIT, FACE, FACE_MARGIN, FILTER_NAME,
    KEEP_OUT, POINT_LETTER, POINT_RADIUS, RED_WINDOW, REFERENCE_GAP, SEGMENT, SEGMENTS,
    SEGMENT_CLASS, SEGMENT_GAP, SEGMENT_NAME, SILK_MARGIN, SLANT, TRANSFORM,
};

/// A digit's corners, where its segments meet, by the middles of the segments' ends.
const CORNERS: [Point; 6] = [
    (SEGMENT / 2.0, SEGMENT / 2.0),
    (DIGIT_WIDTH - SEGMENT / 2.0, SEGMENT / 2.0),
    (SEGMENT / 2.0, DIGIT_HEIGHT / 2.0),
    (DIGIT_WIDTH - SEGMENT / 2.0, DIGIT_HEIGHT / 2.0),
    (SEGMENT / 2.0, DIGIT_HEIGHT - SEGMENT / 2.0),
    (DIGIT_WIDTH - SEGMENT / 2.0, DIGIT_HEIGHT - SEGMENT / 2.0),
];
/// How far past the digit its point stands, in segments.
const POINT_LEAD: f64 = 0.75;
const TRANSLATE: &str = "translate(";
const SKEW: &str = ") skewX(";
const CLOSE: &str = ")";
const SPACE: &str = " ";

impl CircuitBoard {
    /// The display's module: its body, its dark face, its digits' segments, and its red window.
    pub(super) fn display(&mut self, at: Point) {
        let mut display = group(DISPLAY_CLASS);
        let body = Rect::around(at, DISPLAY_BODY);
        rect(&mut display, body.rounded(BODY_CORNER), &url(FACE));
        let face = body.grown(-FACE_MARGIN);
        rect(&mut display, face, DISPLAY_FACE);
        let mut digits = group(BLOOM);
        digits.set(FILTER_NAME, &url(BLOOM));
        let lean = DIGIT_HEIGHT * SLANT.to_radians().tan().abs() / 2.0;
        let width = DIGIT_PITCH * (DIGITS as f64 - 1.0) + DIGIT_WIDTH;
        for digit in 0..DIGITS {
            let left = at.0 - width / 2.0 + digit as f64 * DIGIT_PITCH + lean;
            let top = at.1 - DIGIT_HEIGHT / 2.0;
            digits.children.push(glyph((left, top)));
        }
        display.children.push(digits);
        rect(&mut display, face, &url(RED_WINDOW));
        self.display.children.push(display);
        let around = body.grown(SILK_MARGIN);
        outline(&mut self.silk, around, SILK_STROKE);
        let reference = self.reference(MSG_BOARD_DISPLAY);
        let (left, top) = around.corner;
        self.silk_words((left + SILK_MARGIN * 2.0, top - REFERENCE_GAP), &reference);
        let keep_out = BoardArea::around(at, DISPLAY_BODY, KEEP_OUT);
        self.copper.keep_out(keep_out);
    }
}

/// A digit from its top left, slanted: its seven segments and its point, each unlit.
fn glyph((left, top): Point) -> Element {
    let mut glyph = group(DIGIT_CLASS);
    let place = [
        TRANSLATE,
        &number(left),
        SPACE,
        &number(top),
        SKEW,
        &number(SLANT),
        CLOSE,
    ];
    glyph.set(TRANSFORM, &place.concat());
    for (letter, from, to) in SEGMENTS {
        let segment = polygon(&mut glyph, &bar(CORNERS[from], CORNERS[to]), DISPLAY_UNLIT);
        segment.set(CLASS, SEGMENT_CLASS);
        segment.set(SEGMENT_NAME, letter);
    }
    let point = Round {
        at: (
            DIGIT_WIDTH + SEGMENT * POINT_LEAD,
            DIGIT_HEIGHT - POINT_RADIUS,
        ),
        radius: POINT_RADIUS,
    };
    let dot = circle(&mut glyph, point, DISPLAY_UNLIT);
    dot.set(CLASS, SEGMENT_CLASS);
    dot.set(SEGMENT_NAME, POINT_LETTER);
    glyph
}

/// A segment between two corners, a gap short of each, its ends pointed: six points round it.
fn bar(from: Point, to: Point) -> Vec<Point> {
    let length = (to.0 - from.0).hypot(to.1 - from.1);
    let way = ((to.0 - from.0) / length, (to.1 - from.1) / length);
    let side = (-way.1, way.0);
    let half = SEGMENT / 2.0;
    let start = (from.0 + way.0 * SEGMENT_GAP, from.1 + way.1 * SEGMENT_GAP);
    let end = (to.0 - way.0 * SEGMENT_GAP, to.1 - way.1 * SEGMENT_GAP);
    let at = |base: Point, forward: f64, sideways: f64| {
        (
            base.0 + way.0 * forward + side.0 * sideways,
            base.1 + way.1 * forward + side.1 * sideways,
        )
    };
    vec![
        start,
        at(start, half, -half),
        at(end, -half, -half),
        end,
        at(end, -half, half),
        at(start, half, half),
    ]
}
