// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The dialog: a heavy frame laid over its page in the middle of the screen, its question as its title, its own lines,
//! and the keys it shows; as wide as it wants unless what it holds needs more, within the screen. A flyout is a second
//! box of the same width drawn over the dialog, two cells down and to the right.

use crate::keys::shown::KeyItem;
use crate::screen::drawing::{wrapped, Style, SPACE};
use crate::screen::text::{cell_width, centered_start, Text};
use crate::widgets::boxes::Weight;
use crate::widgets::geometry::{Area, Size};
use crate::widgets::panels::frame::{Edge, Frame, BOX_SIDES};
use crate::widgets::panels::legend::Legend;

/// How wide a dialog's box is unless what it holds needs more.
pub const DIALOG_WIDTH: usize = 70;
/// The room a box keeps inside its edges for what it holds, and from the screen's sides: its sides and a space within
/// each.
pub const DIALOG_MARGIN: usize = 4;
/// How far down and to the right a flyout's box is drawn from its dialog's, so that the two read as a stack.
pub const FLYOUT_SHIFT: usize = 2;

/// What a question asks: to confirm, or to delete, which its title says in the deletion's color.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asks {
    ToConfirm,
    ToDelete,
}

/// A dialog's heading: its title, the question, or a heading the dialog makes at the box's inner width.
#[derive(Clone, Copy)]
pub enum Heading<'a> {
    Title { text: &'a str, asks: Asks },
    Made(&'a dyn Fn(usize) -> Vec<Text>),
}

impl Heading<'_> {
    /// The heading's lines at a width, a title wrapped where it is wider than the box.
    pub fn lines(&self, width: usize) -> Vec<Text> {
        match self {
            Heading::Made(made) => made(width),
            Heading::Title { text, asks } => title_lines(text, *asks, width),
        }
    }
}

/// A title's lines, bold, or in the deletion's color where it asks to delete, wrapped where wider than the box.
fn title_lines(title: &str, asks: Asks, width: usize) -> Vec<Text> {
    let style = if asks == Asks::ToDelete {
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

/// A dialog: its heading, its own lines at the box's inner width, the keys it shows, and how wide it wants to be.
#[derive(Clone, Copy)]
pub struct DialogFrame<'a> {
    pub heading: Heading<'a>,
    pub lines: &'a dyn Fn(usize) -> Vec<Text>,
    pub keys: &'a [KeyItem],
    pub wanted_width: usize,
}

impl<'a> DialogFrame<'a> {
    /// A dialog titled by its question, as wide as a dialog wants to be.
    pub fn titled(
        title: &'a str,
        asks: Asks,
        lines: &'a dyn Fn(usize) -> Vec<Text>,
        keys: &'a [KeyItem],
    ) -> DialogFrame<'a> {
        DialogFrame {
            heading: Heading::Title { text: title, asks },
            lines,
            keys,
            wanted_width: DIALOG_WIDTH,
        }
    }

    /// The dialog in its heavy box, with so much room across the screen.
    pub fn drawn(&self, screen_width: usize) -> Vec<Text> {
        let (held, width) = self.sized(screen_width);
        box_lines(&held, width)
    }

    /// The dialog with a flyout drawn over it where one is open: the flyout's lines at the box's inner width, made as
    /// long as the dialog's, in a box of the same width.
    pub fn with_flyout(
        &self,
        screen_width: usize,
        flyout: &dyn Fn(usize) -> Option<Vec<Text>>,
    ) -> Vec<Text> {
        let (held, width) = self.sized(screen_width);
        let boxed = box_lines(&held, width);
        let Some(mut over) = flyout(width - DIALOG_MARGIN) else {
            return boxed;
        };
        over.resize(held.len(), Text::default());
        stacked(&boxed, &box_lines(&over, width))
    }

    /// What the dialog's box holds, and how wide the box is: as wide as it wants, or as its lines need, within the screen.
    fn sized(&self, screen_width: usize) -> (Vec<Text>, usize) {
        let widest = screen_width.saturating_sub(DIALOG_MARGIN);
        let mut width = widest.min(self.wanted_width);
        let mut held = self.contents(width - DIALOG_MARGIN);
        let needed = held.iter().map(Text::cell_len).max().unwrap_or(0) + DIALOG_MARGIN;
        if needed > width {
            width = widest.min(needed);
            held = self.contents(width - DIALOG_MARGIN);
        }
        (held, width)
    }

    /// What the box holds at a width: the heading, a blank line, the dialog's own lines and, after another blank line,
    /// its keys where it shows any.
    fn contents(&self, inner: usize) -> Vec<Text> {
        let mut result = self.heading.lines(inner);
        result.push(Text::default());
        result.extend((self.lines)(inner));
        // A dialog that shows no keys, such as one with only its OK button, ends at its own lines.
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

/// Lines inside a heavy box of a width.
fn box_lines(held: &[Text], width: usize) -> Vec<Text> {
    let inner = width - DIALOG_MARGIN;
    let frame = Frame::of(Weight::Heavy);
    let mut boxed = vec![Text::plain(&frame.edge(Edge::Top, width - BOX_SIDES))];
    for line in held {
        let mut framed = Text::plain(&format!("{}{SPACE}", frame.bar()));
        let room = inner.saturating_sub(line.cell_len());
        framed.append_text(line);
        framed.append(
            &format!("{}{SPACE}{}", SPACE.repeat(room), frame.bar()),
            Style::PLAIN,
        );
        boxed.push(framed);
    }
    boxed.push(Text::plain(&frame.edge(Edge::Bottom, width - BOX_SIDES)));
    boxed
}

/// A dialog's box fitted to the screen's height: where it is taller, its top and bottom edges are kept and its inside
/// is shown from its first line, as much as fits between them, so that no edge is ever lost.
pub fn fitted_to_height(boxed: Vec<Text>, height: usize) -> Vec<Text> {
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

/// One box drawn over another of the same width, FLYOUT_SHIFT down and to the right, covering what lies under it.
fn stacked(under: &[Text], over: &[Text]) -> Vec<Text> {
    let shift = SPACE.repeat(FLYOUT_SHIFT);
    (0..under.len().max(over.len() + FLYOUT_SHIFT))
        .map(|row| {
            if row < FLYOUT_SHIFT {
                let mut line = under[row].clone();
                line.append(&shift, Style::PLAIN);
                return line;
            }
            let mut line = match under.get(row) {
                Some(below) => below.slice(0, FLYOUT_SHIFT),
                None => Text::plain(&shift),
            };
            line.append_text(&over[row - FLYOUT_SHIFT]);
            line
        })
        .collect()
}

/// Where a dialog's box stands on a screen: in the middle, a dialog with a flyout open placed by its own box alone,
/// shift being how far the flyout reaches past it.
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

/// The page's lines with a dialog's box laid over them in the middle of the screen, as a modal screen sits over its page; a
/// dialog with a flyout open is placed by its own box alone, shift being how far the flyout reaches past it, so that the
/// dialog stays where it was.
pub fn laid_over(lines: &mut [Text], boxed: &[Text], width: usize, shift: usize) {
    let screen = Size {
        width,
        height: lines.len(),
    };
    let Area { left, top, size } = box_area(screen, boxed, shift);
    let box_width = size.width;
    for (place, piece) in boxed.iter().enumerate() {
        let Some(line) = lines.get_mut(top + place) else {
            break;
        };
        let mut padded = line.clone();
        let short = (left + box_width).saturating_sub(padded.cell_len());
        padded.append(&SPACE.repeat(short), Style::PLAIN);
        let mut laid = padded.slice(0, left);
        laid.append_text(piece);
        laid.append_text(&padded.slice(left + piece.cell_len(), padded.cell_len()));
        *line = laid;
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
        let dialog = DialogFrame::titled(title, Asks::ToConfirm, &shown, &[]);
        let screen = Size {
            width: SMALL_WIDTH,
            height: SMALL_HEIGHT,
        };
        let boxed = fitted_to_height(dialog.drawn(screen.width), screen.height);
        assert_eq!(boxed.len(), screen.height);
        assert!(boxed[0].text().starts_with(Box::HEAVY_TOP_LEFT));
        assert!(boxed[screen.height - 1]
            .text()
            .starts_with(Box::HEAVY_BOTTOM_LEFT));
        let short = |_: usize| vec![Text::plain(title)];
        let fits = DialogFrame::titled(title, Asks::ToConfirm, &short, &[]).drawn(screen.width);
        assert_eq!(fitted_to_height(fits.clone(), screen.height), fits);
    }
}
