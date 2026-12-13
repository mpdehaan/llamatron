// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The circuit board seen under the window's glass: its size and seed, where each part stands, each package's real
//! proportions, the copper's widths and gaps, the materials' colors, and the SVG names it is written in. Lengths are
//! in the drawing's units, ten to a millimeter, so that each part keeps its real size.

use crate::circuit_board::plan::{Chip, Passive, Placed, Row, Turn};

/// The files the boot's art is written to, in the folder named or in the window's page: the board's picture, all
/// that never changes drawn once, and over it what the page lights and the printed words, which the page draws in
/// its own fonts; and the board's seed.
pub(crate) const ART_FOLDER: &str = "src/ux/tauri/web/art";
pub(crate) const PICTURE_FILE: &str = "board.jpg";
pub(crate) const LIVE_FILE: &str = "board_live.svg";
pub(crate) const SEED: u64 = 0x11a3_a7c0_2026;
/// The picture's pixels to each of the drawing's units, sharp on a screen of double density, and its quality, 1 to
/// 100.
pub(crate) const PICTURE_SCALE: f32 = 2.0;
pub(crate) const PICTURE_QUALITY: u8 = 85;

/// The board, as wide and tall as the smallest window the page must look right in, a quarter again, and how close to
/// its edges copper may run.
pub(crate) const WIDTH: f64 = 1600.0;
pub(crate) const HEIGHT: f64 = 1000.0;
pub(crate) const EDGE: f64 = 12.0;

/// The packages with gull-wing leads, as their makers' drawings give them: the body, how many leads on its top,
/// right, bottom and left sides, how far apart, how far each reaches past the body and how wide it is, and how
/// large its marking is printed.
pub(crate) const QFP_100: Chip = Chip {
    body: (140.0, 140.0),
    leads: [25, 25, 25, 25],
    pitch: 5.0,
    reach: 10.0,
    lead_width: 2.2,
    marking: 13.0,
};
pub(crate) const QFP_64: Chip = Chip {
    body: (100.0, 100.0),
    leads: [16, 16, 16, 16],
    pitch: 5.0,
    reach: 10.0,
    lead_width: 2.2,
    marking: 11.0,
};
pub(crate) const TSSOP_20: Chip = Chip {
    body: (65.0, 44.0),
    leads: [10, 0, 10, 0],
    pitch: 6.5,
    reach: 10.0,
    lead_width: 2.6,
    marking: 7.0,
};
pub(crate) const SOIC_8: Chip = Chip {
    body: (49.0, 39.0),
    leads: [4, 0, 4, 0],
    pitch: 12.7,
    reach: 10.5,
    lead_width: 4.2,
    marking: 6.5,
};
pub(crate) const SOIC_16: Chip = Chip {
    body: (99.0, 39.0),
    leads: [8, 0, 8, 0],
    pitch: 12.7,
    reach: 10.5,
    lead_width: 4.2,
    marking: 7.5,
};
/// A chip whose leads pass through the board in two rows: its body, its pins, how far apart, and the rows' spacing.
pub(crate) const DIP_16: Chip = Chip {
    body: (193.0, 64.0),
    leads: [8, 0, 8, 0],
    pitch: 25.4,
    reach: 6.0,
    lead_width: 12.0,
    marking: 11.0,
};
pub(crate) const DIP_ROWS: f64 = 76.2;
pub(crate) const DIP_PAD: f64 = 8.5;
pub(crate) const DIP_HOLE: f64 = 4.2;
pub(crate) const DIP_NOTCH: f64 = 8.0;

/// The chip passives: a body's length and width.
pub(crate) const SIZE_0603: (f64, f64) = (16.0, 8.0);
pub(crate) const SIZE_0805: (f64, f64) = (20.0, 12.5);

/// Where each part stands. The main glass shows the board from about (390, 215) to (1545, 875), the sidebar's list
/// from (25, 305) to (405, 790): the display, its lights and the larger chips stand where the main glass shows them.
pub(crate) const PLACED: &[Placed] = &[
    Placed::Display((1250.0, 330.0)),
    Placed::Lights((880.0, 300.0)),
    Placed::Chip(&QFP_100, (700.0, 570.0)),
    Placed::Chip(&QFP_64, (1135.0, 625.0)),
    Placed::Chip(&SOIC_8, (960.0, 440.0)),
    Placed::Chip(&TSSOP_20, (1430.0, 560.0)),
    Placed::Chip(&SOIC_16, (1380.0, 790.0)),
    Placed::Dip(&DIP_16, (900.0, 800.0)),
    Placed::Chip(&SOIC_16, (290.0, 420.0)),
    Placed::Chip(&TSSOP_20, (300.0, 650.0)),
    Placed::Chip(&SOIC_8, (1500.0, 90.0)),
    Placed::Crystal((520.0, 440.0)),
    Placed::Radial((530.0, 300.0), 100.0),
    Placed::Can((480.0, 690.0), 63.0),
    Placed::Can((560.0, 800.0), 50.0),
    Placed::Can((1260.0, 470.0), 50.0),
    Placed::Inductor((660.0, 330.0)),
    Placed::Header((120.0, 560.0), (2, 10)),
    Placed::Header((1050.0, 960.0), (12, 1)),
    Placed::Hole((450.0, 840.0)),
    Placed::Hole((1510.0, 250.0)),
    Placed::Hole((60.0, 960.0)),
    Placed::Fiducial((430.0, 250.0)),
    Placed::Fiducial((1520.0, 860.0)),
    Placed::Fiducial((230.0, 760.0)),
    Placed::TestPoint((1010.0, 530.0)),
    Placed::TestPoint((1290.0, 640.0)),
    Placed::TestPoint((800.0, 700.0)),
    Placed::Title((1330.0, 922.0)),
];

/// The rows of chip passives, by their kind and which way their ends point: each row's first
/// part's middle, how many, and the step to the next.
pub(crate) const ROWS: [(Passive, Turn, &[Row]); 4] = [
    (Passive::Capacitor, Turn::Down, &CAPACITORS_DOWN),
    (Passive::Capacitor, Turn::Across, &CAPACITORS_ACROSS),
    (Passive::Resistor, Turn::Down, &RESISTORS_DOWN),
    (Passive::Resistor, Turn::Across, &RESISTORS_ACROSS),
];
const CAPACITORS_DOWN: [Row; 1] = [((598.0, 480.0), 4, (0.0, 18.0))];
const CAPACITORS_ACROSS: [Row; 11] = [
    ((790.0, 685.0), 3, (30.0, 0.0)),
    ((1040.0, 535.0), 3, (30.0, 0.0)),
    ((1222.0, 590.0), 4, (0.0, 16.0)),
    ((1030.0, 430.0), 2, (0.0, 20.0)),
    ((1470.0, 650.0), 3, (0.0, 18.0)),
    ((360.0, 520.0), 5, (0.0, 18.0)),
    ((700.0, 455.0), 3, (30.0, 0.0)),
    ((700.0, 880.0), 5, (30.0, 0.0)),
    ((1440.0, 470.0), 3, (0.0, 18.0)),
    ((1290.0, 720.0), 4, (30.0, 0.0)),
    ((420.0, 130.0), 6, (30.0, 0.0)),
];
const RESISTORS_DOWN: [Row; 7] = [
    ((820.0, 400.0), 8, (14.0, 0.0)),
    ((1350.0, 650.0), 6, (16.0, 0.0)),
    ((250.0, 740.0), 6, (15.0, 0.0)),
    ((1150.0, 880.0), 6, (15.0, 0.0)),
    ((1010.0, 250.0), 8, (14.0, 0.0)),
    ((150.0, 860.0), 9, (15.0, 0.0)),
    ((1250.0, 120.0), 8, (14.0, 0.0)),
];
const RESISTORS_ACROSS: [Row; 5] = [
    ((600.0, 700.0), 6, (0.0, 14.0)),
    ((1120.0, 760.0), 5, (0.0, 15.0)),
    ((230.0, 520.0), 7, (0.0, 15.0)),
    ((1330.0, 410.0), 4, (0.0, 15.0)),
    ((470.0, 560.0), 5, (0.0, 15.0)),
];

/// The copper: a signal's width and a power trace's, the least gap between copper, how far apart a run's traces
/// stand once spread, how far a run's vias stagger, and a via's ring and hole.
pub(crate) const SIGNAL: f64 = 2.2;
pub(crate) const POWER: f64 = 7.0;
pub(crate) const GAP: f64 = 1.6;
pub(crate) const SPREAD: f64 = 8.0;
pub(crate) const STAGGER: f64 = 14.0;
pub(crate) const VIA: (f64, f64) = (4.5, 1.8);
/// The share of a chip side's leads in runs, the leads a run takes, and the lengths of a run's straight stretches
/// and its slanted jog.
pub(crate) const RUN_SHARE: f64 = 0.8;
pub(crate) const RUN_LEADS: (f64, f64) = (3.0, 9.0);
pub(crate) const RUN_STRAIGHT: (f64, f64) = (8.0, 70.0);
pub(crate) const RUN_JOG: (f64, f64) = (8.0, 60.0);
/// The runs that wander the board between vias: how many the seed tries, how many traces a run has at most, the share
/// that run across rather than down and the share of power traces, and the lengths of their stretches.
pub(crate) const WANDER_TRIES: usize = 9000;
pub(crate) const WANDER_TRACES: f64 = 7.0;
pub(crate) const ACROSS_SHARE: f64 = 0.62;
pub(crate) const POWER_SHARE: f64 = 0.08;
pub(crate) const WANDER_STRAIGHT: (f64, f64) = (20.0, 260.0);
pub(crate) const WANDER_JOG: (f64, f64) = (10.0, 90.0);
/// The share of the board's vias left bare of the solder mask, tinned.
pub(crate) const BARE_VIAS: f64 = 0.3;
/// The copper poured over the board's open ground: each pour's corners, its corners' bevel, and the gap it keeps from
/// other copper.
pub(crate) const POURS: [(f64, f64, f64, f64); 4] = [
    (395.0, 220.0, 790.0, 480.0),
    (1000.0, 690.0, 1540.0, 870.0),
    (30.0, 310.0, 400.0, 790.0),
    (380.0, 900.0, 1600.0, 1000.0),
];
pub(crate) const POUR_BEVEL: f64 = 30.0;
pub(crate) const POUR_GAP: f64 = 4.0;

/// The parts: a chip's pad beyond its lead, a lead's shoulder, a body's bevel and corner, its pin-one dimple and its
/// mold's ejector marks; a passive's ends and its pads; the electrolytic can's base and stripe; the crystal; the
/// inductor; a header's pitch, posts and shroud; a mounting hole; a fiducial; a test point.
pub(crate) const PAD_BEYOND: f64 = 3.5;
pub(crate) const PAD_UNDER: f64 = 2.0;
pub(crate) const PAD_WIDER: f64 = 0.8;
pub(crate) const BEVEL: f64 = 2.2;
pub(crate) const BODY_CORNER: f64 = 1.5;
pub(crate) const DIMPLE: f64 = 3.6;
pub(crate) const DIMPLE_INSET: f64 = 10.0;
pub(crate) const EJECTOR: f64 = 8.0;
pub(crate) const EJECTOR_SMALLEST: f64 = 90.0;
pub(crate) const END_SHARE: f64 = 0.22;
pub(crate) const PASSIVE_PAD: f64 = 0.42;
pub(crate) const PASSIVE_PAD_WIDER: f64 = 1.15;
pub(crate) const CAN_BASE: f64 = 1.08;
pub(crate) const CAN_CHAMFER: f64 = 0.22;
pub(crate) const CAN_STRIPE: f64 = 0.42;
pub(crate) const CAN_TERMINAL: (f64, f64) = (14.0, 9.0);
pub(crate) const VENT: f64 = 0.32;
pub(crate) const SLEEVE: f64 = 0.86;
pub(crate) const CRYSTAL_SIZE: (f64, f64) = (115.0, 47.0);
pub(crate) const CRYSTAL_FLANGE: f64 = 5.0;
pub(crate) const INDUCTOR_SIDE: f64 = 58.0;
pub(crate) const INDUCTOR_CORNER: f64 = 7.0;
pub(crate) const INDUCTOR_CORE: f64 = 0.34;
pub(crate) const HEADER_PITCH: f64 = 25.4;
pub(crate) const POST: f64 = 6.4;
pub(crate) const POST_TIP: f64 = 0.45;
pub(crate) const SHROUD_MARGIN: (f64, f64) = (25.0, 20.0);
pub(crate) const SHROUD_WALL: f64 = 9.0;
pub(crate) const SHROUD_KEY: f64 = 45.0;
pub(crate) const HOLE: (f64, f64) = (34.0, 20.0);
pub(crate) const HOLE_VIAS: usize = 8;
pub(crate) const FIDUCIAL: (f64, f64) = (5.0, 15.0);
pub(crate) const TEST_POINT: f64 = 7.0;
/// The silkscreen: its line width, how far an outline stands off its part, a reference's size and gap, and the
/// title's size.
pub(crate) const SILK_LINE: f64 = 1.4;
pub(crate) const SILK_MARGIN: f64 = 4.0;
pub(crate) const REFERENCE_SIZE: f64 = 9.0;
pub(crate) const REFERENCE_GAP: f64 = 6.0;
pub(crate) const TITLE_SIZE: f64 = 24.0;
pub(crate) const SUBTITLE_SIZE: f64 = 10.0;
/// How far a part's keep-out reaches past it, for the copper.
pub(crate) const KEEP_OUT: f64 = 3.0;
/// A printed number: the passives' codes and the chips' date codes are drawn from these ranges.
pub(crate) const CODES: (f64, f64) = (100.0, 999.0);
pub(crate) const DATE_CODES: (f64, f64) = (2401.0, 2652.0);
/// The crystal's frequencies, one of which it is marked with.
pub(crate) const FREQUENCIES: [&str; 3] = ["16.000", "867.5309", "24.576"];

/// The lights: a light's package, how far apart they stand, how far a lit one's glow reaches, and each light's
/// classes, color and glow, the power light first, every other status light flickering as the box turns off.
pub(crate) const LIGHT_GAP: f64 = 36.0;
pub(crate) const GLOW_RADIUS: f64 = 34.0;
pub(crate) const LIGHTS: [(&str, &str, &str); 5] = [
    (POWER_CLASS, POWER_LIGHT, POWER_GLOW),
    (FLICKERING_CLASS, STATUS_LIGHT, STATUS_GLOW),
    (STATUS_CLASS, STATUS_LIGHT, STATUS_GLOW),
    (FLICKERING_CLASS, STATUS_LIGHT, STATUS_GLOW),
    (STATUS_CLASS, STATUS_LIGHT, STATUS_GLOW),
];

/// The red display, a module of four digits behind a red window: its body, its face's margin, each digit's height,
/// width, pitch and slant in degrees, a segment's thickness and the gap between segments, and a point's radius.
pub(crate) const DIGITS: usize = 4;
pub(crate) const DISPLAY_BODY: (f64, f64) = (302.0, 140.0);
pub(crate) const FACE_MARGIN: f64 = 9.0;
pub(crate) const DIGIT_HEIGHT: f64 = 100.0;
pub(crate) const DIGIT_WIDTH: f64 = 50.0;
pub(crate) const DIGIT_PITCH: f64 = 72.0;
pub(crate) const SLANT: f64 = -9.0;
pub(crate) const SEGMENT: f64 = 9.0;
pub(crate) const SEGMENT_GAP: f64 = 2.2;
pub(crate) const POINT_RADIUS: f64 = 5.5;

/// The colors: the solder mask over bare board and over copper, bare board, the silkscreen, a chip's epoxy and its
/// laser marking, a resistor's top and its printing, the capacitor's ceramic, the plastic of headers and cans, and the
/// lights and the display.
pub(crate) const MASK: &str = "#0f4a2b";
pub(crate) const MASK_COPPER: &str = "#2f7a3b";
pub(crate) const LAMINATE: &str = "#b9b48a";
pub(crate) const SILK: &str = "#f3f2ea";
pub(crate) const EPOXY_EDGE: &str = "#121315";
pub(crate) const LASER: &str = "#a3a6a9";
pub(crate) const DIMPLE_COLOR: &str = "#101113";
pub(crate) const EJECTOR_COLOR: &str = "#232427";
pub(crate) const RESISTOR_TOP: &str = "#141414";
pub(crate) const RESISTOR_PRINT: &str = "#e9e9e4";
pub(crate) const PLASTIC: &str = "#1a1a1b";
pub(crate) const CAVITY: &str = "#070707";
pub(crate) const HOLE_COLOR: &str = "#050505";
pub(crate) const STRIPE_COLOR: &str = "#16171a";
pub(crate) const SLEEVE_COLOR: &str = "#1c2b4f";
pub(crate) const SLEEVE_STRIPE: &str = "#a9b2c4";
pub(crate) const VENT_COLOR: &str = "#6f757b";
pub(crate) const CRYSTAL_INK: &str = "#2a2c2f";
pub(crate) const INDUCTOR_INK: &str = "#c9cbcd";
pub(crate) const LIGHT_LENS: &str = "#dfe6de";
pub(crate) const LIGHT_DIE: &str = "#6d6f66";
pub(crate) const POWER_LIGHT: &str = "#4dff9a";
pub(crate) const STATUS_LIGHT: &str = "#ffb03a";
pub(crate) const DISPLAY_FACE: &str = "#140505";
pub(crate) const DISPLAY_UNLIT: &str = "#3a0d0a";
pub(crate) const RELIEF: &str = "#0a2a18";
pub(crate) const CRYSTAL_EDGE: &str = "#7a8187";
/// A gold post's tip, its four faces from the top round to the left, lit from the top left.
pub(crate) const POST_FACES: [&str; 4] = ["#fff1bd", "#a8802c", "#7f5e1d", "#ecc96f"];
/// The silkscreen's mark of a capacitor's plus side.
pub(crate) const PLUS_MARK: &str = "+";

/// The gradients and filters, by their names: the solder, a lead's metal across and down, the epoxy's face, a can's
/// aluminum and its sheen, the crystal's can, a post's gold, the ceramic, a plated hole, the lights' glows, the red
/// window, the light over the board; the mask's texture, the copper raised under the mask, the parts' shadows, the
/// epoxy's grain and the display's bloom.
pub(crate) const SOLDER: &str = "solder";
pub(crate) const LEAD_ACROSS: &str = "lead-across";
pub(crate) const LEAD_DOWN: &str = "lead-down";
pub(crate) const FACE: &str = "face";
pub(crate) const ALUMINUM: &str = "aluminum";
pub(crate) const SHEEN: &str = "sheen";
pub(crate) const CRYSTAL_METAL: &str = "crystal-metal";
pub(crate) const GOLD: &str = "gold";
pub(crate) const CERAMIC: &str = "ceramic";
pub(crate) const BARREL: &str = "barrel";
pub(crate) const POWER_GLOW: &str = "power-glow";
pub(crate) const STATUS_GLOW: &str = "status-glow";
pub(crate) const RED_WINDOW: &str = "red-window";
pub(crate) const ROOM_LIGHT: &str = "room-light";
pub(crate) const TEXTURE: &str = "texture";
pub(crate) const RAISED: &str = "raised";
pub(crate) const SHADOW: &str = "shadow";
pub(crate) const GRAIN: &str = "grain";
pub(crate) const BLOOM: &str = "bloom";
pub(crate) const CLEARANCE: &str = "clearance";

/// The SVG's element and attribute names, and the classes the page's style sheet and boot read.
pub(crate) const SVG: &str = "svg";
pub(crate) const SVG_SPACE: &str = "http://www.w3.org/2000/svg";
pub(crate) const GROUP: &str = "g";
pub(crate) const RECT: &str = "rect";
pub(crate) const CIRCLE: &str = "circle";
pub(crate) const POLYLINE: &str = "polyline";
pub(crate) const POLYGON: &str = "polygon";
pub(crate) const PATH: &str = "path";
pub(crate) const TEXT: &str = "text";
pub(crate) const DEFS: &str = "defs";
pub(crate) const MASK_ELEMENT: &str = "mask";
pub(crate) const LINEAR: &str = "linearGradient";
pub(crate) const RADIAL: &str = "radialGradient";
pub(crate) const STOP: &str = "stop";
pub(crate) const FILTER: &str = "filter";
pub(crate) const XMLNS: &str = "xmlns";
pub(crate) const VIEW_BOX: &str = "viewBox";
pub(crate) const ASPECT: &str = "preserveAspectRatio";
pub(crate) const ASPECT_SLICE: &str = "xMidYMid slice";
pub(crate) const CLASS: &str = "class";
pub(crate) const STYLE: &str = "style";
pub(crate) const ID: &str = "id";
pub(crate) const X: &str = "x";
pub(crate) const Y: &str = "y";
pub(crate) const CX: &str = "cx";
pub(crate) const CY: &str = "cy";
pub(crate) const R: &str = "r";
pub(crate) const RX: &str = "rx";
pub(crate) const D: &str = "d";
pub(crate) const WIDTH_NAME: &str = "width";
pub(crate) const HEIGHT_NAME: &str = "height";
pub(crate) const FILL: &str = "fill";
pub(crate) const OPACITY: &str = "opacity";
pub(crate) const STROKE: &str = "stroke";
pub(crate) const STROKE_WIDTH: &str = "stroke-width";
pub(crate) const LINE_CAP: &str = "stroke-linecap";
pub(crate) const LINE_JOIN: &str = "stroke-linejoin";
pub(crate) const ROUND: &str = "round";
pub(crate) const POINTS: &str = "points";
pub(crate) const TRANSFORM: &str = "transform";
pub(crate) const FILTER_NAME: &str = "filter";
pub(crate) const MASK_NAME: &str = "mask";
pub(crate) const ANCHOR: &str = "text-anchor";
pub(crate) const MIDDLE: &str = "middle";
pub(crate) const FONT_SIZE: &str = "font-size";
pub(crate) const OFFSET: &str = "offset";
pub(crate) const STOP_COLOR: &str = "stop-color";
pub(crate) const STOP_OPACITY: &str = "stop-opacity";
pub(crate) const UNITS: &str = "filterUnits";
pub(crate) const GRADIENT_UNITS: &str = "gradientUnits";
pub(crate) const USER_SPACE: &str = "userSpaceOnUse";
pub(crate) const SPREAD_METHOD: &str = "spreadMethod";
pub(crate) const REPEAT: &str = "repeat";
pub(crate) const BLACK: &str = "#000000";
pub(crate) const WHITE: &str = "#ffffff";
pub(crate) const NONE: &str = "none";
pub(crate) const FULL: &str = "100%";
/// Between a point's two numbers, and between points.
pub(crate) const POINT_JOIN: &str = ",";
pub(crate) const POINTS_JOIN: &str = " ";
/// The XML comment the header stands in.
pub(crate) const COMMENT_START: &str = "<!--";
pub(crate) const COMMENT_END: &str = "-->\n";
pub(crate) const X1: &str = "x1";
pub(crate) const Y1: &str = "y1";
pub(crate) const X2: &str = "x2";
pub(crate) const Y2: &str = "y2";
pub(crate) const FX: &str = "fx";
pub(crate) const FY: &str = "fy";
/// The filters' steps, their attributes and their values.
pub(crate) const TURBULENCE: &str = "feTurbulence";
pub(crate) const COLOR_MATRIX: &str = "feColorMatrix";
pub(crate) const COMPOSITE: &str = "feComposite";
pub(crate) const GAUSSIAN_BLUR: &str = "feGaussianBlur";
pub(crate) const SPECULAR_LIGHTING: &str = "feSpecularLighting";
pub(crate) const DISTANT_LIGHT: &str = "feDistantLight";
pub(crate) const OFFSET_FILTER: &str = "feOffset";
pub(crate) const FLOOD: &str = "feFlood";
pub(crate) const MERGE: &str = "feMerge";
pub(crate) const MERGE_NODE: &str = "feMergeNode";
pub(crate) const COMPONENT_TRANSFER: &str = "feComponentTransfer";
pub(crate) const FUNC_ALPHA: &str = "feFuncA";
pub(crate) const TYPE: &str = "type";
pub(crate) const BASE_FREQUENCY: &str = "baseFrequency";
pub(crate) const NUM_OCTAVES: &str = "numOctaves";
pub(crate) const RESULT: &str = "result";
pub(crate) const IN: &str = "in";
pub(crate) const IN2: &str = "in2";
pub(crate) const OPERATOR: &str = "operator";
pub(crate) const K1: &str = "k1";
pub(crate) const K2: &str = "k2";
pub(crate) const K3: &str = "k3";
pub(crate) const K4: &str = "k4";
pub(crate) const VALUES: &str = "values";
pub(crate) const STD_DEVIATION: &str = "stdDeviation";
pub(crate) const SURFACE_SCALE: &str = "surfaceScale";
pub(crate) const SPECULAR_CONSTANT: &str = "specularConstant";
pub(crate) const SPECULAR_EXPONENT: &str = "specularExponent";
pub(crate) const LIGHTING_COLOR: &str = "lighting-color";
pub(crate) const AZIMUTH: &str = "azimuth";
pub(crate) const ELEVATION: &str = "elevation";
pub(crate) const DX: &str = "dx";
pub(crate) const DY: &str = "dy";
pub(crate) const FLOOD_COLOR: &str = "flood-color";
pub(crate) const FLOOD_OPACITY: &str = "flood-opacity";
pub(crate) const SLOPE: &str = "slope";
pub(crate) const FRACTAL_NOISE: &str = "fractalNoise";
pub(crate) const MATRIX: &str = "matrix";
pub(crate) const ARITHMETIC: &str = "arithmetic";
pub(crate) const OPERATOR_IN: &str = "in";
pub(crate) const OPERATOR_OUT: &str = "out";
pub(crate) const LINEAR_KIND: &str = "linear";
pub(crate) const SOURCE_ALPHA: &str = "SourceAlpha";
pub(crate) const SOURCE_GRAPHIC: &str = "SourceGraphic";
/// The names of the filters' steps.
pub(crate) const BLOTCHES: &str = "blotches";
pub(crate) const GRAINS: &str = "grains";
pub(crate) const BLOTCHED: &str = "blotched";
pub(crate) const HEIGHTS: &str = "heights";
pub(crate) const SHINES: &str = "shines";
pub(crate) const LIT: &str = "lit";
pub(crate) const MOVED: &str = "moved";
pub(crate) const RIM_NAME: &str = "rim";
pub(crate) const DARK: &str = "dark";
pub(crate) const SHADE: &str = "shade";
pub(crate) const NEAR: &str = "near";
pub(crate) const FAR: &str = "far";
/// The classes of the board's layers: the solder pads and openings of the mask, the parts, the
/// lights' glows and the display.
pub(crate) const PADS_CLASS: &str = "pads";
pub(crate) const PARTS_CLASS: &str = "parts";
pub(crate) const GLOWS_CLASS: &str = "glows";
pub(crate) const PRINT_CLASS: &str = "print";
pub(crate) const DISPLAY_MODULE_CLASS: &str = "display-module";
/// Each segment of a digit by its letter, as a seven-segment display names them, between two of
/// its corners: the top left, top right, middle left, middle right, bottom left and bottom right;
/// and the point's letter.
pub(crate) const SEGMENTS: [(&str, usize, usize); 7] = [
    ("a", 0, 1),
    ("b", 1, 3),
    ("c", 3, 5),
    ("d", 4, 5),
    ("e", 2, 4),
    ("f", 0, 2),
    ("g", 2, 3),
];
pub(crate) const POINT_LETTER: &str = "p";
/// The board's chance of either of two ways, the columns of a shrouded header, and a pour's
/// corners once beveled.
pub(crate) const EVEN: f64 = 0.5;
pub(crate) const SHROUDED_COLUMNS: usize = 2;
pub(crate) const BEVELED_CORNERS: usize = 8;
pub(crate) const MARKING_CLASS: &str = "marking";
pub(crate) const SILK_CLASS: &str = "silkscreen";
pub(crate) const POWER_CLASS: &str = "light power-light";
pub(crate) const STATUS_CLASS: &str = "light status-light";
pub(crate) const FLICKERING_CLASS: &str = "light status-light flickers";
pub(crate) const LIT_CLASS: &str = "lit";
pub(crate) const LIGHT_INDEX: &str = "--light: ";
pub(crate) const DISPLAY_CLASS: &str = "display";
pub(crate) const DIGIT_CLASS: &str = "display-digit";
pub(crate) const SEGMENT_CLASS: &str = "segment";
pub(crate) const SEGMENT_NAME: &str = "data-segment";
pub(crate) const HEADER: &str = " llamatron: a music program. Copyright (C) 2026  Michael DeHaan. \
SPDX-License-Identifier: GPL-3.0-or-later. Written by llamatron-helper generate-boot-art from its seed; never edited \
by hand. ";
