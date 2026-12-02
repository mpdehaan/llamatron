// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The header over every page: the crumbs, llamatron centered, the set and the save mark; the song and its length;
//! then a heavy rule, or the page's theme stripe with its caption and a blank line under it where the screen has room.

use llamatron_names::units::HALVES;
use llamatron_names::{characters, file_format, style_names};

use crate::screen::drawing::{fit, Style};
use crate::screen::style::Style as RichStyle;
use crate::screen::text::{cell_width, Text};
use crate::screen::themes::{self, Color};
use crate::widgets::boxes::Weight;
use crate::widgets::geometry::Size;
use crate::widgets::panels::frame::Frame;

/// The spaces a caption keeps from the stripe's sides, the header's lines over its stripe or rule, the screen height
/// that leaves room for a blank line under a stripe, and the gap between the header's pieces.
const CAPTION_SPACES: usize = 2;
const HEADER_LINES: usize = 3;
const ROOM_FOR_THE_GAP: usize = 30;
const HEADER_GAP: &str = "  ";

/// A page's theme stripe: its color and its caption.
pub struct Stripe<'a> {
    pub theme: Color,
    pub caption: &'a str,
}

/// What a header shows: the crumbs, the set's and the song's names, the save mark and the length, and the stripe of a
/// page with a theme.
pub struct Header<'a> {
    pub crumbs: &'a str,
    pub set: &'a str,
    pub song: &'a str,
    pub save_mark: &'a str,
    pub length: &'a str,
    pub stripe: Option<Stripe<'a>>,
}

/// One bold line of the header: the text in its left corner, the names, the mark in its right corner, and the text
/// centered exactly where the rest leave it room.
struct HeaderLine<'a> {
    left: &'a str,
    names: &'a str,
    mark: &'a str,
    center: Option<&'a str>,
}

impl HeaderLine<'_> {
    /// The line across a width, the names from a column.
    fn line(&self, width: usize, names_start: usize) -> Text {
        let mut characters = vec![characters::SPACE; width];
        let mark_length = cell_width(self.mark);
        let mark_start = width.saturating_sub(mark_length + 1);
        let mut left_end = names_start as i64 - HEADER_GAP.len() as i64;
        let center_text = self.center.unwrap_or("");
        let center_length = cell_width(center_text);
        let center_start = width.saturating_sub(center_length) / HALVES;
        let left_length = cell_width(self.left);
        if self.center.is_some_and(|text| !text.is_empty())
            && left_length + HEADER_GAP.len() <= center_start
            && center_start + center_length + HEADER_GAP.len() <= names_start
        {
            put(&mut characters, center_start, center_text);
            left_end = left_end.min(center_start as i64 - 1);
        }
        if !self.left.is_empty() {
            let shown = fit(self.left, (left_end - 1).max(1) as usize);
            put(&mut characters, 1, shown.trim_end());
        }
        let room =
            (mark_start as i64 - HEADER_GAP.len() as i64 - names_start as i64).max(0) as usize;
        let shown_names: String = self.names.chars().take(room).collect();
        put(&mut characters, names_start, &shown_names);
        put(&mut characters, mark_start, self.mark);
        let line: String = characters.into_iter().take(width).collect();
        Text::styled(&line, Style::BOLD)
    }
}

/// Text put into a line of characters from a column, as much as fits.
fn put(characters: &mut [char], start: usize, text: &str) {
    for (offset, character) in text.chars().enumerate() {
        if let Some(place) = characters.get_mut(start + offset) {
            *place = character;
        }
    }
}

impl Header<'_> {
    /// How many lines a header takes on a screen of a height, with a theme stripe or not.
    pub fn height(themed: bool, screen_height: usize) -> usize {
        HEADER_LINES + usize::from(themed && screen_height >= ROOM_FOR_THE_GAP)
    }

    /// The header's lines on a screen of a size.
    pub fn lines(&self, size: Size) -> Vec<Text> {
        let width = size.width;
        let marks_width = cell_width(self.save_mark).max(cell_width(self.length));
        let names_width = cell_width(self.set).max(cell_width(self.song));
        let names_start =
            (width as i64 - 1 - marks_width as i64 - HEADER_GAP.len() as i64 - names_width as i64)
                .max(1) as usize;
        let first = HeaderLine {
            left: self.crumbs,
            names: self.set,
            mark: self.save_mark,
            center: Some(file_format::OctaveLabels::LLAMATRON),
        };
        let second = HeaderLine {
            left: "",
            names: self.song,
            mark: self.length,
            center: None,
        };
        let mut lines = vec![
            first.line(width, names_start),
            second.line(width, names_start),
        ];
        let Some(stripe) = &self.stripe else {
            lines.push(Text::plain(&Frame::of(Weight::Heavy).run(width)));
            return lines;
        };
        lines.push(stripe_line(stripe, width));
        if size.height >= ROOM_FOR_THE_GAP {
            lines.push(Text::default());
        }
        lines
    }
}

/// A theme's stripe across a width: its caption, bold in the caption's color on the theme's.
fn stripe_line(stripe: &Stripe<'_>, width: usize) -> Text {
    let caption = fit(stripe.caption, width.saturating_sub(CAPTION_SPACES).max(1));
    let caption = caption.trim_end();
    let shown: String = format!("{:<width$}", format!(" {caption}"), width = width)
        .chars()
        .take(width)
        .collect();
    let (red, green, blue) = themes::caption_color(stripe.theme);
    let style = RichStyle::parse(&RichStyle::words_of(&[
        style_names::BOLD,
        &RichStyle::rgb((red, green, blue)),
        style_names::ON,
        &RichStyle::rgb(stripe.theme),
    ]));
    Text::with_style(&shown, style)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page_core::app::{SMALL_HEIGHT, SMALL_WIDTH};

    #[test]
    fn a_header_holds_its_crumbs_names_and_marks_within_the_screen() {
        let size = Size {
            width: SMALL_WIDTH,
            height: SMALL_HEIGHT,
        };
        let header = Header {
            crumbs: "PATTERNS",
            set: "set: first.yml",
            song: "song: verse",
            save_mark: "● unsaved",
            length: "0:32",
            stripe: None,
        };
        let lines = header.lines(size);
        let unthemed = false;
        assert_eq!(lines.len(), Header::height(unthemed, size.height));
        assert!(lines.iter().all(|line| line.cell_len() <= size.width));
        assert!(lines[0].text().contains(header.crumbs));
        assert!(lines[0].text().contains(header.save_mark));
        assert!(lines[1].text().contains(header.song));
    }
}
