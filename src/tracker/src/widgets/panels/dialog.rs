// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a dialog in a box over its page, with an optional flyout over the dialog.

use crate::keys::shown::KeyItem;
use crate::screen::drawing::{wrapped, Style, SPACE};
use crate::screen::text::{cell_width, centered_start, Text};
use crate::widgets::boxes::Weight;
use crate::widgets::geometry::{Area, Size};
use crate::widgets::panels::frame::{Edge, Frame, BOX_SIDES};
use crate::widgets::panels::legend::Legend;

pub const DIALOG_WIDTH: usize = 70;
pub const DIALOG_MARGIN: usize = 4;
pub const FLYOUT_SHIFT: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitleKind {
    Confirm,
    Delete,
}

#[derive(Clone, Copy)]
pub enum Heading<'a> {
    Title { text: &'a str, asks: TitleKind },
    Custom(&'a dyn Fn(usize) -> Vec<Text>),
}

impl Heading<'_> {
    pub fn lines(&self, width: usize) -> Vec<Text> {
        match self {
            Heading::Custom(draw_lines) => draw_lines(width),
            Heading::Title { text, asks } => title_lines(text, *asks, width),
        }
    }
}

fn title_lines(title: &str, asks: TitleKind, width: usize) -> Vec<Text> {
    let style = if asks == TitleKind::Delete {
        Style::DELETE_TITLE
    } else {
        Style::BOLD
    };
    if cell_width(title) <= width {
        return vec![Text::styled(title, style)];
    }
    wrapped(title, width)
        .iter()
        .map(|line| Text::styled(&line.text(), style))
        .collect()
}

#[derive(Clone, Copy)]
pub struct DialogFrame<'a> {
    pub heading: Heading<'a>,
    pub lines: &'a dyn Fn(usize) -> Vec<Text>,
    pub keys: &'a [KeyItem],
    pub preferred_width: usize,
}

impl<'a> DialogFrame<'a> {
    pub fn titled(
        title: &'a str,
        asks: TitleKind,
        lines: &'a dyn Fn(usize) -> Vec<Text>,
        keys: &'a [KeyItem],
    ) -> DialogFrame<'a> {
        DialogFrame {
            heading: Heading::Title { text: title, asks },
            lines,
            keys,
            preferred_width: DIALOG_WIDTH,
        }
    }

    pub fn drawn(&self, screen_width: usize) -> Vec<Text> {
        let (contents, width) = self.contents_and_width(screen_width);
        box_lines(&contents, width)
    }

    pub fn with_flyout(
        &self,
        screen_width: usize,
        flyout: &dyn Fn(usize) -> Option<Vec<Text>>,
    ) -> Vec<Text> {
        let (contents, width) = self.contents_and_width(screen_width);
        let boxed = box_lines(&contents, width);
        let Some(mut flyout_lines) = flyout(width - DIALOG_MARGIN) else {
            return boxed;
        };
        flyout_lines.resize(contents.len(), Text::default());
        overlay_flyout(&boxed, &box_lines(&flyout_lines, width))
    }

    fn contents_and_width(&self, screen_width: usize) -> (Vec<Text>, usize) {
        let max_width = screen_width.saturating_sub(DIALOG_MARGIN);
        let mut width = max_width.min(self.preferred_width);
        let mut contents = self.contents(width - DIALOG_MARGIN);
        let needed_width = contents.iter().map(Text::cell_len).max().unwrap_or(0) + DIALOG_MARGIN;
        if needed_width > width {
            width = max_width.min(needed_width);
            contents = self.contents(width - DIALOG_MARGIN);
        }
        (contents, width)
    }

    fn contents(&self, inner: usize) -> Vec<Text> {
        let mut result = self.heading.lines(inner);
        result.push(Text::default());
        result.extend((self.lines)(inner));
        let shown: Vec<KeyItem> = self
            .keys
            .iter()
            .filter(|item| item.shown)
            .cloned()
            .collect();
        if !shown.is_empty() {
            result.push(Text::default());
            result.extend(Legend { keys: &shown }.lines(inner));
        }
        result
    }
}

fn box_lines(contents: &[Text], width: usize) -> Vec<Text> {
    let inner = width - DIALOG_MARGIN;
    let frame = Frame::new(Weight::Heavy);
    let mut boxed = vec![Text::plain(&frame.edge(Edge::Top, width - BOX_SIDES))];
    for line in contents {
        let mut framed = Text::plain(&format!("{}{SPACE}", frame.bar()));
        let padding = inner.saturating_sub(line.cell_len());
        framed.append_text(line);
        framed.append(
            &format!("{}{SPACE}{}", SPACE.repeat(padding), frame.bar()),
            Style::PLAIN,
        );
        boxed.push(framed);
    }
    boxed.push(Text::plain(&frame.edge(Edge::Bottom, width - BOX_SIDES)));
    boxed
}

/// Keeps the top and bottom edges, and cuts lines from the end.
pub fn fit_to_height(boxed: Vec<Text>, height: usize) -> Vec<Text> {
    let edges = BOX_SIDES;
    if boxed.len() <= height || height <= edges {
        return boxed;
    }
    let mut lines = boxed;
    let bottom = lines.pop();
    lines.truncate(height - 1);
    lines.extend(bottom);
    lines
}

fn overlay_flyout(dialog_lines: &[Text], flyout_lines: &[Text]) -> Vec<Text> {
    let shift = SPACE.repeat(FLYOUT_SHIFT);
    (0..dialog_lines.len().max(flyout_lines.len() + FLYOUT_SHIFT))
        .map(|row| {
            if row < FLYOUT_SHIFT {
                let mut line = dialog_lines[row].clone();
                line.append(&shift, Style::PLAIN);
                return line;
            }
            let mut line = match dialog_lines.get(row) {
                Some(dialog_line) => dialog_line.slice(0, FLYOUT_SHIFT),
                None => Text::plain(&shift),
            };
            line.append_text(&flyout_lines[row - FLYOUT_SHIFT]);
            line
        })
        .collect()
}

pub fn box_area(screen: Size, boxed: &[Text], shift: usize) -> Area {
    let box_width = boxed.iter().map(Text::cell_len).max().unwrap_or(0);
    Area {
        left: centered_start(screen.width, box_width.saturating_sub(shift)),
        top: centered_start(screen.height, boxed.len().saturating_sub(shift)),
        size: Size {
            width: box_width,
            height: boxed.len(),
        },
    }
}

pub fn overlay_dialog(lines: &mut [Text], boxed: &[Text], width: usize, shift: usize) {
    let screen = Size {
        width,
        height: lines.len(),
    };
    let Area { left, top, size } = box_area(screen, boxed, shift);
    let box_width = size.width;
    for (row, box_line) in boxed.iter().enumerate() {
        let Some(line) = lines.get_mut(top + row) else {
            break;
        };
        let mut padded = line.clone();
        let short = (left + box_width).saturating_sub(padded.cell_len());
        padded.append(&SPACE.repeat(short), Style::PLAIN);
        let mut combined = padded.slice(0, left);
        combined.append_text(box_line);
        combined.append_text(&padded.slice(left + box_line.cell_len(), padded.cell_len()));
        *line = combined;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page_core::app::{SMALL_HEIGHT, SMALL_WIDTH};
    use crate::screen::drawing::BoxCharacters as Box;
    use crate::widgets::geometry::Size;

    #[test]
    fn a_dialog_taller_than_the_screen_keeps_both_its_edges() {
        let many = 30;
        let lines: Vec<String> = (0..many).map(|line| format!("line {line}")).collect();
        let shown = |_: usize| lines.iter().map(|line| Text::plain(line)).collect();
        let title = "Many lines";
        let dialog = DialogFrame::titled(title, TitleKind::Confirm, &shown, &[]);
        let screen = Size {
            width: SMALL_WIDTH,
            height: SMALL_HEIGHT,
        };
        let boxed = fit_to_height(dialog.drawn(screen.width), screen.height);
        assert_eq!(boxed.len(), screen.height);
        assert!(boxed[0].text().starts_with(Box::HEAVY_TOP_LEFT));
        assert!(boxed[screen.height - 1]
            .text()
            .starts_with(Box::HEAVY_BOTTOM_LEFT));
        let short = |_: usize| vec![Text::plain(title)];
        let fits = DialogFrame::titled(title, TitleKind::Confirm, &short, &[]).drawn(screen.width);
        assert_eq!(fit_to_height(fits.clone(), screen.height), fits);
    }
}
