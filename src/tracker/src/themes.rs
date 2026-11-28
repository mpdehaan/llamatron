// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The theme colors (the Python interface/tracker/themes.py): each kind of page has a color of its own, drawn as a stripe
//! under the header in place of its rule.

use crate::style::Style;

pub type Color = (u8, u8, u8);

pub const SONGS: Color = (0, 90, 255);
pub const PATTERNS: Color = (0, 200, 0);
pub const GENERATORS: Color = (220, 0, 220);
pub const SCALES: Color = (0, 170, 170);
pub const GROOVES: Color = (255, 128, 0);
pub const INSTRUMENTS: Color = (230, 200, 0);
pub const DRAWS: Color = (190, 90, 255);
pub const SET_FILE: Color = (128, 128, 128);
pub const MAIN_SCREEN: Color = (255, 255, 255);
pub const FROM_ARRANGE: Color = (0, 200, 230);
pub const WIZARD: Color = (0, 255, 255);

/// The luminance every theme's edge is moved to, so that each looks as strong as the others.
const EDGE_LUMINANCE: f64 = 0.22;
const BALANCE_STEPS: usize = 24;
/// A channel's top, and sRGB's curve from a channel to light: straight below its knee, at its slope, and above it a
/// power of the channel lifted by its offset and scaled.
const CHANNEL_TOP: f64 = 255.0;
const SRGB_KNEE: f64 = 0.04045;
const SRGB_LINEAR_SLOPE: f64 = 12.92;
const SRGB_OFFSET: f64 = 0.055;
const SRGB_SCALE: f64 = 1.055;
const SRGB_GAMMA: f64 = 2.4;
/// Halves, by which the balance search splits its span.
const HALVES: f64 = 2.0;
const WHITE: Color = (255, 255, 255);
const BLACK: Color = (0, 0, 0);
const CHANNEL_WEIGHTS: [f64; 3] = [0.2126, 0.7152, 0.0722];
/// A stripe's caption is black on a theme brighter than this, and white on a darker one.
const CAPTION_LIGHT_ABOVE: f64 = 0.35;

/// A color's relative luminance, from 0 for black to 1 for white, as the eye weighs red, green and blue.
pub fn luminance(color: Color) -> f64 {
    let mut total = 0.0;
    for (place, channel) in [color.0, color.1, color.2].into_iter().enumerate() {
        let value = channel as f64 / CHANNEL_TOP;
        let linear = if value <= SRGB_KNEE {
            value / SRGB_LINEAR_SLOPE
        } else {
            ((value + SRGB_OFFSET) / SRGB_SCALE).powf(SRGB_GAMMA)
        };
        total += CHANNEL_WEIGHTS[place] * linear;
    }
    total
}

fn mixed(low: Color, high: Color, share: f64) -> Color {
    let part = |a: u8, b: u8| (a as f64 + (b as f64 - a as f64) * share).round_ties_even() as u8;
    (
        part(low.0, high.0),
        part(low.1, high.1),
        part(low.2, high.2),
    )
}

/// A color of the same hue moved toward black or white until its luminance is the edges', as the Python balances it.
pub fn balanced(color: Color) -> Color {
    balanced_to(color, EDGE_LUMINANCE)
}

/// How bright text in a theme's color is, so that every kind reads as strongly as the others.
const TEXT_LUMINANCE: f64 = 0.3;

/// A style naming a theme's color toned for text, the hue kept.
pub fn text_style(color: Color) -> String {
    let (red, green, blue) = balanced_to(color, TEXT_LUMINANCE);
    Style::rgb_parts(red.into(), green.into(), blue.into())
}

fn balanced_to(color: Color, target: f64) -> Color {
    let (low, high) = if luminance(color) >= target {
        (BLACK, color)
    } else {
        (color, WHITE)
    };
    let (mut start, mut end) = (0.0, 1.0);
    for _ in 0..BALANCE_STEPS {
        let middle = (start + end) / HALVES;
        if luminance(mixed(low, high, middle)) < target {
            start = middle;
        } else {
            end = middle;
        }
    }
    mixed(low, high, (start + end) / HALVES)
}

pub fn caption_color(theme: Color) -> Color {
    if luminance(theme) > CAPTION_LIGHT_ABOVE {
        BLACK
    } else {
        WHITE
    }
}
