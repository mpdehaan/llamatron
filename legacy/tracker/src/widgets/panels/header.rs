// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the header at the top of every page.

use llamatron_model::file::constants::file_format;
use llamatron_session::constants::styles;
use llamatron_session::drawing::boxes::Weight;
use llamatron_session::drawing::frame::Frame;
use llamatron_session::drawing::geometry::Size;
use llamatron_session::drawing::style::Style as RichStyle;
use llamatron_session::drawing::text::cell_width;
use llamatron_session::drawing::{fit, Styles};

use crate::prelude::*;
use crate::screen::themes::{self, Color};

const CAPTION_SPACES: usize = 2;
const HEADER_LINES: usize = 3;
/// The smallest screen height with room for a blank line under the stripe.
const MIN_HEIGHT_FOR_GAP: usize = 30;
const HEADER_GAP: &str = "  ";

pub(crate) struct Stripe<'a> {
    pub(crate) theme: Color,
    pub(crate) caption: &'a str,
}

pub(crate) struct Header<'a> {
    pub(crate) set: &'a str,
    pub(crate) song: &'a str,
    pub(crate) save_mark: &'a str,
    pub(crate) length: &'a str,
    pub(crate) stripe: Option<Stripe<'a>>,
}

/// One line of the header: what stands at its left, the name in its middle, and the mark at its right.
struct HeaderLine<'a> {
    left: &'a str,
    names: &'a str,
    mark: &'a str,
}

impl HeaderLine<'_> {
    fn line(&self, width: usize, names_start: usize) -> Text {
        let mut characters = vec![' '; width];
        let mark_length = cell_width(self.mark);
        let mark_start = width.saturating_sub(mark_length + 1);
        let left_end = names_start as i64 - HEADER_GAP.len() as i64;
        if !self.left.is_empty() {
            let line = fit(self.left, (left_end - 1).max(1) as usize);
            write_text(&mut characters, 1, line.trim_end());
        }
        let available_width =
            (mark_start as i64 - HEADER_GAP.len() as i64 - names_start as i64).max(0) as usize;
        let cut_names: String = self.names.chars().take(available_width).collect();
        write_text(&mut characters, names_start, &cut_names);
        write_text(&mut characters, mark_start, self.mark);
        let line: String = characters.into_iter().take(width).collect();
        Text::styled(&line, Styles::BOLD)
    }
}

fn write_text(characters: &mut [char], start: usize, text: &str) {
    for (offset, character) in text.chars().enumerate() {
        if let Some(cell) = characters.get_mut(start + offset) {
            *cell = character;
        }
    }
}

impl Header<'_> {
    pub(crate) fn height(themed: bool, screen_height: usize) -> usize {
        HEADER_LINES + usize::from(themed && screen_height >= MIN_HEIGHT_FOR_GAP)
    }

    pub(crate) fn lines(&self, size: Size) -> Vec<Text> {
        let width = size.width;
        // The set and the song start in one column, the two of them centered as a block.
        let names_width = cell_width(self.set).max(cell_width(self.song));
        let names_start = width.saturating_sub(names_width) / 2;
        let first = HeaderLine {
            left: file_format::OctaveLabelsWords::LLAMATRON,
            names: self.set,
            mark: self.save_mark,
        };
        let second = HeaderLine { left: "", names: self.song, mark: self.length };
        let mut lines = vec![first.line(width, names_start), second.line(width, names_start)];
        let Some(stripe) = &self.stripe else {
            lines.push(Text::plain(&Frame::new(Weight::Heavy).run(width)));
            return lines;
        };
        lines.push(stripe_line(stripe, width));
        if size.height >= MIN_HEIGHT_FOR_GAP {
            lines.push(Text::default());
        }
        lines
    }
}

fn stripe_line(stripe: &Stripe<'_>, width: usize) -> Text {
    let caption = fit(stripe.caption, width.saturating_sub(CAPTION_SPACES).max(1));
    let caption = caption.trim_end();
    let line: String =
        format!("{:<width$}", format!(" {caption}"), width = width).chars().take(width).collect();
    let (red, green, blue) = themes::caption_color(stripe.theme);
    let style = RichStyle::parse(&RichStyle::words_of(&[
        styles::BOLD,
        &RichStyle::rgb((red, green, blue)),
        styles::ON,
        &RichStyle::rgb(stripe.theme),
    ]));
    Text::with_style(&line, style)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page_core::app::{SMALL_HEIGHT, SMALL_WIDTH};

    #[test]
    fn a_header_holds_its_names_and_marks_within_the_screen() {
        let size = Size { width: SMALL_WIDTH, height: SMALL_HEIGHT };
        let header = Header {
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
        assert!(lines[0]
            .text()
            .trim_start()
            .starts_with(file_format::OctaveLabelsWords::LLAMATRON));
        assert!(lines[0].text().contains(header.set));
        assert!(lines[0].text().contains(header.save_mark));
        assert!(lines[1].text().contains(header.song));
    }
}
