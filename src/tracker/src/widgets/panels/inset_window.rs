// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a window over a page, with a colored border, a title, and the key that closes it.

use llamatron_session::constants::styles;
use llamatron_session::drawing::boxes::Weight;
use llamatron_session::drawing::frame::{Frame, FrameEdge, BOX_SIDES};
use llamatron_session::drawing::geometry::Size;
use llamatron_session::drawing::style::Style;
use llamatron_session::drawing::text::cell_width;
use llamatron_session::drawing::{fit, Styles, SPACE};

use crate::prelude::*;
use crate::widgets::controls::setting::LABEL_GAP;

const INSET: usize = 4;
const BORDER: usize = 1;
const PADDING: usize = 1;
const TITLE_LINES: usize = 1;
const OUTLINE: &str = "#ffffff";

/// How a line cut to a width ends: padded out to the width with spaces, or where its text ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LineEnd {
    Padded,
    Ragged,
}

pub(crate) fn cut_line(line: &Text, width: usize, end: LineEnd) -> Text {
    let mut result = line.slice_cells(width);
    if end == LineEnd::Padded && result.cell_len() < width {
        result.append(&SPACE.to_string().repeat(width - result.cell_len()), Styles::PLAIN);
    }
    result
}

pub(crate) fn overlay(line: &Text, start: usize, piece: &Text) -> Text {
    let mut padded = line.clone();
    let end = start + piece.cell_len();
    if padded.cell_len() < end {
        padded.append(&SPACE.to_string().repeat(end - padded.cell_len()), Styles::PLAIN);
    }
    let mut result = padded.slice(0, start);
    result.append_text(piece);
    result.append_text(&padded.slice(end, padded.cell_len()));
    result
}

#[derive(Clone, Copy)]
enum BandRow<'a> {
    Edge,
    Contents(Option<&'a Text>),
}

/// `size` is the size of the whole screen.
#[derive(Clone, Copy, Debug)]
pub(crate) struct InsetWindow<'a> {
    pub(crate) size: Size,
    pub(crate) title: &'a str,
    pub(crate) closing: &'a str,
    pub(crate) band: (u8, u8, u8),
}

impl InsetWindow<'_> {
    pub(crate) fn own_inner_size(&self) -> Option<Size> {
        Self::inner_size(self.size)
    }

    pub(crate) fn inner_size(screen: Size) -> Option<Size> {
        let edge = INSET + BORDER + PADDING;
        let width = screen.width.saturating_sub(BOX_SIDES * edge);
        let height = screen.height.saturating_sub(BOX_SIDES * edge + TITLE_LINES);
        (width > 0 && height > 0).then_some(Size { width, height })
    }

    pub(crate) fn drawn_over(&self, screen: Vec<Text>, held: Vec<Text>) -> Vec<Text> {
        let Some(inner) = self.own_inner_size() else {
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
        let frame = Frame::new(Weight::Light);
        let top_edge = Text::styled(&frame.edge(FrameEdge::Top, band_width), OUTLINE);
        let bottom_edge = Text::styled(&frame.edge(FrameEdge::Bottom, band_width), OUTLINE);
        lines[top - 1] = overlay(&lines[top - 1], INSET - 1, &top_edge);
        lines[bottom + 1] = overlay(&lines[bottom + 1], INSET - 1, &bottom_edge);
        let contents = self.contents(inner, held);
        for (row, line) in lines.iter_mut().enumerate().take(bottom + 1).skip(top) {
            let band_row = if row == top || row == bottom {
                BandRow::Edge
            } else {
                BandRow::Contents(contents.get(row - top - BORDER))
            };
            let piece = self.band_line(band_width, inner.width, band_row);
            *line = overlay(line, INSET - 1, &piece);
        }
        let closing_start = INSET + band_width - LABEL_GAP - cell_width(self.closing);
        lines[bottom] =
            overlay(&lines[bottom], closing_start, &Text::styled(self.closing, Styles::REVERSE));
        lines
    }

    fn contents(&self, inner: Size, held: Vec<Text>) -> Vec<Text> {
        let mut contents = vec![Text::default(); PADDING];
        contents.push(Text::styled(fit(self.title, inner.width).trim_end(), Styles::REVERSE));
        contents.extend(held.into_iter().take(inner.height));
        contents
    }

    fn band_line(&self, band_width: usize, view_width: usize, band_row: BandRow<'_>) -> Text {
        let band = Style::parse(&Style::words_of(&[styles::ON, &Style::rgb(self.band)]));
        let frame = Frame::new(Weight::Light);
        let mut piece = Text::default();
        piece.append(frame.bar(), OUTLINE);
        let BandRow::Contents(held) = band_row else {
            piece.append_style(&SPACE.to_string().repeat(band_width), band);
            piece.append(frame.bar(), OUTLINE);
            return piece;
        };
        let inner_width = band_width - BOX_SIDES * BORDER;
        piece.append_style(&SPACE.to_string().repeat(BORDER), band.clone());
        let mut body = Text::plain(&SPACE.to_string().repeat(PADDING));
        if let Some(line) = held {
            body.append_text(&cut_line(line, view_width, LineEnd::Padded));
        }
        piece.append_text(&cut_line(&body, inner_width, LineEnd::Padded));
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
        let size = Size { width: SMALL_WIDTH, height: SMALL_HEIGHT };
        let title = "Scene 1, as written";
        let closing = "ESC close";
        let band = (40, 80, 120);
        let window = InsetWindow { size, title, closing, band };
        let held = vec![Text::plain("C4")];
        let drawn = window.drawn_over(Vec::new(), held);
        assert_eq!(drawn.len(), size.height);
        assert!(drawn.iter().all(|line| line.cell_len() <= size.width));
        assert!(drawn.iter().any(|line| line.text().contains(title)));
        assert!(drawn.iter().any(|line| line.text().contains(closing)));
        let tiny = InsetWindow { size: Size { width: INSET, height: INSET }, ..window };
        assert!(tiny.own_inner_size().is_none());
    }
}
