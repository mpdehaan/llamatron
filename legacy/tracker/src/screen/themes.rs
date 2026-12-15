// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The color of each kind of page, and the colors worked out from it.

use llamatron_math::constants::units::HALVES;
use llamatron_session::drawing::style::Style;

pub(crate) type Color = (u8, u8, u8);

pub(crate) const SONGS: Color = (0, 90, 255);
pub(crate) const PATTERNS: Color = (220, 0, 0);
pub(crate) const GENERATORS: Color = (220, 0, 220);
pub(crate) const SCALES: Color = (0, 170, 170);
pub(crate) const GROOVES: Color = (255, 128, 0);
pub(crate) const MIXERS: Color = (230, 60, 110);
pub(crate) const INSTRUMENTS: Color = (230, 200, 0);
pub(crate) const DRAWS: Color = (190, 90, 255);
pub(crate) const SET_FILE: Color = (128, 128, 128);
pub(crate) const MAIN_SCREEN: Color = (0, 200, 0);
pub(crate) const FROM_ARRANGE: Color = (0, 200, 230);
pub(crate) const WIZARD: Color = (0, 255, 255);

const EDGE_LUMINANCE: f64 = 0.22;
const BALANCE_STEPS: usize = 24;
const CHANNEL_TOP: f64 = 255.0;
const SRGB_KNEE: f64 = 0.04045;
const SRGB_LINEAR_SLOPE: f64 = 12.92;
const SRGB_OFFSET: f64 = 0.055;
const SRGB_SCALE: f64 = 1.055;
const SRGB_GAMMA: f64 = 2.4;
const WHITE: Color = (255, 255, 255);
const BLACK: Color = (0, 0, 0);
const CHANNEL_WEIGHTS: [f64; 3] = [0.2126, 0.7152, 0.0722];
const CAPTION_LIGHT_ABOVE: f64 = 0.35;

pub(crate) fn luminance(color: Color) -> f64 {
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
    (part(low.0, high.0), part(low.1, high.1), part(low.2, high.2))
}

pub(crate) fn balanced(color: Color) -> Color {
    balanced_to(color, EDGE_LUMINANCE)
}

const TEXT_LUMINANCE: f64 = 0.3;

pub(crate) fn text_style(color: Color) -> String {
    let (red, green, blue) = balanced_to(color, TEXT_LUMINANCE);
    Style::rgb_parts(red.into(), green.into(), blue.into())
}

fn balanced_to(color: Color, target: f64) -> Color {
    let (low, high) = if luminance(color) >= target { (BLACK, color) } else { (color, WHITE) };
    let (mut start, mut end) = (0.0, 1.0);
    let halves = HALVES as f64;
    for _ in 0..BALANCE_STEPS {
        let middle = (start + end) / halves;
        if luminance(mixed(low, high, middle)) < target {
            start = middle;
        } else {
            end = middle;
        }
    }
    mixed(low, high, (start + end) / halves)
}

pub(crate) fn caption_color(theme: Color) -> Color {
    if luminance(theme) > CAPTION_LIGHT_ABOVE {
        BLACK
    } else {
        WHITE
    }
}
