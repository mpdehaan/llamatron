// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An inset window: a read-only window laid over a page, a white outline around a band of color with the closing key's
//! name in its bottom corner, and within it, one cell in, its title in reverse video and its lines.

use llamatron_names::style_names;

use crate::screen::drawing::{fit, Style as Styles, SPACE};
use crate::screen::style::Style;
use crate::screen::text::{cell_width, Text};
use crate::widgets::boxes::Weight;
use crate::widgets::controls::setting::LABEL_GAP;
use crate::widgets::geometry::Size;
use crate::widgets::panels::frame::{Edge, Frame, BOX_SIDES};

/// How far in from every edge of the screen the band is, the band's thickness, the space inside it, the title's line,
/// and the outline's color.
const INSET: usize = 4;
const BORDER: usize = 1;
const PADDING: usize = 1;
const TITLE_LINES: usize = 1;
const OUTLINE: &str = "#ffffff";

/// A line cut to a width without an ellipsis, padded with spaces to it where pad says.
pub(crate) fn cut(line: &Text, width: usize, pad: bool) -> Text {
    let mut result = line.slice_cells(width);
    if pad && result.cell_len() < width {
        result.append(
            &SPACE.to_string().repeat(width - result.cell_len()),
            Styles::PLAIN,
        );
    }
    result
}

/// A screen line with a piece laid over it from a column, the line's text either side kept.
pub(crate) fn laid_over(line: &Text, start: usize, piece: &Text) -> Text {
    let mut under = line.clone();
    let end = start + piece.cell_len();
    if under.cell_len() < end {
        under.append(
            &SPACE.to_string().repeat(end - under.cell_len()),
            Styles::PLAIN,
        );
    }
    let mut result = under.slice(0, start);
    result.append_text(piece);
    result.append_text(&under.slice(end, under.cell_len()));
    result
}

/// A line of the band: its top or bottom edge, or a line between them holding one of the window's lines, if any is left.
#[derive(Clone, Copy)]
enum BandRow<'a> {
    Edge,
    Holding(Option<&'a Text>),
}

/// A window over the whole screen: the screen's size, its title, the closing key's name in its bottom corner, and its
/// band's color.
#[derive(Clone, Copy, Debug)]
pub struct InsetWindow<'a> {
    pub size: Size,
    pub title: &'a str,
    pub closing: &'a str,
    pub band: (u8, u8, u8),
}

impl InsetWindow<'_> {
    /// The room the window's lines have inside it, or none where the screen is too small for it.
    pub fn view_size(&self) -> Option<Size> {
        Self::view_of(self.size)
    }

    /// The room inside a window over a screen of a size, its border, padding and title taken away, or None where none
    /// is left.
    pub fn view_of(screen: Size) -> Option<Size> {
        let edge = INSET + BORDER + PADDING;
        let width = screen.width.saturating_sub(BOX_SIDES * edge);
        let height = screen.height.saturating_sub(BOX_SIDES * edge + TITLE_LINES);
        (width > 0 && height > 0).then_some(Size { width, height })
    }

    /// The screen with the window laid over it, holding these lines, as many as fit.
    pub fn drawn_over(&self, screen: Vec<Text>, held: Vec<Text>) -> Vec<Text> {
        let Some(view) = self.view_size() else {
            return screen;
        };
        let Size { width, height } = self.size;
        let mut lines = screen;
        while lines.len() < height {
            lines.push(Text::default());
        }
        let band_width = width - BOX_SIDES * INSET;
        let band_height = height - BOX_SIDES * INSET;
        let top = INSET;
        let bottom = top + band_height - 1;
        let frame = Frame::of(Weight::Light);
        let top_edge = Text::styled(&frame.edge(Edge::Top, band_width), OUTLINE);
        let bottom_edge = Text::styled(&frame.edge(Edge::Bottom, band_width), OUTLINE);
        lines[top - 1] = laid_over(&lines[top - 1], INSET - 1, &top_edge);
        lines[bottom + 1] = laid_over(&lines[bottom + 1], INSET - 1, &bottom_edge);
        let contents = self.contents(view, held);
        for (row, line) in lines.iter_mut().enumerate().take(bottom + 1).skip(top) {
            let band_row = if row == top || row == bottom {
                BandRow::Edge
            } else {
                BandRow::Holding(contents.get(row - top - BORDER))
            };
            let piece = self.band_line(band_width, view.width, band_row);
            *line = laid_over(line, INSET - 1, &piece);
        }
        let closing_start = INSET + band_width - LABEL_GAP - cell_width(self.closing);
        lines[bottom] = laid_over(
            &lines[bottom],
            closing_start,
            &Text::styled(self.closing, Styles::REVERSE),
        );
        lines
    }

    /// What the band holds: the space inside it, the title in reverse video, then the lines, as many as fit.
    fn contents(&self, view: Size, held: Vec<Text>) -> Vec<Text> {
        let mut contents = vec![Text::default(); PADDING];
        contents.push(Text::styled(
            fit(self.title, view.width).trim_end(),
            Styles::REVERSE,
        ));
        contents.extend(held.into_iter().take(view.height));
        contents
    }

    /// One line of the band between the outline's bars: the band's color across where it is its top or bottom, else
    /// its color either side of a line it holds, if any.
    fn band_line(&self, band_width: usize, view_width: usize, band_row: BandRow<'_>) -> Text {
        let padded_out = true;
        let band = Style::parse(&Style::words_of(&[style_names::ON, &Style::rgb(self.band)]));
        let frame = Frame::of(Weight::Light);
        let mut piece = Text::default();
        piece.append(frame.bar(), OUTLINE);
        let BandRow::Holding(held) = band_row else {
            piece.append_style(&SPACE.to_string().repeat(band_width), band);
            piece.append(frame.bar(), OUTLINE);
            return piece;
        };
        let inner_width = band_width - BOX_SIDES * BORDER;
        piece.append_style(&SPACE.to_string().repeat(BORDER), band.clone());
        let mut body = Text::plain(&SPACE.to_string().repeat(PADDING));
        if let Some(line) = held {
            body.append_text(&cut(line, view_width, padded_out));
        }
        piece.append_text(&cut(&body, inner_width, padded_out));
        piece.append_style(&SPACE.to_string().repeat(BORDER), band);
        piece.append(frame.bar(), OUTLINE);
        piece
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page_core::app::{SMALL_HEIGHT, SMALL_WIDTH};

    #[test]
    fn an_inset_window_keeps_the_screens_size_and_shows_its_title() {
        let size = Size {
            width: SMALL_WIDTH,
            height: SMALL_HEIGHT,
        };
        let title = "Scene 1, as written";
        let closing = "ESC close";
        let band = (40, 80, 120);
        let window = InsetWindow {
            size,
            title,
            closing,
            band,
        };
        let held = vec![Text::plain("C4")];
        let drawn = window.drawn_over(Vec::new(), held);
        assert_eq!(drawn.len(), size.height);
        assert!(drawn.iter().all(|line| line.cell_len() <= size.width));
        assert!(drawn.iter().any(|line| line.text().contains(title)));
        assert!(drawn.iter().any(|line| line.text().contains(closing)));
        let tiny = InsetWindow {
            size: Size {
                width: INSET,
                height: INSET,
            },
            ..window
        };
        assert!(tiny.view_size().is_none());
    }
}
