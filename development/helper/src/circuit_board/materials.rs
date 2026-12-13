// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The board's materials, lit from its top left as a photograph of it is: the solder's domed
//! shine, the leads' tin, the epoxy, the cans' brushed aluminum, the posts' gold, the ceramic,
//! the plated holes, the lights' glows, the display's red window and the room's light over the
//! board; and the filters that give the solder mask its uneven thickness and grain, raise the
//! copper under it, cast the parts' shadows, grain the epoxy, and bloom the display's lit
//! segments.

use llamatron_exporters::xml::Element;
use llamatron_math::constants::units::PAIR;

use super::svg::number;
use crate::constants::board::{
    ALUMINUM, ARITHMETIC, AZIMUTH, BARREL, BASE_FREQUENCY, BLACK, BLOOM, BLOTCHED, BLOTCHES,
    CERAMIC, COLOR_MATRIX, COMPONENT_TRANSFER, COMPOSITE, CRYSTAL_METAL, CX, CY, DARK, DEFS,
    DISTANT_LIGHT, DX, DY, ELEVATION, FACE, FAR, FILTER, FLOOD, FLOOD_COLOR, FLOOD_OPACITY,
    FRACTAL_NOISE, FUNC_ALPHA, FX, FY, GAUSSIAN_BLUR, GOLD, GRADIENT_UNITS, GRAIN, GRAINS, HEIGHT,
    HEIGHTS, HEIGHT_NAME, ID, IN, IN2, K1, K2, K3, K4, LEAD_ACROSS, LEAD_DOWN, LIGHTING_COLOR,
    LINEAR, LINEAR_KIND, LIT, MATRIX, MERGE, MERGE_NODE, MOVED, NEAR, NUM_OCTAVES, OFFSET,
    OFFSET_FILTER, OPERATOR, OPERATOR_IN, OPERATOR_OUT, POWER_GLOW, POWER_LIGHT, R, RADIAL, RAISED,
    RED_WINDOW, REPEAT, RESULT, RIM_NAME, ROOM_LIGHT, SHADE, SHADOW, SHEEN, SHINES, SLOPE, SOLDER,
    SOURCE_ALPHA, SOURCE_GRAPHIC, SPECULAR_CONSTANT, SPECULAR_EXPONENT, SPECULAR_LIGHTING,
    SPREAD_METHOD, STATUS_GLOW, STATUS_LIGHT, STD_DEVIATION, STOP, STOP_COLOR, STOP_OPACITY,
    SURFACE_SCALE, TEXTURE, TURBULENCE, TYPE, UNITS, USER_SPACE, VALUES, WHITE, WIDTH, WIDTH_NAME,
    X, X1, X2, Y, Y1, Y2,
};

/// A gradient's stop: where along it, its color and its opacity.
type Stop = (f64, &'static str, f64);

const SOLDER_STOPS: [Stop; 4] = [
    (0.0, "#fbfcfd", 1.0),
    (0.35, "#dadee2", 1.0),
    (0.75, "#a7adb3", 1.0),
    (1.0, "#80868c", 1.0),
];
const LEAD_STOPS: [Stop; 4] = [
    (0.0, "#8a9197", 1.0),
    (0.3, "#eef0f2", 1.0),
    (0.62, "#c1c6ca", 1.0),
    (1.0, "#949aa0", 1.0),
];
const FACE_STOPS: [Stop; 2] = [(0.0, "#2c2d31", 1.0), (1.0, "#17181b", 1.0)];
const ALUMINUM_STOPS: [Stop; 3] = [
    (0.0, "#d6dade", 1.0),
    (0.5, "#bfc4c9", 1.0),
    (1.0, "#d6dade", 1.0),
];
const SHEEN_STOPS: [Stop; 4] = [
    (0.0, WHITE, 0.35),
    (0.45, WHITE, 0.0),
    (0.55, BLACK, 0.0),
    (1.0, BLACK, 0.3),
];
const CRYSTAL_STOPS: [Stop; 5] = [
    (0.0, "#7f868c", 1.0),
    (0.2, "#f3f5f6", 1.0),
    (0.45, "#c9ced2", 1.0),
    (0.8, "#959ca2", 1.0),
    (1.0, "#656c72", 1.0),
];
const GOLD_STOPS: [Stop; 3] = [
    (0.0, "#fde7a2", 1.0),
    (0.5, "#d8ab48", 1.0),
    (1.0, "#93691f", 1.0),
];
const CERAMIC_STOPS: [Stop; 3] = [
    (0.0, "#d2ba8e", 1.0),
    (0.5, "#b49868", 1.0),
    (1.0, "#866b44", 1.0),
];
const BARREL_STOPS: [Stop; 3] = [
    (0.0, BLACK, 1.0),
    (0.72, "#0b0b0b", 1.0),
    (1.0, "#6b7075", 1.0),
];
const RED_WINDOW_STOPS: [Stop; 4] = [
    (0.0, "#ffd0c8", 0.22),
    (0.12, "#ff6a50", 0.08),
    (0.55, "#8a0c06", 0.12),
    (1.0, "#2a0000", 0.3),
];
const ROOM_STOPS: [Stop; 4] = [
    (0.0, WHITE, 0.12),
    (0.4, WHITE, 0.0),
    (0.7, BLACK, 0.0),
    (1.0, BLACK, 0.3),
];
/// A light's glow: strong at its middle, gone at its edge.
const GLOW_SHARES: [(f64, f64); 3] = [(0.0, 0.95), (0.22, 0.45), (1.0, 0.0)];

/// A linear gradient's ends, and a radial one's middle, radius and focus, by their names.
const ENDS: [&str; 4] = [X1, Y1, X2, Y2];
const DOME_NAMES: [&str; 5] = [CX, CY, R, FX, FY];
/// Where a gradient runs, as shares of what it fills: from the top left to the bottom right,
/// down, or across.
const DIAGONAL: [f64; 4] = [0.0, 0.0, 1.0, 1.0];
const DOWNWARD: [f64; 4] = [0.0, 0.0, 0.0, 1.0];
const ACROSS: [f64; 4] = [0.0, 0.0, 1.0, 0.0];
const WHOLE_BOARD: [f64; 4] = [0.0, 0.0, WIDTH, HEIGHT];
/// A domed shine's middle, its radius and its focus toward the top left.
const DOME: [f64; 5] = [0.5, 0.5, 0.75, 0.36, 0.3];
/// The brushed rings of a can's top, as a share of its radius.
const RINGS: [f64; 5] = [0.5, 0.5, 0.045, 0.5, 0.5];
const CENTERED: [f64; 5] = [0.5, 0.5, 0.5, 0.5, 0.5];

/// The mask's thickness: how coarse its blotches are, in how many octaves, and how much they
/// lighten and darken it; how fine its grain is and how strong; the epoxy's grain.
const BLOTCH: (&str, &str, f64) = ("0.006", "3", 0.5);
const MASK_GRAIN: (&str, &str, f64) = ("0.9", "1", 0.12);
const EPOXY_GRAIN: (&str, &str, f64) = ("1.3", "2", 0.35);
/// Noise turned gray from its green channel, fully opaque.
const GRAY_NOISE: &str = "0 1 0 0 0 0 1 0 0 0 0 1 0 0 0 0 0 0 0 1";
/// The copper's rise: how soft its edge, how high, how strong its shine and how tight, the
/// light's color, from where and how high it shines, how far its dark rim falls and how dark.
const RISE_SOFTNESS: &str = "1.3";
const RISE_HEIGHT: &str = "3";
const SHINE: (&str, &str) = ("1.1", "28");
const SHINE_COLOR: &str = "#f4ffea";
const LIGHT_FROM: (&str, &str) = ("225", "28");
const RIM: (&str, &str, &str) = ("0.9", "1.1", "0.35");
/// The parts' shadows: how soft, how far they fall, and how dark.
const SHADOW_SOFTNESS: &str = "2.6";
const SHADOW_FALL: (&str, &str) = ("2.8", "3.4");
const SHADOW_DARKNESS: &str = "0.6";
/// The display's bloom: its near glow's softness and its far one's.
const BLOOMS: [&str; 2] = ["4", "13"];
/// After a noise's name, its colored noise before it is turned gray.
const RAW: &str = "-raw";

/// What a filter covers: the whole board, or what it is set on and a little round it.
#[derive(Clone, Copy, PartialEq)]
enum Reach {
    CircuitBoard,
    Part,
}

/// The board's gradients and filters.
pub(crate) fn definitions() -> Element {
    let mut defs = Element::new(DEFS, &[]);
    let linears: &[(&str, &[Stop], &[f64])] = &[
        (LEAD_ACROSS, &LEAD_STOPS, &ACROSS),
        (LEAD_DOWN, &LEAD_STOPS, &DOWNWARD),
        (FACE, &FACE_STOPS, &DIAGONAL),
        (SHEEN, &SHEEN_STOPS, &DIAGONAL),
        (CRYSTAL_METAL, &CRYSTAL_STOPS, &DOWNWARD),
        (GOLD, &GOLD_STOPS, &DIAGONAL),
        (CERAMIC, &CERAMIC_STOPS, &DOWNWARD),
        (RED_WINDOW, &RED_WINDOW_STOPS, &DOWNWARD),
    ];
    for &(name, stops, way) in linears {
        gradient(&mut defs, (LINEAR, name), (&ENDS, way), stops);
    }
    let radials: &[(&str, &[Stop], &[f64])] = &[
        (SOLDER, &SOLDER_STOPS, &DOME),
        (BARREL, &BARREL_STOPS, &CENTERED),
        (ALUMINUM, &ALUMINUM_STOPS, &RINGS),
    ];
    for &(name, stops, shape) in radials {
        let radial = gradient(&mut defs, (RADIAL, name), (&DOME_NAMES, shape), stops);
        if name == ALUMINUM {
            radial.set(SPREAD_METHOD, REPEAT);
        }
    }
    for (name, color) in [(POWER_GLOW, POWER_LIGHT), (STATUS_GLOW, STATUS_LIGHT)] {
        let stops = GLOW_SHARES.map(|(at, opacity)| (at, color, opacity));
        gradient(&mut defs, (RADIAL, name), (&DOME_NAMES, &CENTERED), &stops);
    }
    let room = (&ENDS[..], &WHOLE_BOARD[..]);
    gradient(&mut defs, (LINEAR, ROOM_LIGHT), room, &ROOM_STOPS).set(GRADIENT_UNITS, USER_SPACE);
    let filters = [texture(), raised(), shadow(), grain(), bloom()];
    defs.children.extend(filters);
    defs
}

/// A gradient of a kind and a name, its shape's numbers by their names, and its stops.
fn gradient<'a>(
    defs: &'a mut Element,
    (kind, name): (&str, &str),
    (names, shape): (&[&str], &[f64]),
    stops: &[Stop],
) -> &'a mut Element {
    let element = defs.add(kind, &[(ID, name)]);
    for (key, at) in names.iter().zip(shape) {
        element.set(key, &number(*at));
    }
    for &(at, color, opacity) in stops {
        let stop = element.add(STOP, &[(STOP_COLOR, color)]);
        stop.set(OFFSET, &number(at));
        stop.set(STOP_OPACITY, &number(opacity));
    }
    element
}

fn filter(name: &str, reach: Reach) -> Element {
    let mut element = Element::new(FILTER, &[(ID, name)]);
    if reach == Reach::CircuitBoard {
        element.set(UNITS, USER_SPACE);
        let whole = [X, Y, WIDTH_NAME, HEIGHT_NAME];
        for (key, at) in whole.into_iter().zip(WHOLE_BOARD) {
            element.set(key, &number(at));
        }
    }
    element
}

/// Gray noise of a coarseness and a number of octaves, named.
fn noise(filter: &mut Element, (frequency, octaves, _): (&str, &str, f64), name: &str) {
    let raw = [name, RAW].concat();
    filter.add(
        TURBULENCE,
        &[
            (TYPE, FRACTAL_NOISE),
            (BASE_FREQUENCY, frequency),
            (NUM_OCTAVES, octaves),
            (RESULT, &raw),
        ],
    );
    filter.add(
        COLOR_MATRIX,
        &[
            (IN, &raw),
            (TYPE, MATRIX),
            (VALUES, GRAY_NOISE),
            (RESULT, name),
        ],
    );
}

/// What is under, lightened and darkened by gray noise round its middle, by a strength.
fn modulate(filter: &mut Element, [under, noise]: [&str; PAIR], strength: f64, name: &str) {
    let weights = [
        (K1, strength),
        (K2, 1.0 - strength / 2.0),
        (K3, 0.0),
        (K4, 0.0),
    ];
    let step = filter.add(
        COMPOSITE,
        &[
            (IN, under),
            (IN2, noise),
            (OPERATOR, ARITHMETIC),
            (RESULT, name),
        ],
    );
    for (key, weight) in weights {
        step.set(key, &number(weight));
    }
}

/// The mask's uneven thickness, coarse blotches lighter and darker, and its fine grain.
fn texture() -> Element {
    let mut texture = filter(TEXTURE, Reach::CircuitBoard);
    noise(&mut texture, BLOTCH, BLOTCHES);
    noise(&mut texture, MASK_GRAIN, GRAINS);
    modulate(&mut texture, [SOURCE_GRAPHIC, BLOTCHES], BLOTCH.2, BLOTCHED);
    modulate(&mut texture, [BLOTCHED, GRAINS], MASK_GRAIN.2, TEXTURE);
    texture
}

/// The copper raised under the mask: its edges lit from the top left, a dark rim below and
/// right.
fn raised() -> Element {
    let mut raised = filter(RAISED, Reach::CircuitBoard);
    raised.add(
        GAUSSIAN_BLUR,
        &[
            (IN, SOURCE_ALPHA),
            (STD_DEVIATION, RISE_SOFTNESS),
            (RESULT, HEIGHTS),
        ],
    );
    let lighting = raised.add(
        SPECULAR_LIGHTING,
        &[
            (IN, HEIGHTS),
            (SURFACE_SCALE, RISE_HEIGHT),
            (SPECULAR_CONSTANT, SHINE.0),
            (SPECULAR_EXPONENT, SHINE.1),
            (LIGHTING_COLOR, SHINE_COLOR),
            (RESULT, SHINES),
        ],
    );
    let light = [(AZIMUTH, LIGHT_FROM.0), (ELEVATION, LIGHT_FROM.1)];
    lighting.add(DISTANT_LIGHT, &light);
    composite(&mut raised, [SHINES, SOURCE_ALPHA], OPERATOR_IN, LIT);
    raised.add(
        OFFSET_FILTER,
        &[
            (IN, SOURCE_ALPHA),
            (DX, RIM.0),
            (DY, RIM.1),
            (RESULT, MOVED),
        ],
    );
    composite(&mut raised, [MOVED, SOURCE_ALPHA], OPERATOR_OUT, RIM_NAME);
    raised.add(
        FLOOD,
        &[(FLOOD_COLOR, BLACK), (FLOOD_OPACITY, RIM.2), (RESULT, DARK)],
    );
    composite(&mut raised, [DARK, RIM_NAME], OPERATOR_IN, SHADE);
    merge(&mut raised, &[SHADE, SOURCE_GRAPHIC, LIT]);
    raised
}

/// The parts' shadows, cast down and right of them.
fn shadow() -> Element {
    let mut shadow = filter(SHADOW, Reach::Part);
    let blur = [(IN, SOURCE_ALPHA), (STD_DEVIATION, SHADOW_SOFTNESS)];
    shadow.add(GAUSSIAN_BLUR, &blur);
    shadow.add(OFFSET_FILTER, &[(DX, SHADOW_FALL.0), (DY, SHADOW_FALL.1)]);
    let transfer = shadow.add(COMPONENT_TRANSFER, &[(RESULT, SHADE)]);
    transfer.add(FUNC_ALPHA, &[(TYPE, LINEAR_KIND), (SLOPE, SHADOW_DARKNESS)]);
    merge(&mut shadow, &[SHADE, SOURCE_GRAPHIC]);
    shadow
}

/// The epoxy's fine grain, kept to the bodies.
fn grain() -> Element {
    let mut grain = filter(GRAIN, Reach::Part);
    noise(&mut grain, EPOXY_GRAIN, GRAINS);
    let strength = EPOXY_GRAIN.2;
    modulate(&mut grain, [SOURCE_GRAPHIC, GRAINS], strength, BLOTCHED);
    composite(&mut grain, [BLOTCHED, SOURCE_ALPHA], OPERATOR_IN, GRAIN);
    grain
}

/// The lit segments' light bleeding round them, near and far.
fn bloom() -> Element {
    let mut bloom = filter(BLOOM, Reach::Part);
    for (softness, name) in BLOOMS.into_iter().zip([NEAR, FAR]) {
        bloom.add(
            GAUSSIAN_BLUR,
            &[
                (IN, SOURCE_GRAPHIC),
                (STD_DEVIATION, softness),
                (RESULT, name),
            ],
        );
    }
    merge(&mut bloom, &[FAR, NEAR, SOURCE_GRAPHIC]);
    bloom
}

fn composite(filter: &mut Element, [top, under]: [&str; PAIR], operator: &str, name: &str) {
    filter.add(
        COMPOSITE,
        &[
            (IN, top),
            (IN2, under),
            (OPERATOR, operator),
            (RESULT, name),
        ],
    );
}

fn merge(filter: &mut Element, layers: &[&str]) {
    let merged = filter.add(MERGE, &[]);
    for layer in layers {
        merged.add(MERGE_NODE, &[(IN, layer)]);
    }
}
