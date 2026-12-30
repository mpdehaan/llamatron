// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron's drawings in character cells, for what no standard widget shows, such as a piano roll and a groove's
//! cells: lines of styled cells, with the styles and helpers for fitting text they are drawn with, and the one
//! description of a drawing every front end shows.

pub mod chord_keyboard;
pub mod chord_lists;
pub mod clip_picture;
pub mod constants;
pub mod drawn;
pub mod geometry;
pub mod keyboard;
pub mod map;
pub mod note_bar;
pub mod part_drawing;
pub mod part_picture;
pub mod part_picture_request;
pub mod pattern;
pub mod pattern_grid;
pub mod ramp_graph;
pub mod roll_grid;
pub mod route_flows;
pub mod row_grid;
pub mod scale_keyboard;
pub mod step_grid;
pub mod step_row;
pub mod style;
pub mod text;
pub mod theme;
pub mod vertical_gauge;
pub mod viewport;
pub mod whole_row_choice;

use crate::constants::styles;
use crate::text::{cell_width, Text};

/// The mark at the end of a text cut short to fit.
pub const ELLIPSIS: char = '…';
pub const SPACE: &str = " ";
pub const INDENT: &str = "  ";
pub const SELECTED_MARK: &str = "❯ ";
pub const PICKED_MARK: &str = "• ";
/// The blank cells between a label and what it labels.
pub const LABEL_GAP: usize = 2;

pub fn cursor_mark(selected: bool) -> &'static str {
    if selected {
        SELECTED_MARK
    } else {
        INDENT
    }
}

/// The mark for something that is on or off.
pub fn toggle_mark(on: bool) -> &'static str {
    if on {
        llamatron_strings::marks::MSG_TOGGLE_ON
    } else {
        llamatron_strings::marks::MSG_FIELD_TOGGLE_OFF
    }
}

pub fn cursor_text(selected: bool) -> Text {
    let style = if selected { Styles::CURSOR } else { Styles::PLAIN };
    let mut text = Text::default();
    text.append(cursor_mark(selected), style);
    text
}

pub fn marked_row(selected: bool, text: &str, width: usize, style: &str) -> Text {
    let mark = cursor_mark(selected);
    let mut line = cursor_text(selected);
    line.append(&fit(text, width.saturating_sub(cell_width(mark))), style);
    line
}

pub struct Styles;

impl Styles {
    pub const BOLD: &'static str = styles::BOLD;
    pub const DIM: &'static str = styles::DIM;
    pub const REVERSE: &'static str = styles::REVERSE;
    pub const PLAIN: &'static str = "";
    pub const SELECTED_EDGE: &'static str = "";
    /// Reads equally well on a white terminal and a black one.
    pub const CURSOR: &'static str = "rgb(30,120,230)";
    pub const CURSOR_HERE: &'static str = "bold rgb(30,120,230)";
    pub const SOUNDING: &'static str = "bold green";
    pub const REFUSAL: &'static str = "rgb(255,176,0)";
    pub const DETAILS_DIVIDER: &'static str = styles::BLUE;
    /// The Arrange grid's frame, between its cells and the scenes' and tracks' names, in the same dark blue as the
    /// lines between its cells, so that the double and single lines meet in one color.
    pub const GRID_FRAME: &'static str = styles::BLUE;
    pub const DETAILS_STOCK: &'static str = styles::RED;
    /// Dim as a remark, and set apart from it, so that the window finds a value given from elsewhere by its style.
    pub const INHERITED: &'static str = "dim italic";
    /// A chord's name over a roll's steps, and the number of a step that starts a beat, each found so by its style too.
    pub const CHORD_NAME: &'static str = "bold italic";
    pub const BEAT_NUMBER: &'static str = "bold underline";
    /// The other text over a grid's steps.
    pub const OVER_STEPS: &'static str = styles::UNDERLINE;
    /// The name of a scale's root under a keyboard.
    pub const ROOT_NAME: &'static str = "bold italic underline";
    /// The name of a grid's row, found so by its style, so that a name that is dim until the cursor is on its row changes
    /// its role alone.
    pub const LABEL: &'static str = styles::ITALIC;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
}

pub fn fit(text: &str, width: usize) -> String {
    fit_aligned(text, width, Align::Left)
}

pub fn fit_aligned(text: &str, width: usize, align: Align) -> String {
    let characters: Vec<char> = text.chars().collect();
    if characters.len() > width {
        if width == 0 {
            return String::new();
        }
        let mut cut: String = characters[..width - 1].iter().collect();
        cut.push(ELLIPSIS);
        return cut;
    }
    let room = width - characters.len();
    match align {
        // Python's str.center puts the odd space on the right, unless the text's length is odd and the room odd too.
        Align::Center => {
            let left = room / 2 + (room & width & 1);
            format!("{}{text}{}", " ".repeat(left), " ".repeat(room - left))
        }
        Align::Left => format!("{text}{}", " ".repeat(room)),
    }
}

pub fn wrapped(text: &str, width: usize) -> Vec<Text> {
    let mut lines = Vec::new();
    let mut line = String::new();
    let words = text.split_whitespace().flat_map(|word| split_word(word, width));
    for word in words {
        if !line.is_empty() && cell_width(&line) + 1 + cell_width(&word) > width {
            lines.push(Text::plain(&line));
            line = word;
        } else if line.is_empty() {
            line = word;
        } else {
            line = format!("{line} {word}");
        }
    }
    lines.push(Text::plain(&line));
    lines
}

fn split_word(word: &str, width: usize) -> Vec<String> {
    if width == 0 || cell_width(word) <= width {
        return vec![word.to_string()];
    }
    let mut pieces = Vec::new();
    let mut piece = String::new();
    for character in word.chars() {
        let shown = character.to_string();
        if !piece.is_empty() && cell_width(&piece) + cell_width(&shown) > width {
            pieces.push(std::mem::take(&mut piece));
        }
        piece.push(character);
    }
    pieces.push(piece);
    pieces
}
