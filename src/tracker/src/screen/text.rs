// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A line of the screen as the Rich library's Text holds one: its characters, a style under all of it, and spans of other
//! styles over parts, later spans over earlier; and the segments it is drawn as, one for each run of one style.

use llamatron_math::constants::units::PAIR;
use llamatron_model::schema::tables::limits::MAX_NAME_LENGTH;
use unicode_width::UnicodeWidthChar;

use crate::constants::characters;
use crate::prelude::*;
use crate::screen::style::Style;

pub(crate) fn centered_start(room: usize, length: usize) -> usize {
    room.saturating_sub(length) / 2
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Text {
    characters: Vec<char>,
    pub(crate) style: Style,
    spans: Vec<(usize, usize, Style)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Segment {
    pub text: String,
    pub style: Style,
}

pub(crate) fn padded(text: &str, room: usize) -> String {
    let spaces = room.saturating_sub(cell_width(text));
    format!("{text}{}", ' '.to_string().repeat(spaces))
}

pub fn cell_width(text: &str) -> usize {
    text.chars().map(|character| character.width().unwrap_or(0)).sum()
}

/// Cuts a name that is too long, and ends it with an ellipsis.
pub(crate) fn cut_name(name: &str) -> String {
    let most = MAX_NAME_LENGTH as usize;
    if cell_width(name) <= most {
        return name.to_string();
    }
    let cut: String = name.chars().take(most - 1).collect();
    format!("{cut}{}", marks::MSG_NAME_CUT)
}

impl Text {
    pub(crate) fn plain(text: &str) -> Text {
        Text { characters: text.chars().collect(), ..Text::default() }
    }

    pub(crate) fn styled(text: &str, style: &str) -> Text {
        Text { characters: text.chars().collect(), style: Style::parse(style), spans: Vec::new() }
    }

    pub(crate) fn with_style(text: &str, style: Style) -> Text {
        Text { characters: text.chars().collect(), style, spans: Vec::new() }
    }

    pub(crate) fn append(&mut self, text: &str, style: &str) -> &mut Text {
        self.append_style(text, Style::parse(style))
    }

    pub(crate) fn append_style(&mut self, text: &str, style: Style) -> &mut Text {
        let start = self.characters.len();
        self.characters.extend(text.chars());
        if !style.is_null() && self.characters.len() > start {
            self.spans.push((start, self.characters.len(), style));
        }
        self
    }

    pub(crate) fn append_text(&mut self, other: &Text) -> &mut Text {
        let start = self.characters.len();
        self.characters.extend(other.characters.iter());
        if !other.style.is_null() && !other.characters.is_empty() {
            self.spans.push((start, self.characters.len(), other.style.clone()));
        }
        for (from, to, style) in &other.spans {
            self.spans.push((start + from, start + to, style.clone()));
        }
        self
    }

    pub fn text(&self) -> String {
        self.characters.iter().collect()
    }

    pub(crate) fn len(&self) -> usize {
        self.characters.len()
    }

    pub fn cell_len(&self) -> usize {
        self.characters.iter().map(|character| character.width().unwrap_or(0)).sum()
    }

    pub(crate) fn truncate(&mut self, width: usize) {
        if self.cell_len() <= width {
            return;
        }
        let mut cells = 0;
        let mut keep = 0;
        for character in &self.characters {
            let wide = character.width().unwrap_or(0);
            if cells + wide > width.saturating_sub(1) {
                break;
            }
            cells += wide;
            keep += 1;
        }
        self.characters.truncate(keep);
        self.characters.push(characters::ELLIPSIS);
        let end = self.characters.len();
        for span in &mut self.spans {
            span.0 = span.0.min(end);
            span.1 = span.1.min(end);
        }
        self.spans.retain(|(start, finish, _)| start < finish);
    }

    pub(crate) fn stylize(&mut self, style: &str, start: usize, end: usize) {
        let end = end.min(self.characters.len());
        if start < end {
            self.spans.push((start, end, Style::parse(style)));
        }
    }

    pub(crate) fn translated(&self, map: &[(char, char)]) -> Text {
        let mut result = self.clone();
        for character in &mut result.characters {
            if let Some((_, to)) = map.iter().find(|(from, _)| from == character) {
                *character = *to;
            }
        }
        result
    }

    pub(crate) fn char_at(&self, place: usize) -> Option<char> {
        self.characters.get(place).copied()
    }

    pub(crate) fn slice_cells(&self, width: usize) -> Text {
        self.slice(0, width)
    }

    pub fn slice(&self, start: usize, end: usize) -> Text {
        let end = end.min(self.characters.len());
        let start = start.min(end);
        let spans = self
            .spans
            .iter()
            .filter(|(from, to, _)| *to > start && *from < end)
            .map(|(from, to, style)| {
                ((*from).max(start) - start, (*to).min(end) - start, style.clone())
            })
            .collect();
        Text { characters: self.characters[start..end].to_vec(), style: self.style.clone(), spans }
    }

    pub fn segments(&self) -> Vec<Segment> {
        let mut segments: Vec<Segment> = Vec::new();
        if self.characters.is_empty() {
            return segments;
        }
        let mut edges: Vec<usize> = vec![0, self.characters.len()];
        for (start, end, _) in &self.spans {
            edges.push(*start);
            edges.push(*end);
        }
        edges.sort();
        edges.dedup();
        for pair in edges.windows(PAIR) {
            let (start, end) = (pair[0], pair[1]);
            if start >= end {
                continue;
            }
            let mut style = self.style.clone();
            for (from, to, over) in &self.spans {
                if *from <= start && end <= *to {
                    style = style.and(over);
                }
            }
            segments.push(Segment { text: self.characters[start..end].iter().collect(), style });
        }
        segments
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn padding_fills_the_room_in_cells_and_leaves_a_full_text_alone() {
        let room = 6;
        let wide = "▶ab";
        assert_eq!(cell_width(&padded(wide, room)), room);
        assert!(padded(wide, room).starts_with(wide));
        let full = "abcdefgh";
        assert_eq!(padded(full, room), full);
    }
}
