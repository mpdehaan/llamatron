// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the header at the top of every page.

use llamatron_names::{characters, file_format, style_names};

use crate::screen::drawing::{fit, Style};
use crate::screen::style::Style as RichStyle;
use crate::screen::text::{cell_width, Text};
use crate::screen::themes::{self, Color};
use crate::widgets::boxes::Weight;
use crate::widgets::geometry::Size;
use crate::widgets::panels::frame::Frame;

const CAPTION_SPACES: usize = 2;
const HEADER_LINES: usize = 3;
/// The smallest screen height with room for a blank line under the stripe.
const MIN_HEIGHT_FOR_GAP: usize = 30;
const HEADER_GAP: &str = "  ";

pub struct Stripe<'a> {
    pub theme: Color,
    pub caption: &'a str,
}

pub struct Header<'a> {
    pub crumbs: &'a str,
    pub set: &'a str,
    pub song: &'a str,
    pub save_mark: &'a str,
    pub length: &'a str,
    pub stripe: Option<Stripe<'a>>,
}

struct HeaderLine<'a> {
    left: &'a str,
    names: &'a str,
    mark: &'a str,
    center: Option<&'a str>,
}

impl HeaderLine<'_> {
    fn line(&self, width: usize, names_start: usize) -> Text {
        let mut characters = vec![characters::SPACE; width];
        let mark_length = cell_width(self.mark);
        let mark_start = width.saturating_sub(mark_length + 1);
        let mut left_end = names_start as i64 - HEADER_GAP.len() as i64;
        let center_text = self.center.unwrap_or("");
        let center_length = cell_width(center_text);
        let center_start = width.saturating_sub(center_length) / 2;
        let left_length = cell_width(self.left);
        if self.center.is_some_and(|text| !text.is_empty())
            && left_length + HEADER_GAP.len() <= center_start
            && center_start + center_length + HEADER_GAP.len() <= names_start
        {
            write_text(&mut characters, center_start, center_text);
            left_end = left_end.min(center_start as i64 - 1);
        }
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
        Text::styled(&line, Style::BOLD)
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
    pub fn height(themed: bool, screen_height: usize) -> usize {
        HEADER_LINES + usize::from(themed && screen_height >= MIN_HEIGHT_FOR_GAP)
    }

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
    let line: String = format!("{:<width$}", format!(" {caption}"), width = width)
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
    Text::with_style(&line, style)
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
