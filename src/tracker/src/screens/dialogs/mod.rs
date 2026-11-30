// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The dialogs: each asks one thing in a box laid over the page that opened it, and hands its answer back to that page,
//! or runs what it was given to do with it. Each dialog is a file of its own; this part holds what they share: the
//! answer, the box and its frame, a flyout laid over a dialog, and the completion of a typed search.

mod choice;
mod confirm;
mod export;
mod grid_choice;
mod help;
mod message;
mod pick_many;
mod prompt;
mod quit;
mod sound;

pub use choice::ChoiceDialog;
pub use confirm::{Asks, ConfirmDialog, OpensOn};
pub use export::{ExportDialog, EXPORT_CHOICES};
pub use grid_choice::{grouped_grid, GridChoiceDialog, GridPage};
pub use help::HelpDialog;
pub use message::MessageDialog;
pub use pick_many::{PickManyDialog, PickedThen};
pub use prompt::PromptDialog;
pub(crate) use prompt::{typed_integer, typed_length};
pub use quit::{QuitDialog, QUIT_WITHOUT_SAVING, SAVE_THEN_QUIT};
pub use sound::{Sound, SoundDialog};

use crate::app::App;
use crate::drawing::{legend, BoxCharacters as Boxes, Style, SPACE};
use crate::keys::KeyItem;
use crate::text::cell_width;
use crate::text::{centered_start, Text};

/// How wide a dialog's box is unless what it holds needs more, and the room it keeps from the screen's sides.
const DIALOG_WIDTH: usize = 70;
/// A box's two sides.
const BOX_SIDES: usize = 2;
/// The room a grid picker's choice takes beyond its text: a space either side and the gap after.
const CHOICE_ROOM: usize = 3;
/// The spaces either side of a choice.
const CHOICE_SPACES: usize = 2;
/// The gap between a grid picker's title and its page names.
const TITLE_GAP: usize = 2;
/// The halves a list keeps its cursor between.
const HALVES: usize = 2;
/// The room a box keeps inside its edges for what it holds: its sides and a space within each.
pub(crate) const DIALOG_MARGIN: usize = 4;
/// How many choices a choice dialog shows at once.
const SHOWN_CHOICES: usize = 12;

/// What a dialog answers: the place of the choice picked, or the text typed.
#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    Chosen(usize),
    Typed(String),
}

/// What a dialog does with its answer: run something it was given, or hand the answer back to the page that opened it.
pub type Then = Box<dyn FnMut(&mut App, &Answer)>;

/// A dialog's heading, wrapped where it is wider than the box.
pub(crate) fn heading_lines(title: &str, deletes: bool, width: usize) -> Vec<Text> {
    let style = if deletes {
        Style::DELETE_TITLE
    } else {
        Style::BOLD
    };
    if cell_width(title) <= width {
        return vec![Text::styled(title, style)];
    }
    crate::drawing::wrapped(title, width)
        .iter()
        .map(|line| Text::styled(&line.text(), style))
        .collect()
}

/// What a dialog's box holds at a width: its heading, a blank line, its own lines and, after another blank line, its keys
/// where it shows any.
fn contents(
    heading: &dyn Fn(usize) -> Vec<Text>,
    lines: &dyn Fn(usize) -> Vec<Text>,
    keys: &[KeyItem],
    inner: usize,
) -> Vec<Text> {
    let mut result = heading(inner);
    result.push(Text::default());
    result.extend(lines(inner));
    // A dialog that shows no keys, such as one with only its OK button, ends at its own lines.
    let shown: Vec<KeyItem> = keys.iter().filter(|item| item.shown).cloned().collect();
    if !shown.is_empty() {
        result.push(Text::default());
        result.extend(legend(&shown, inner));
    }
    result
}

/// A dialog drawn in its heavy box, as wide as it wants or its lines need, within the screen.
pub fn dialog_box(
    title: &str,
    deletes: bool,
    lines: &dyn Fn(usize) -> Vec<Text>,
    keys: &[KeyItem],
    screen_width: usize,
) -> Vec<Text> {
    framed_dialog(
        &|inner| heading_lines(title, deletes, inner),
        lines,
        keys,
        screen_width,
    )
}

/// A dialog drawn in its heavy box with a heading of its own making at the box's inner width.
fn framed_dialog(
    heading: &dyn Fn(usize) -> Vec<Text>,
    lines: &dyn Fn(usize) -> Vec<Text>,
    keys: &[KeyItem],
    screen_width: usize,
) -> Vec<Text> {
    let (held, width) = sized_contents(heading, lines, keys, screen_width);
    box_lines(&held, width)
}

/// What a dialog's box holds, and how wide the box is: as wide as it wants, or as its lines need, within the screen.
pub(crate) fn sized_contents(
    heading: &dyn Fn(usize) -> Vec<Text>,
    lines: &dyn Fn(usize) -> Vec<Text>,
    keys: &[KeyItem],
    screen_width: usize,
) -> (Vec<Text>, usize) {
    let widest = screen_width.saturating_sub(DIALOG_MARGIN);
    let mut width = widest.min(DIALOG_WIDTH);
    let mut held = contents(heading, lines, keys, width - DIALOG_MARGIN);
    let needed = held.iter().map(Text::cell_len).max().unwrap_or(0) + DIALOG_MARGIN;
    if needed > width {
        width = widest.min(needed);
        held = contents(heading, lines, keys, width - DIALOG_MARGIN);
    }
    (held, width)
}

/// Lines inside a heavy box of a width.
pub(crate) fn box_lines(held: &[Text], width: usize) -> Vec<Text> {
    let inner = width - DIALOG_MARGIN;
    let mut boxed = vec![Text::plain(&format!(
        "{}{}{}",
        Boxes::HEAVY_TOP_LEFT,
        Boxes::HEAVY_RULE.repeat(width - BOX_SIDES),
        Boxes::HEAVY_TOP_RIGHT
    ))];
    for line in held {
        let mut framed = Text::plain(&format!("{}{SPACE}", Boxes::HEAVY_BAR));
        let room = inner.saturating_sub(line.cell_len());
        framed.append_text(line);
        framed.append(
            &format!("{}{SPACE}{}", SPACE.repeat(room), Boxes::HEAVY_BAR),
            Style::PLAIN,
        );
        boxed.push(framed);
    }
    boxed.push(Text::plain(&format!(
        "{}{}{}",
        Boxes::HEAVY_BOTTOM_LEFT,
        Boxes::HEAVY_RULE.repeat(width - BOX_SIDES),
        Boxes::HEAVY_BOTTOM_RIGHT
    )));
    boxed
}

/// How far down and to the right a flyout's box is drawn from its dialog's, so that the two read as a stack.
pub const FLYOUT_SHIFT: usize = 2;

/// One box drawn over another of the same width, FLYOUT_SHIFT down and to the right, covering what lies under it.
pub(crate) fn stacked(under: &[Text], over: &[Text]) -> Vec<Text> {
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

/// The page's lines with a dialog's box laid over them in the middle of the screen, as a modal screen sits over its page; a
/// dialog with a flyout open is placed by its own box alone, shift being how far the flyout reaches past it, so that the
/// dialog stays where it was.
pub fn laid_over(lines: &mut [Text], boxed: &[Text], width: usize, shift: usize) {
    let height = lines.len();
    let box_width = boxed.iter().map(Text::cell_len).max().unwrap_or(0);
    let left = centered_start(width, box_width.saturating_sub(shift));
    let top = centered_start(height, boxed.len().saturating_sub(shift));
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

/// What a message or a question shows: each message wrapped to the width, a blank line, and its answers as boxed buttons,
/// each its name alone, the selected one double-lined.
fn message_lines(
    messages: &[String],
    buttons: &[&str],
    selected: usize,
    width: usize,
) -> Vec<Text> {
    let mut lines: Vec<Text> = messages
        .iter()
        .flat_map(|message| crate::drawing::wrapped(message, width))
        .collect();
    lines.push(Text::default());
    let row: Vec<(String, String)> = buttons
        .iter()
        .map(|label| (String::new(), label.to_string()))
        .collect();
    lines.extend(crate::forms::drawing::button_row(&row, Some(selected)));
    lines
}

/// What was typed completed as far as every label found agrees, ignoring case.
pub(crate) fn completed_from(labels: &[String], typed: &str) -> String {
    let lowered = typed.to_lowercase();
    if labels.is_empty()
        || !labels
            .iter()
            .all(|label| label.to_lowercase().starts_with(&lowered))
    {
        return typed.to_string();
    }
    let first: Vec<char> = labels[0].chars().collect();
    let mut length = cell_width(typed);
    while length < first.len() {
        let longer: String = first[..length + 1]
            .iter()
            .collect::<String>()
            .to_lowercase();
        if !labels
            .iter()
            .all(|label| label.to_lowercase().starts_with(&longer))
        {
            break;
        }
        length += 1;
    }
    first[..length].iter().collect()
}
