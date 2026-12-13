// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Big pixels: a picture of colors, each pixel drawn two terminal columns wide and one row tall so that it comes out
//! square, as spaces on a background of its color, and the modes that paint them. A background fills the whole cell,
//! where a full block leaves the thin gap many fonts put between lines, which shows the terminal's own background as
//! stripes on a light terminal.
//!
//! Runs of one color along a line are one piece of text, since a frame draws thousands of pixels many times a second.

use llamatron_session::playback::heard::FrameInput;

use super::{FrameClock, VisualizerDrawing};
use crate::prelude::*;
use crate::screen::constants::styles;
use crate::screen::drawing::SPACE;
use crate::screen::style::Style;
use crate::widgets::geometry::Size;

/// How many terminal columns and rows one big pixel takes: a terminal's cell is about twice as tall as it is wide.
pub(crate) const PIXEL_COLUMNS: usize = 2;
pub(crate) const PIXEL_ROWS: usize = 1;
/// A color's channels, red, green and blue, and the brightest a channel shows.
pub(crate) const CHANNELS: usize = 3;
pub(crate) const CHANNEL_TOP: i32 = 255;

/// A color as red, green and blue, each from 0 to 255 once limited; whole numbers, so that the modes' arithmetic on
/// fields of them stays exact and fast.
pub(crate) type Color = [i32; CHANNELS];

/// A picture of rows by columns of colors, row by row.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Picture {
    pub(crate) rows: usize,
    pub(crate) columns: usize,
    pub(crate) cells: Vec<Color>,
}

impl Picture {
    /// A picture of one color throughout.
    pub(crate) fn filled(rows: usize, columns: usize, color: Color) -> Picture {
        Picture { rows, columns, cells: vec![color; rows * columns] }
    }

    pub(crate) fn get(&self, row: usize, column: usize) -> Color {
        self.cells[row * self.columns + column]
    }

    /// The sum of each channel over a square of pixels from a corner, a factor wide.
    fn sum_of_block(&self, top: usize, left: usize, factor: usize) -> Color {
        let mut sum = [0; CHANNELS];
        for down in 0..factor {
            for across in 0..factor {
                let fine = self.get(top + down, left + across);
                for channel in 0..CHANNELS {
                    sum[channel] += fine[channel];
                }
            }
        }
        sum
    }

    /// The picture averaged down by a factor in each direction, every pixel the mean of the fine ones it covers.
    pub(crate) fn derezzed(&self, factor: usize) -> Picture {
        let rows = self.rows / factor;
        let columns = self.columns / factor;
        let count = (factor * factor) as i32;
        let mut cells = Vec::with_capacity(rows * columns);
        for row in 0..rows {
            for column in 0..columns {
                let sum = self.sum_of_block(row * factor, column * factor, factor);
                cells.push(sum.map(|channel| channel / count));
            }
        }
        Picture { rows, columns, cells }
    }

    /// The picture with every channel rounded down to a step of a power of two, so that runs of one color are longer and
    /// the pixels read as a few clean colors.
    pub(crate) fn stepped(mut self, shift: u32) -> Picture {
        for cell in &mut self.cells {
            *cell = cell.map(|channel| (channel >> shift) << shift);
        }
        self
    }
}

/// How many big pixels fit an area of terminal columns and rows, as (columns, rows).
pub(crate) fn pixel_size(width: usize, height: usize) -> (usize, usize) {
    (width / PIXEL_COLUMNS, height / PIXEL_ROWS)
}

/// The style that draws a color, on the terminal's own background.
pub(crate) fn color_style(color: Color) -> String {
    let [red, green, blue] = color.map(|channel| channel.clamp(0, CHANNEL_TOP));
    Style::rgb_parts(red.into(), green.into(), blue.into())
}

/// The style that fills a cell with a color, as its background.
pub(crate) fn filled_style(color: Color) -> String {
    let [red, green, blue] = color.map(|channel| channel.clamp(0, CHANNEL_TOP));
    Style::words_of(&[styles::ON, &Style::rgb_parts(red.into(), green.into(), blue.into())])
}

/// Draw a run of pixels of one color at the end of a line, nothing where the line has no run yet.
fn append_run(line: &mut Text, run: Option<(Color, usize)>) {
    if let Some((color, length)) = run {
        line.append(&SPACE.repeat(length * PIXEL_COLUMNS), &filled_style(color));
    }
}

/// The text lines that draw a picture in an area width columns by height rows, any columns left over blank.
pub(crate) fn pixel_lines(picture: &Picture, width: usize, height: usize) -> Vec<Text> {
    let mut lines = Vec::new();
    for row in 0..picture.rows.min(height / PIXEL_ROWS) {
        let mut line = Text::default();
        let mut run: Option<(Color, usize)> = None;
        for column in 0..picture.columns {
            let color = picture.get(row, column);
            match &mut run {
                Some((held, length)) if *held == color => *length += 1,
                _ => {
                    append_run(&mut line, run);
                    run = Some((color, 1));
                }
            }
        }
        append_run(&mut line, run);
        let drawn = line.cell_len();
        if drawn < width {
            line.append(&SPACE.repeat(width - drawn), "");
        }
        for _ in 0..PIXEL_ROWS {
            lines.push(line.clone());
        }
    }
    lines
}

/// A mode that paints big pixels.
pub(crate) trait Painter {
    /// The mode's name in a set file.
    const OPTION: &'static str;

    /// Start again for an area of this many big pixels, columns by rows.
    fn resized(&mut self, columns: usize, rows: usize);

    /// The frame's big pixels, the seconds since the frame before and what it hears.
    fn pixels(&mut self, seconds: f64, heard: &FrameInput) -> Picture;
}

/// A painting mode as the visualizer shows it: sized to its area, starting again when the area changes.
pub(crate) struct SizedPainter<P: Painter> {
    painter: P,
    size: Option<(usize, usize)>,
    clock: FrameClock,
}

impl<P: Painter> SizedPainter<P> {
    pub(crate) fn new(painter: P) -> SizedPainter<P> {
        SizedPainter { painter, size: None, clock: FrameClock::default() }
    }
}

impl<P: Painter> VisualizerDrawing for SizedPainter<P> {
    fn option(&self) -> &'static str {
        P::OPTION
    }

    fn frame(&mut self, size: Size, now: f64, heard: &FrameInput) -> Vec<Text> {
        let Size { width, height } = size;
        let size = pixel_size(width, height);
        if size.0 == 0 || size.1 == 0 {
            return Vec::new();
        }
        if self.size != Some(size) {
            self.size = Some(size);
            self.painter.resized(size.0, size.1);
        }
        let seconds = self.clock.seconds_since_last_frame(now);
        let picture = self.painter.pixels(seconds, heard);
        pixel_lines(&picture, width, height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A run of one color is one piece of text, two columns a pixel, filled with its color, and the line is padded out to
    /// its width.
    #[test]
    fn a_picture_draws_as_runs_of_filled_cells() {
        let red: Color = [200, 0, 0];
        let blue: Color = [0, 0, 200];
        let (cells, last) = (3, 2);
        let mut picture = Picture::filled(1, cells, red);
        picture.cells[last] = blue;
        let width = 7;
        let lines = pixel_lines(&picture, width, 1);
        let segments = lines[0].segments();
        assert_eq!(segments[0].text, SPACE.repeat((cells - 1) * PIXEL_COLUMNS));
        assert_eq!(segments[0].style.bgcolor.as_deref(), Some("rgb(200,0,0)"));
        assert_eq!(segments[1].text, SPACE.repeat(PIXEL_COLUMNS));
        assert_eq!(lines[0].cell_len(), width);
    }
}
