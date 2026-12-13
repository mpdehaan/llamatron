// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the board's plan is written in: the parts it places, each package's proportions, and
//! rows of small parts.

/// A point on the board.
pub(crate) type Point = (f64, f64);

/// A chip's sides: top, right, bottom and left.
pub(crate) const SIDES: usize = 4;

/// A chip's package: its body; how many leads on its top, right, bottom and left sides; how far
/// apart they stand, how far each reaches past the body and how wide it is; and how large its
/// marking is printed.
pub(crate) struct Chip {
    pub(crate) body: Point,
    pub(crate) leads: [usize; SIDES],
    pub(crate) pitch: f64,
    pub(crate) reach: f64,
    pub(crate) lead_width: f64,
    pub(crate) marking: f64,
}

/// Which way a two-ended part's ends point: left and right, or up and down.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Turn {
    Across,
    Down,
}

/// The chip passives: a resistor, printed with its value, and a ceramic capacitor.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Passive {
    Resistor,
    Capacitor,
}

/// A row of chip passives: its first part's middle, how many, and the step to the next.
pub(crate) type Row = (Point, usize, Point);

/// A part placed on the board, by its middle.
pub(crate) enum Placed {
    /// The red display of four digits behind its window.
    Display(Point),
    /// The power light and the status lights, in a row from the first's middle.
    Lights(Point),
    /// A chip with gull-wing leads.
    Chip(&'static Chip, Point),
    /// A chip whose leads pass through the board.
    Dip(&'static Chip, Point),
    /// The crystal in its metal can.
    Crystal(Point),
    /// An electrolytic capacitor standing on its leads, seen from above, and its diameter.
    Radial(Point, f64),
    /// An electrolytic capacitor in a can on a plastic base, and its diameter.
    Can(Point, f64),
    /// A shielded power inductor.
    Inductor(Point),
    /// A header of pins, its columns and rows: shrouded where it has two columns.
    Header(Point, (usize, usize)),
    /// A plated mounting hole.
    Hole(Point),
    /// A fiducial mark for the placing machine.
    Fiducial(Point),
    /// A test point.
    TestPoint(Point),
    /// The board's name and revision in the silkscreen.
    Title(Point),
}
