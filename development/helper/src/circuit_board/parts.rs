// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The parts on the board, each drawn as its package is made and lit from the top left: chips
//! with gull-wing leads on solder pads, their epoxy grained, a pin-one dimple, ejector marks and
//! a laser marking; a chip through the board with its notch; chip passives with tinned ends;
//! electrolytic cans with brushed tops, vents and stripes; the crystal's can; a shielded
//! inductor; headers of gold posts; a mounting hole, fiducials and test points; the lights; and
//! the silkscreen's outlines, references and title. Each part keeps the copper out of its place.

use llamatron_exporters::xml::Element;
use llamatron_strings::text::window::{
    MSG_BOARD_CAPACITOR, MSG_BOARD_CHIP, MSG_BOARD_HEADER, MSG_BOARD_INDUCTOR, MSG_BOARD_LIGHT,
    MSG_BOARD_MARKINGS, MSG_BOARD_REVISION, MSG_BOARD_SITE, MSG_BOARD_TEST_POINT, MSG_BOARD_TITLE,
};

use super::copper::{BoardArea, LeadSide};
use super::plan::{Chip, Passive, Point, Turn};
use super::svg::{
    circle, group, left_segment, number, outline, polygon, polyline, rect, ring, round, url, words,
    LineStroke, Print, Rect, Round,
};
use super::CircuitBoard;
use crate::constants::board::{
    ALUMINUM, BARREL, BEVEL, BODY_CORNER, CAN_BASE, CAN_CHAMFER, CAN_STRIPE, CAN_TERMINAL, CAVITY,
    CERAMIC, CLASS, CODES, CRYSTAL_EDGE, CRYSTAL_FLANGE, CRYSTAL_INK, CRYSTAL_METAL, CRYSTAL_SIZE,
    DATE_CODES, DIMPLE, DIMPLE_COLOR, DIMPLE_INSET, DIP_HOLE, DIP_NOTCH, DIP_PAD, DIP_ROWS,
    EJECTOR, EJECTOR_COLOR, EJECTOR_SMALLEST, END_SHARE, EPOXY_EDGE, EVEN, FACE, FIDUCIAL,
    FILTER_NAME, FREQUENCIES, GLOW_RADIUS, GOLD, GRAIN, GROUP, HEADER_PITCH, HOLE, HOLE_COLOR,
    HOLE_VIAS, INDUCTOR_CORE, INDUCTOR_CORNER, INDUCTOR_INK, INDUCTOR_SIDE, KEEP_OUT, LAMINATE,
    LASER, LEAD_ACROSS, LEAD_DOWN, LIGHTS, LIGHT_DIE, LIGHT_GAP, LIGHT_INDEX, LIGHT_LENS,
    LIT_CLASS, MARKING_CLASS, OPACITY, PAD_BEYOND, PAD_UNDER, PAD_WIDER, PASSIVE_PAD,
    PASSIVE_PAD_WIDER, PLASTIC, PLUS_MARK, POST, POST_FACES, POST_TIP, REFERENCE_GAP,
    REFERENCE_SIZE, RELIEF, RESISTOR_PRINT, RESISTOR_TOP, SHEEN, SHROUDED_COLUMNS, SHROUD_KEY,
    SHROUD_MARGIN, SHROUD_WALL, SILK, SILK_CLASS, SILK_LINE, SILK_MARGIN, SIZE_0603, SIZE_0805,
    SLEEVE, SLEEVE_COLOR, SLEEVE_STRIPE, SOLDER, STRIPE_COLOR, STYLE, SUBTITLE_SIZE, TEST_POINT,
    TITLE_SIZE, TRANSFORM, VENT, VENT_COLOR,
};

/// The ways out of a chip's top, right, bottom and left sides, and the way along each as its
/// leads count up.
const OUTS: [Point; 4] = [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)];
const ALONGS: [Point; 4] = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];
const TOP: usize = 0;
const BOTTOM: usize = 2;
/// A chip's marking: its second line's place below the first, in lines, and the first's above
/// the middle; a vent's line width; the share of a passive's width its printing takes, and of
/// a header's pitch a post's block takes.
const MARKING_LINE: f64 = 1.25;
const MARKING_RISE: f64 = 0.15;
const VENT_LINE: f64 = 1.3;
const PRINT_SHARE: f64 = 0.62;
const BLOCK_SHARE: f64 = 0.95;
/// Shares of a part's size: how far a dimple's lit rim stands off it, of the bevel; how far a
/// can's terminal reaches out, of its length; an inductor's pad, of its side, and how far its
/// keep-out reaches across; a printed line's height, of a crystal's height and of an inductor's
/// side; a light's die, of its width; and how far below a printed value's middle its baseline
/// stands, of its size.
const RIM_SHIFT: f64 = 0.25;
const TERMINAL_OUT: f64 = 0.25;
const INDUCTOR_PAD: Point = (0.25, 0.5);
const INDUCTOR_KEEP: f64 = 1.25;
const CRYSTAL_PRINT: f64 = 0.25;
/// A silkscreen character's width, of its height, wide enough for the label font's widest letters and its spacing,
/// so that the project's address printed over the crystal fits the crystal's length.
const SILK_CHARACTER_WIDTH: f64 = 0.7;
const INDUCTOR_PRINT: f64 = 0.2;
const DIE_SHARE: f64 = 0.33;
const BASELINE_DROP: f64 = 0.375;
/// The opacity of an ejector mark, of the mask's opening round a pad, and of a fiducial's.
const EJECTOR_OPACITY: &str = "0.7";
const RELIEF_OPACITY: &str = "0.55";
const OPENING_OPACITY: &str = "0.9";
/// The silkscreen's line.
pub(super) const SILK_STROKE: LineStroke<'static> = LineStroke {
    color: SILK,
    width: SILK_LINE,
};
/// A rotation of a quarter turn back, for words printed up a part.
const QUARTER_TURN: &str = "rotate(-90 ";
const CLOSE: &str = ")";
const SPACE: &str = " ";

impl CircuitBoard {
    /// A chip with gull-wing leads: pads, leads, its grained body, dimple, ejector marks and
    /// marking, its silkscreen, and its sides of leads for the copper to leave.
    pub(super) fn chip(&mut self, chip: &Chip, at: Point) {
        let half = (chip.body.0 / 2.0, chip.body.1 / 2.0);
        for (side, &count) in chip.leads.iter().enumerate() {
            let (out, along) = (OUTS[side], ALONGS[side]);
            let depth = if out.0 == 0.0 { half.1 } else { half.0 };
            let first = -(count as f64 - 1.0) / 2.0 * chip.pitch;
            let mut ends = Vec::new();
            for lead in 0..count {
                let offset = first + lead as f64 * chip.pitch;
                let edge = (
                    at.0 + out.0 * depth + along.0 * offset,
                    at.1 + out.1 * depth + along.1 * offset,
                );
                ends.push(self.lead(chip, edge, out));
            }
            if count > 0 {
                let pitch = chip.pitch;
                self.sides.push(LeadSide {
                    ends,
                    out,
                    along,
                    pitch,
                });
            }
        }
        let reach = chip.reach + PAD_BEYOND;
        let sideways = if chip.leads[1] > 0 { reach * 2.0 } else { 0.0 };
        let span = (chip.body.0 + sideways, chip.body.1 + reach * 2.0);
        self.copper.keep_out(BoardArea::around(at, span, KEEP_OUT));
        self.body(at, chip.body, chip.marking);
        self.chip_silk(at, chip, span);
    }

    /// One lead on its pad, from the body's edge outward; where its pad ends.
    fn lead(&mut self, chip: &Chip, (x, y): Point, out: Point) -> Point {
        let length = chip.reach + PAD_BEYOND + PAD_UNDER;
        let (pad_middle, lead_middle) = (length / 2.0 - PAD_UNDER, chip.reach / 2.0);
        let pad_at = (x + out.0 * pad_middle, y + out.1 * pad_middle);
        let lead_at = (x + out.0 * lead_middle, y + out.1 * lead_middle);
        let across = out.1 == 0.0;
        let size = |long: f64, wide: f64| if across { (long, wide) } else { (wide, long) };
        let pad = size(length, chip.lead_width + PAD_WIDER * 2.0);
        self.pad(Rect::around(pad_at, pad));
        let metal = if across { LEAD_ACROSS } else { LEAD_DOWN };
        let lead = Rect::around(lead_at, size(chip.reach, chip.lead_width));
        rect(&mut self.parts, lead, &url(metal));
        let reach = chip.reach + PAD_BEYOND;
        (x + out.0 * reach, y + out.1 * reach)
    }

    /// A solder pad above the mask, a darker opening of the mask round it.
    fn pad(&mut self, pad: Rect) {
        let opening = rect(&mut self.pads, pad.grown(PAD_WIDER), RELIEF);
        opening.set(OPACITY, RELIEF_OPACITY);
        rect(&mut self.pads, pad, &url(SOLDER));
        let middle = (
            pad.corner.0 + pad.size.0 / 2.0,
            pad.corner.1 + pad.size.1 / 2.0,
        );
        self.copper.pad(BoardArea::around(middle, pad.size, 0.0));
    }

    /// A round solder pad, with its hole where the part's pin passes through, or none.
    fn round_pad(&mut self, pad: Round, hole: f64) {
        let opening = Round {
            radius: pad.radius + PAD_WIDER,
            ..pad
        };
        circle(&mut self.pads, opening, RELIEF).set(OPACITY, RELIEF_OPACITY);
        circle(&mut self.pads, pad, &url(SOLDER));
        if hole > 0.0 {
            let drilled = Round {
                radius: hole,
                ..pad
            };
            circle(&mut self.pads, drilled, HOLE_COLOR);
        }
        let size = (pad.radius * 2.0, pad.radius * 2.0);
        self.copper.pad(BoardArea::around(pad.at, size, 0.0));
    }

    /// A molded body: its edge, its beveled face, its grain, its dimple and ejector marks, and
    /// its laser marking.
    fn body(&mut self, at: Point, size: Point, marking_size: f64) {
        let mut body = group(GRAIN);
        body.set(FILTER_NAME, &url(GRAIN));
        let outer = Rect::around(at, size).rounded(BODY_CORNER);
        rect(&mut body, outer, EPOXY_EDGE);
        rect(&mut body, outer.grown(-BEVEL), &url(FACE));
        let dimple = (outer.corner.0 + DIMPLE_INSET, outer.corner.1 + DIMPLE_INSET);
        let shift = BEVEL * RIM_SHIFT;
        let lit_rim = (dimple.0 + shift, dimple.1 + shift);
        circle(&mut body, round(lit_rim, DIMPLE), EPOXY_EDGE);
        circle(&mut body, round(dimple, DIMPLE), DIMPLE_COLOR);
        if size.0.min(size.1) >= EJECTOR_SMALLEST {
            let inset = DIMPLE_INSET + EJECTOR;
            let low = at.1 + size.1 / 2.0 - inset;
            for side in [-1.0, 1.0] {
                let mark = round((at.0 + side * (size.0 / 2.0 - inset), low), EJECTOR);
                circle(&mut body, mark, EJECTOR_COLOR).set(OPACITY, EJECTOR_OPACITY);
            }
        }
        let marking = self.next_marking();
        let code = self.code(DATE_CODES);
        let first = at.1 - marking_size * MARKING_RISE;
        for (line, text) in [marking, &code].into_iter().enumerate() {
            let print = Print {
                at: (at.0, first + line as f64 * marking_size * MARKING_LINE),
                size: marking_size,
                ink: LASER,
                class: MARKING_CLASS,
            };
            words(&mut self.lettering, print, text);
        }
        self.parts.children.push(body);
    }

    /// A chip's silkscreen: corner marks round its leads, its pin-one dot, and its reference.
    fn chip_silk(&mut self, (x, y): Point, chip: &Chip, span: Point) {
        let half = (span.0 / 2.0 + SILK_MARGIN, span.1 / 2.0 + SILK_MARGIN);
        let arm = chip.pitch * 2.0;
        for (across, down) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let corner = (x + across * half.0, y + down * half.1);
            let corners = [
                (corner.0 - across * arm, corner.1),
                corner,
                (corner.0, corner.1 - down * arm),
            ];
            polyline(&mut self.silk, &corners, SILK_STROKE);
        }
        let dot = (x - half.0 - SILK_MARGIN, y - half.1 - SILK_MARGIN);
        circle(&mut self.silk, round(dot, SILK_LINE), SILK);
        let reference = self.reference(MSG_BOARD_CHIP);
        self.silk_words((x - half.0, y - half.1 - REFERENCE_GAP), &reference);
    }

    /// A chip whose pins pass through the board in two rows: round pads, its legs' shoulders,
    /// its notched body and marking.
    pub(super) fn dip(&mut self, chip: &Chip, at: Point) {
        let count = chip.leads[0];
        let first = -(count as f64 - 1.0) / 2.0 * chip.pitch;
        for side in [TOP, BOTTOM] {
            let out = OUTS[side];
            let mut ends = Vec::new();
            for pin in 0..count {
                let pad = (
                    at.0 + first + pin as f64 * chip.pitch,
                    at.1 + out.1 * DIP_ROWS / 2.0,
                );
                self.round_pad(round(pad, DIP_PAD), DIP_HOLE);
                let leg = (pad.0, at.1 + out.1 * (chip.body.1 + chip.reach) / 2.0);
                let size = (chip.lead_width, chip.reach + DIP_HOLE);
                rect(&mut self.parts, Rect::around(leg, size), &url(LEAD_DOWN));
                ends.push((pad.0, pad.1 + out.1 * DIP_PAD));
            }
            let (along, pitch) = (ALONGS[0], chip.pitch);
            self.sides.push(LeadSide {
                ends,
                out,
                along,
                pitch,
            });
        }
        let span = (chip.body.0, DIP_ROWS + DIP_PAD * 2.0);
        self.copper.keep_out(BoardArea::around(at, span, KEEP_OUT));
        self.body(at, chip.body, chip.marking);
        let notch = round((at.0 - chip.body.0 / 2.0, at.1), DIP_NOTCH);
        circle(&mut self.parts, notch, DIMPLE_COLOR);
        let around = Rect::around(at, chip.body).grown(SILK_MARGIN);
        outline(&mut self.silk, around, SILK_STROKE);
        let reference = self.reference(MSG_BOARD_CHIP);
        self.silk_words((around.corner.0 - REFERENCE_SIZE, at.1), &reference);
    }

    /// A chip resistor or capacitor: its pads, its tinned ends, its body, and a resistor's
    /// value.
    pub(super) fn passive(&mut self, passive: Passive, at: Point, turn: Turn) {
        let is_large = passive == Passive::Capacitor && self.random.uniform() < EVEN;
        let (length, width) = if is_large { SIZE_0805 } else { SIZE_0603 };
        let size = |long: f64, wide: f64| match turn {
            Turn::Across => (long, wide),
            Turn::Down => (wide, long),
        };
        let way = size(1.0, 0.0);
        let pad = size(length * PASSIVE_PAD, width * PASSIVE_PAD_WIDER);
        for sign in [-1.0, 1.0] {
            let end = length / 2.0 * sign;
            self.pad(Rect::around((at.0 + way.0 * end, at.1 + way.1 * end), pad));
        }
        let middle = match passive {
            Passive::Resistor => RESISTOR_TOP.to_string(),
            Passive::Capacitor => url(CERAMIC),
        };
        let metal = match turn {
            Turn::Across => LEAD_ACROSS,
            Turn::Down => LEAD_DOWN,
        };
        let mut part = group(GRAIN);
        let whole = Rect::around(at, size(length, width));
        rect(&mut part, whole, &url(metal));
        let inner = size(length * (1.0 - END_SHARE * 2.0), width);
        rect(&mut part, Rect::around(at, inner), &middle);
        if passive == Passive::Resistor {
            self.resistor_value((at, width), turn);
        }
        self.parts.children.push(part);
        let span = size(length * (1.0 + PASSIVE_PAD), width * PASSIVE_PAD_WIDER);
        self.copper.keep_out(BoardArea::around(at, span, KEEP_OUT));
    }

    /// A resistor's value printed on its top, up it where it points down: its middle and width.
    fn resistor_value(&mut self, (at, width): (Point, f64), turn: Turn) {
        let code = self.code(CODES);
        let size = width * PRINT_SHARE;
        let print = Print {
            at: (at.0, at.1 + size * BASELINE_DROP),
            size,
            ink: RESISTOR_PRINT,
            class: MARKING_CLASS,
        };
        let printed = words(&mut self.lettering, print, &code);
        if turn == Turn::Down {
            let middle = [number(at.0), number(at.1)].join(SPACE);
            printed.set(TRANSFORM, &[QUARTER_TURN, &middle, CLOSE].concat());
        }
    }

    /// An electrolytic can on its plastic base: its terminals on their pads, its brushed top,
    /// its stripe and vent, and its silkscreen with the plus side marked.
    pub(super) fn can(&mut self, (x, y): Point, diameter: f64) {
        let side = diameter * CAN_BASE;
        let half = side / 2.0;
        for sign in [-1.0, 1.0] {
            let pad = (CAN_TERMINAL.0 * 2.0, CAN_TERMINAL.1 * 2.0);
            self.pad(Rect::around((x + sign * half, y), pad));
            let terminal = (x + sign * (half + CAN_TERMINAL.0 * TERMINAL_OUT), y);
            let metal = Rect::around(terminal, CAN_TERMINAL);
            rect(&mut self.parts, metal, &url(LEAD_ACROSS));
        }
        let chamfer = side * CAN_CHAMFER;
        let base = [
            (x - half, y - half),
            (x + half - chamfer, y - half),
            (x + half, y - half + chamfer),
            (x + half, y + half - chamfer),
            (x + half - chamfer, y + half),
            (x - half, y + half),
        ];
        polygon(&mut self.parts, &base, PLASTIC);
        self.can_top(round((x, y), diameter / 2.0), STRIPE_COLOR);
        let around = Rect::around((x, y), (side, side)).grown(SILK_MARGIN);
        outline(&mut self.silk, around, SILK_STROKE);
        self.silk_words((x + half + SILK_MARGIN * 2.0, y - half), PLUS_MARK);
        let reference = self.reference(MSG_BOARD_CAPACITOR);
        let label = (x, around.corner.1 - REFERENCE_GAP);
        self.silk_words(label, &reference);
        let span = (side + CAN_TERMINAL.0, side);
        self.copper
            .keep_out(BoardArea::around((x, y), span, KEEP_OUT));
    }

    /// An electrolytic capacitor standing on its leads, seen from above: its sleeve and stripe
    /// round its brushed top.
    pub(super) fn radial(&mut self, (x, y): Point, diameter: f64) {
        let sleeve = round((x, y), diameter / 2.0);
        let radius = sleeve.radius;
        circle(&mut self.parts, sleeve, SLEEVE_COLOR);
        let chord = radius * (1.0 - CAN_STRIPE);
        left_segment(&mut self.parts, sleeve, chord, SLEEVE_STRIPE);
        self.can_top(round((x, y), radius * SLEEVE), SLEEVE_COLOR);
        let silk = round((x, y), radius + SILK_MARGIN);
        ring(&mut self.silk, silk, SILK_STROKE);
        let plus = (x + radius + SILK_MARGIN * 2.0, y - radius / 2.0);
        self.silk_words(plus, PLUS_MARK);
        let reference = self.reference(MSG_BOARD_CAPACITOR);
        self.silk_words((x + radius + REFERENCE_SIZE * 2.0, y + radius), &reference);
        let span = (diameter, diameter);
        self.copper
            .keep_out(BoardArea::around((x, y), span, KEEP_OUT));
    }

    /// A can's top: brushed aluminum, its minus side's stripe, its scored vent, and its sheen.
    fn can_top(&mut self, top: Round, stripe: &str) {
        let (x, y) = top.at;
        circle(&mut self.parts, top, &url(ALUMINUM));
        let chord = top.radius * (1.0 - CAN_STRIPE);
        left_segment(&mut self.parts, top, chord, stripe);
        let reach = top.radius * VENT;
        let vent = LineStroke {
            color: VENT_COLOR,
            width: VENT_LINE,
        };
        for (across, down) in [(1.0, 0.0), (0.0, 1.0)] {
            let ends = [
                (x - across * reach, y - down * reach),
                (x + across * reach, y + down * reach),
            ];
            polyline(&mut self.parts, &ends, vent);
        }
        circle(&mut self.parts, top, &url(SHEEN));
    }

    /// The crystal's metal can, stepped at its flange and marked with its frequency.
    pub(super) fn crystal(&mut self, at: Point) {
        let (length, height) = CRYSTAL_SIZE;
        let can = Rect::around(at, CRYSTAL_SIZE).rounded(height / 2.0);
        rect(&mut self.parts, can, &url(CRYSTAL_METAL));
        let inner = can.grown(-CRYSTAL_FLANGE);
        let top = inner.rounded(inner.size.1 / 2.0);
        rect(&mut self.parts, top, &url(CRYSTAL_METAL));
        let edge = LineStroke {
            color: CRYSTAL_EDGE,
            width: VENT_LINE,
        };
        outline(&mut self.parts, top, edge);
        let frequency = FREQUENCIES[self.pick(FREQUENCIES.len())];
        let size = height * CRYSTAL_PRINT;
        let print = Print {
            at: (at.0, at.1 + size / 2.0),
            size,
            ink: CRYSTAL_INK,
            class: MARKING_CLASS,
        };
        words(&mut self.lettering, print, frequency);
        let characters = MSG_BOARD_SITE.chars().count() as f64;
        let site = Print {
            at: (at.0, at.1 - height / 2.0 - REFERENCE_GAP),
            size: (length / (characters * SILK_CHARACTER_WIDTH)).min(REFERENCE_SIZE),
            ink: SILK,
            class: SILK_CLASS,
        };
        words(&mut self.lettering, site, MSG_BOARD_SITE);
        let keep_out = BoardArea::around(at, CRYSTAL_SIZE, KEEP_OUT);
        self.copper.keep_out(keep_out);
    }

    /// A shielded power inductor: its terminals, its molded body and core, and its value.
    pub(super) fn inductor(&mut self, (x, y): Point) {
        let side = INDUCTOR_SIDE;
        for sign in [-1.0, 1.0] {
            let terminal = (x + sign * side / 2.0, y);
            let pad = (side * INDUCTOR_PAD.0, side * INDUCTOR_PAD.1);
            self.pad(Rect::around(terminal, pad));
        }
        let mut body = group(GRAIN);
        body.set(FILTER_NAME, &url(GRAIN));
        let molded = Rect::around((x, y), (side, side)).rounded(INDUCTOR_CORNER);
        rect(&mut body, molded, &url(FACE));
        circle(&mut body, round((x, y), side * INDUCTOR_CORE), EPOXY_EDGE);
        let code = self.code(CODES);
        let size = side * INDUCTOR_PRINT;
        let print = Print {
            at: (x, y + size / 2.0),
            size,
            ink: INDUCTOR_INK,
            class: MARKING_CLASS,
        };
        words(&mut self.lettering, print, &code);
        self.parts.children.push(body);
        let reference = self.reference(MSG_BOARD_INDUCTOR);
        self.silk_words((x, y - side / 2.0 - REFERENCE_GAP), &reference);
        let span = (side * INDUCTOR_KEEP, side);
        self.copper
            .keep_out(BoardArea::around((x, y), span, KEEP_OUT));
    }

    /// A header of gold posts: in a shroud with its key where it has two columns, otherwise
    /// each post in its own block of plastic.
    pub(super) fn header(&mut self, (x, y): Point, (columns, rows): (usize, usize)) {
        let span = (
            (columns - 1) as f64 * HEADER_PITCH,
            (rows - 1) as f64 * HEADER_PITCH,
        );
        let is_shrouded = columns == SHROUDED_COLUMNS;
        let margin = if is_shrouded {
            SHROUD_MARGIN
        } else {
            (HEADER_PITCH / 2.0, HEADER_PITCH / 2.0)
        };
        let outer = (span.0 + margin.0 * 2.0, span.1 + margin.1 * 2.0);
        if is_shrouded {
            self.shroud((x, y), outer);
        }
        for column in 0..columns {
            for row in 0..rows {
                let at = (
                    x - span.0 / 2.0 + column as f64 * HEADER_PITCH,
                    y - span.1 / 2.0 + row as f64 * HEADER_PITCH,
                );
                if !is_shrouded {
                    let block = HEADER_PITCH * BLOCK_SHARE;
                    let shape = Rect::around(at, (block, block)).rounded(BODY_CORNER);
                    rect(&mut self.parts, shape, &url(FACE));
                }
                self.post(at);
            }
        }
        let around = Rect::around((x, y), outer).grown(SILK_MARGIN);
        outline(&mut self.silk, around, SILK_STROKE);
        let (left, top) = around.corner;
        let tip = (left - SILK_MARGIN, top + SILK_MARGIN);
        let (back, spread) = (tip.0 - SILK_MARGIN, SILK_MARGIN);
        let mark = [tip, (back, tip.1 - spread), (back, tip.1 + spread)];
        polygon(&mut self.silk, &mark, SILK);
        let reference = self.reference(MSG_BOARD_HEADER);
        self.silk_words((left + REFERENCE_SIZE, top - REFERENCE_GAP), &reference);
        self.copper
            .keep_out(BoardArea::around((x, y), outer, KEEP_OUT));
    }

    /// A header's shroud: its walls round a dark cavity, its key a gap in its left wall.
    fn shroud(&mut self, at: Point, outer: Point) {
        let walls = Rect::around(at, outer).rounded(BODY_CORNER);
        rect(&mut self.parts, walls, PLASTIC);
        rect(&mut self.parts, walls.grown(-SHROUD_WALL), CAVITY);
        let key = (at.0 - outer.0 / 2.0 + SHROUD_WALL / 2.0, at.1);
        let gap = Rect::around(key, (SHROUD_WALL, SHROUD_KEY));
        rect(&mut self.parts, gap, CAVITY);
    }

    /// A square gold post seen from above, its tip a pyramid lit from the top left.
    fn post(&mut self, (x, y): Point) {
        let (outer, inner) = (POST / 2.0, POST * POST_TIP / 2.0);
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        for (index, color) in POST_FACES.iter().enumerate() {
            let (one, two) = (corners[index], corners[(index + 1) % corners.len()]);
            let face = [
                (x + one.0 * outer, y + one.1 * outer),
                (x + two.0 * outer, y + two.1 * outer),
                (x + two.0 * inner, y + two.1 * inner),
                (x + one.0 * inner, y + one.1 * inner),
            ];
            polygon(&mut self.parts, &face, color);
        }
        let tip = Rect::around((x, y), (inner * 2.0, inner * 2.0));
        rect(&mut self.parts, tip, &url(GOLD));
    }

    /// A plated mounting hole: its tinned ring, stitched by vias, round the hole's barrel.
    pub(super) fn hole(&mut self, at: Point) {
        let (ring_radius, hole) = HOLE;
        circle(&mut self.pads, round(at, ring_radius), &url(SOLDER));
        let stitch = (ring_radius + hole) / 2.0;
        for via in 0..HOLE_VIAS {
            let angle = via as f64 / HOLE_VIAS as f64 * std::f64::consts::TAU;
            let place = (at.0 + stitch * angle.cos(), at.1 + stitch * angle.sin());
            circle(&mut self.pads, round(place, DIP_HOLE / 2.0), HOLE_COLOR);
        }
        circle(&mut self.pads, round(at, hole), &url(BARREL));
        let span = (ring_radius * 2.0, ring_radius * 2.0);
        self.copper.pad(BoardArea::around(at, span, 0.0));
        self.copper.keep_out(BoardArea::around(at, span, KEEP_OUT));
    }

    /// A fiducial: a tinned dot in a round opening of the mask, bare board round it.
    pub(super) fn fiducial(&mut self, at: Point) {
        let (dot, opening) = FIDUCIAL;
        let bare = circle(&mut self.pads, round(at, opening), LAMINATE);
        bare.set(OPACITY, OPENING_OPACITY);
        circle(&mut self.pads, round(at, dot), &url(SOLDER));
        let span = (opening * 2.0, opening * 2.0);
        self.copper.pad(BoardArea::around(at, span, 0.0));
        self.copper.keep_out(BoardArea::around(at, span, KEEP_OUT));
    }

    pub(super) fn test_point(&mut self, at: Point) {
        self.round_pad(round(at, TEST_POINT), 0.0);
        let reference = self.reference(MSG_BOARD_TEST_POINT);
        let below = TEST_POINT + REFERENCE_SIZE + SILK_MARGIN;
        self.silk_words((at.0, at.1 + below), &reference);
        let span = (TEST_POINT * 2.0, (TEST_POINT + REFERENCE_SIZE) * 2.0);
        self.copper.keep_out(BoardArea::around(at, span, KEEP_OUT));
    }

    /// The board's name and revision in the silkscreen.
    pub(super) fn title(&mut self, (x, y): Point) {
        let mut print = Print {
            at: (x, y),
            size: TITLE_SIZE,
            ink: SILK,
            class: SILK_CLASS,
        };
        words(&mut self.lettering, print, MSG_BOARD_TITLE);
        print.at.1 += SUBTITLE_SIZE * 2.0;
        print.size = SUBTITLE_SIZE;
        words(&mut self.lettering, print, MSG_BOARD_REVISION);
        let width = TITLE_SIZE * MSG_BOARD_TITLE.len() as f64;
        let span = (width, TITLE_SIZE + SUBTITLE_SIZE * 2.0);
        self.copper
            .keep_out(BoardArea::around((x, y), span, KEEP_OUT));
    }

    /// The power light and the status lights in a row: each a lens on its pads, its die inside,
    /// and over the board its glow, which the page lights.
    pub(super) fn lights(&mut self, (x, y): Point) {
        let (length, width) = SIZE_0603;
        let lens = (length * (1.0 - END_SHARE * 2.0), width);
        for (index, (class, color, glow)) in LIGHTS.into_iter().enumerate() {
            let at = (x + index as f64 * LIGHT_GAP, y);
            for sign in [-1.0, 1.0] {
                let end = (at.0 + sign * length / 2.0, y);
                self.pad(Rect::around(end, (length * PASSIVE_PAD, width)));
            }
            let part = Rect::around(at, (length, width));
            rect(&mut self.parts, part, &url(LEAD_ACROSS));
            rect(&mut self.parts, Rect::around(at, lens), LIGHT_LENS);
            let die = Rect::around(at, (width * DIE_SHARE, width * DIE_SHARE));
            rect(&mut self.parts, die, LIGHT_DIE);
            let style = [LIGHT_INDEX, &index.to_string()].concat();
            let mut light = Element::new(GROUP, &[(CLASS, class), (STYLE, &style)]);
            let lit = light.add(GROUP, &[(CLASS, LIT_CLASS)]);
            circle(lit, round(at, GLOW_RADIUS), &url(glow));
            rect(lit, Rect::around(at, lens), color);
            self.glows.children.push(light);
            let reference = self.reference(MSG_BOARD_LIGHT);
            self.silk_words((at.0, y - width - REFERENCE_GAP), &reference);
        }
        let count = LIGHTS.len() as f64;
        let span = (LIGHT_GAP * count, width * 2.0 + REFERENCE_SIZE * 2.0);
        let middle = (x + LIGHT_GAP * (count - 1.0) / 2.0, y);
        self.copper
            .keep_out(BoardArea::around(middle, span, KEEP_OUT));
    }

    /// Words in the silkscreen, a reference's size.
    pub(super) fn silk_words(&mut self, at: Point, text: &str) {
        let print = Print {
            at,
            size: REFERENCE_SIZE,
            ink: SILK,
            class: SILK_CLASS,
        };
        words(&mut self.lettering, print, text);
    }

    /// A printed number from a range, by the seed.
    fn code(&mut self, (low, high): Point) -> String {
        (self.random.between(low, high) as u32).to_string()
    }

    fn next_marking(&mut self) -> &'static str {
        let marking = MSG_BOARD_MARKINGS[self.marked % MSG_BOARD_MARKINGS.len()];
        self.marked += 1;
        marking
    }

    /// One of a number of choices, by the seed.
    fn pick(&mut self, choices: usize) -> usize {
        ((self.random.uniform() * choices as f64) as usize).min(choices - 1)
    }
}
