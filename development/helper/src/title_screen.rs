// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The title screen the boot draws in the dots of the main glass: the program's icon read at its own pixels, its
//! whole scene (the llama, its cannon and laser, the sky, the mountains and the grid), widened past the icon's sides
//! as the scene itself goes on: the sky's even fade with stars, the laser's and the mountains' rows repeating their
//! strips outward, the horizon's glow even across, and the floor's grid fanning out in perspective. Each pixel is
//! written as one of sixteen shades, darkest first, a row a line.

use std::fs::File;
use std::io::{BufReader, Error};
use std::ops::RangeInclusive;

use llamatron_synthesis::dsp::Random;

pub(crate) use crate::constants::title_screen::TITLE_FILE;
use crate::constants::title_screen::{
    ART_MIDDLE, ART_PIXEL, CHANNEL, EVEN_SHARE, FLOOR_FROM, HIDDEN_STARS, ICON, ICON_COLUMNS,
    ICON_ROWS, LASER_AND_MOUNTAINS, LEFT_BAND, LEFT_STRIP, LIGHTNESS, LINE_LIGHTER, LINE_SHARE,
    ON_LINE, RGBA, RIGHT_BAND, RIGHT_STRIP, RIM, ROW_END, SCENE_WIDTH, SEEN, SHADES, SHADE_CURVE,
    SKY, SPREAD, STAR, STAR_SEED, STAR_SHARE, VANISHING_COLUMN, VANISHING_ROW,
};

/// The icon's pixels by row and column: each one's lightness, 0 to 1, where it is seen.
type Icon = Vec<Vec<Option<f64>>>;

/// The title screen's shades, a row a line.
pub(crate) fn title_screen() -> Result<String, Error> {
    let icon = read_icon()?;
    let mut stars = Random::new(STAR_SEED);
    let mut text = String::new();
    for row in ICON_ROWS {
        let even = EvenShades::of(&icon, row);
        for column in 0..SCENE_WIDTH {
            let lightness = scene_pixel(&icon, (row, column), &even, &mut stars);
            text.push(char::from(shade(lightness)));
        }
        text.push(ROW_END);
    }
    Ok(text)
}

/// The icon read at its own pixels, each at its middle.
fn read_icon() -> Result<Icon, Error> {
    let decoder = png::Decoder::new(BufReader::new(File::open(ICON)?));
    let mut reader = decoder.read_info().map_err(Error::other)?;
    let mut pixels = vec![0; reader.output_buffer_size().unwrap_or_default()];
    let frame = reader.next_frame(&mut pixels).map_err(Error::other)?;
    let lightness = |row: usize, column: usize| {
        let x = column * ART_PIXEL + ART_MIDDLE;
        let y = row * ART_PIXEL + ART_MIDDLE;
        let at = y * frame.line_size + x * RGBA;
        let pixel = &pixels[at..at + RGBA];
        let weighed: f64 = LIGHTNESS
            .iter()
            .zip(pixel)
            .map(|(weight, &channel)| weight * f64::from(channel))
            .sum();
        (pixel[RGBA - 1] >= SEEN).then_some(weighed / CHANNEL)
    };
    let (height, width) = (
        frame.height as usize / ART_PIXEL,
        frame.width as usize / ART_PIXEL,
    );
    Ok((0..height)
        .map(|row| (0..width).map(|column| lightness(row, column)).collect())
        .collect())
}

/// A row's even shades at each side of the icon, and the shade of its grid's lines where it has them.
struct EvenShades {
    left: f64,
    right: f64,
    line: f64,
}

impl EvenShades {
    /// A row's shades: each side's even shade read from its band, or from the whole row where the band lies in the
    /// icon's rounded corner; the lines' shade from the row's pixels lighter than both.
    fn of(icon: &Icon, row: usize) -> EvenShades {
        let inside = |columns: RangeInclusive<usize>| -> Vec<f64> {
            columns
                .filter(|&column| is_inside(icon, (row, column)))
                .filter_map(|column| icon[row][column])
                .collect()
        };
        let whole = inside(ICON_COLUMNS);
        let band = |columns: RangeInclusive<usize>| {
            let pixels = inside(columns);
            lightness_at(if pixels.is_empty() { &whole } else { &pixels }, EVEN_SHARE)
        };
        let (left, right) = (band(LEFT_BAND), band(RIGHT_BAND));
        let even = left.min(right);
        let lines: Vec<f64> = whole
            .iter()
            .copied()
            .filter(|&lightness| lightness > even + LINE_LIGHTER)
            .collect();
        EvenShades {
            left,
            right,
            line: lightness_at(&lines, LINE_SHARE).max(even),
        }
    }
}

/// Whether a pixel lies inside the icon's rounded square, past its rim: every pixel as far as the rim reaches round it
/// is seen.
fn is_inside(icon: &Icon, (row, column): (usize, usize)) -> bool {
    let columns = column.saturating_sub(RIM)..=column + RIM;
    (row.saturating_sub(RIM)..=row + RIM).all(|y| {
        columns.clone().all(|x| {
            icon.get(y)
                .and_then(|line| line.get(x))
                .is_some_and(Option::is_some)
        })
    })
}

/// The lightness a share of some lightnesses lie below, 0 the darkest and 1 the lightest; none dark.
fn lightness_at(values: &[f64], share: f64) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let at = (share * sorted.len().saturating_sub(1) as f64).round() as usize;
    sorted.get(at).copied().unwrap_or_default()
}

/// A pixel of the widened scene, by its row and its column: the icon's own where the icon has it (a hidden star its
/// row's even shade), the scene going on past it elsewhere.
fn scene_pixel(
    icon: &Icon,
    (row, column): (usize, usize),
    even: &EvenShades,
    stars: &mut Random,
) -> f64 {
    let first = *ICON_COLUMNS.start() as isize;
    let offset = (SCENE_WIDTH - ICON_COLUMNS.count()) as isize / 2;
    let icon_column = column as isize - offset + first;
    let is_left = icon_column < VANISHING_COLUMN as isize;
    let own = usize::try_from(icon_column)
        .ok()
        .filter(|&at| ICON_COLUMNS.contains(&at) && is_inside(icon, (row, at)))
        .and_then(|at| {
            icon[row][at].map(|lightness| (lightness, HIDDEN_STARS.contains(&(row, at))))
        });
    let side = if is_left { even.left } else { even.right };
    if let Some((lightness, is_hidden)) = own {
        return if is_hidden { side } else { lightness };
    }
    if SKY.contains(&row) {
        let is_star = stars.uniform() < STAR_SHARE;
        return if is_star { STAR } else { side };
    }
    if LASER_AND_MOUNTAINS.contains(&row) {
        let strip = if is_left { LEFT_STRIP } else { RIGHT_STRIP };
        return icon[row][reflected(icon_column, &strip)].unwrap_or(side);
    }
    if row >= FLOOR_FROM && is_on_grid_line(row, icon_column) {
        return even.line;
    }
    side
}

/// The column of a strip a column outside it takes its pixel from, the strip reflected at each of its ends in turn.
fn reflected(column: isize, strip: &RangeInclusive<usize>) -> usize {
    let (start, length) = (*strip.start() as isize, strip.clone().count() as isize);
    let along = (column - start).rem_euclid(length * 2);
    let within = if along < length {
        along
    } else {
        length * 2 - 1 - along
    };
    (start + within) as usize
}

/// Whether a pixel of the floor lies on one of its grid's lines fanning out from the vanishing point: whether a line
/// crosses the pixel anywhere between the pixel's top and bottom edges, so that a line lying nearly flat runs unbroken.
fn is_on_grid_line(row: usize, column: isize) -> bool {
    let (top, bottom) = (
        row as f64 - ON_LINE - VANISHING_ROW,
        row as f64 + ON_LINE - VANISHING_ROW,
    );
    let from_middle = column as f64 - VANISHING_COLUMN;
    let nearest = (from_middle / (SPREAD * (top + bottom) / 2.0)).round() as i64;
    (nearest - 1..=nearest + 1).any(|line| {
        let (start, end) = (line as f64 * SPREAD * top, line as f64 * SPREAD * bottom);
        let (left, right) = (start.min(end) - ON_LINE, start.max(end) + ON_LINE);
        (left..right).contains(&from_middle)
    })
}

/// A lightness's shade.
fn shade(lightness: f64) -> u8 {
    let darkest_to_lightest = (SHADES.len() - 1) as f64;
    let at = (lightness.clamp(0.0, 1.0).powf(SHADE_CURVE) * darkest_to_lightest).round() as usize;
    SHADES[at]
}
