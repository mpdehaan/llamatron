// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The title screen the boot draws in the dots of the main glass: where its picture is read from, the icon's own
//! pixels, the bands of the icon's scene by its rows, and how the scene is widened past the icon's sides.

use std::ops::RangeInclusive;

/// The program's icon, from the repository's top folder, and the file of the title screen's shades.
pub(crate) const ICON: &str = "src/ux/tauri/icons/icon.png";
pub(crate) const TITLE_FILE: &str = "title.txt";
/// The icon is drawn in pixels of five of its own; each is read at its middle.
pub(crate) const ART_PIXEL: usize = 5;
pub(crate) const ART_MIDDLE: usize = 2;

/// The icon's scene, by its own pixels: the columns and rows inside its rounded square.
pub(crate) const ICON_COLUMNS: RangeInclusive<usize> = 10..=91;
pub(crate) const ICON_ROWS: RangeInclusive<usize> = 12..=89;
/// How many pixels deep the icon's rounded square's lit rim is, never read as the scene.
pub(crate) const RIM: usize = 2;
/// The scene's bands by the icon's rows: the sky, its stars on an even fade; the rows of the laser at the left and
/// the mountains at the right; the glow along the horizon, even across; and the floor, whose grid's lines go on past
/// the icon from where they stand far enough apart to be told apart.
pub(crate) const SKY: RangeInclusive<usize> = 10..=52;
pub(crate) const LASER_AND_MOUNTAINS: RangeInclusive<usize> = 53..=62;
pub(crate) const FLOOR_FROM: usize = 76;
/// The columns a row's even shade is read from at each side, clear of the llama; the share of a band's pixels darker
/// than its even shade, low enough that its stars and grid lines are left aside; and the share of a row's line pixels
/// darker than its lines' shade.
pub(crate) const LEFT_BAND: RangeInclusive<usize> = 12..=20;
pub(crate) const RIGHT_BAND: RangeInclusive<usize> = 81..=89;
pub(crate) const EVEN_SHARE: f64 = 0.3;
pub(crate) const LINE_SHARE: f64 = 0.5;
/// The strips the laser's and the mountains' rows repeat outward from, each reflected at its ends so that it joins
/// itself unseen.
pub(crate) const LEFT_STRIP: RangeInclusive<usize> = 12..=31;
pub(crate) const RIGHT_STRIP: RangeInclusive<usize> = 74..=89;
/// The floor's grid: its lines fan out from a point on the horizon, as far apart on a row as this many pixels for
/// each row below that point; a pixel this close to a line is on it, lit as the row's lines are, a row's line pixels
/// being those this much lighter than its even shade.
pub(crate) const VANISHING_COLUMN: f64 = 51.0;
pub(crate) const VANISHING_ROW: f64 = 61.0;
pub(crate) const SPREAD: f64 = 0.27;
pub(crate) const ON_LINE: f64 = 0.5;
pub(crate) const LINE_LIGHTER: f64 = 0.12;
/// The widened scene: how many pixels wide, as wide as the widest window shows it; how many of the sky's widened
/// pixels in each are stars, how light a star is, and the seed its stars are placed by.
pub(crate) const SCENE_WIDTH: usize = 190;
pub(crate) const STAR_SHARE: f64 = 0.008;
pub(crate) const STAR: f64 = 1.0;
pub(crate) const STAR_SEED: u64 = 0x5_7a25;
/// The icon's own stars hidden on the title screen, by the icon's row and column: the one beside the second L of
/// the splash's letters, where it reads as part of the letter, and the bright one under the first L, in the
/// scanner's sweep, where it makes the sweep look off center.
pub(crate) const HIDDEN_STARS: &[(usize, usize)] = &[(18, 29), (23, 23)];
/// The shades a pixel is written in, the darkest first, and the curve lightness is raised by to reach them, lifting
/// the dark sky's fade off the darkest shade.
pub(crate) const SHADES: &[u8; 16] = b"0123456789abcdef";
pub(crate) const SHADE_CURVE: f64 = 0.75;
pub(crate) const ROW_END: char = '\n';
/// How each channel weighs in a color's lightness, and a channel's largest value; the opacity a pixel is seen from.
pub(crate) const LIGHTNESS: [f64; 3] = [0.3, 0.59, 0.11];
pub(crate) const CHANNEL: f64 = 255.0;
pub(crate) const SEEN: u8 = 250;
/// A pixel's channels: its three colors, then its opacity.
pub(crate) const RGBA: usize = 4;
