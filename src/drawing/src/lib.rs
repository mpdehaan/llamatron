// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron's drawings in character cells, for what no standard widget shows, such as a pattern's steps and a groove's
//! cells: lines of styled cells, with the styles, box characters and helpers for fitting text they are drawn with.

pub mod boxes;
pub mod chord_dialog;
pub mod constants;
pub mod frame;
pub mod geometry;
pub mod groove_cells;
pub mod keyboard;
pub mod map;
pub mod pattern;
pub mod pattern_grid;
pub mod roll_grid;
pub mod row_grid;
pub mod scale_keyboard;
pub mod slot_strip;
pub mod step_grid;
pub mod style;
pub mod text;
pub mod theme;
pub mod title_card;
pub mod vertical_gauge;
pub mod viewport;

use crate::constants::styles;
use crate::style::Style as RichStyle;
use crate::text::{cell_width, Text};

/// The mark at the end of a text cut short to fit.
pub const ELLIPSIS: char = '…';
pub const SPACE: &str = " ";
pub const INDENT: &str = "  ";
pub const FULL_BLOCK: char = '█';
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
    pub const PLAYING: &'static str = "bold red";
    pub const SOUNDING: &'static str = "bold green";
    pub const CHORD_NOTE: &'static str = styles::GREEN;
    pub const CHORD_KEY: &'static str = "bold color(2)";
    pub const SCALE_KEY: &'static str = "color(6)";
    pub const READ_HEAD: &'static str = styles::KHAKI1;
    pub const KEYSWITCH_LIGHT: &'static str = "bold magenta";
    pub const DRAW_LIGHT: &'static str = "bold #be5aff";
    pub const DRAW_LIGHT_REVERSED: &'static str = "bold reverse #be5aff";
    pub const REFUSAL: &'static str = "rgb(255,176,0)";
    pub const DETAILS_DIVIDER: &'static str = styles::BLUE;
    /// The Arrange grid's frame, between its cells and the scenes' and tracks' names, in the same dark blue as the
    /// lines between its cells, so that the double and single lines meet in one color.
    pub const GRID_FRAME: &'static str = styles::BLUE;
    pub const DETAILS_STOCK: &'static str = styles::RED;
    pub const KEY: &'static str = "bold reverse";
    /// Dim as a remark, and set apart from it, so that the window finds a value given from elsewhere by its style.
    pub const INHERITED: &'static str = "dim italic";
}

pub struct BoxCharacters;

impl BoxCharacters {
    pub const HEAVY_RULE: &'static str = "━";
    pub const RULE: &'static str = "─";
    pub const BAR: &'static str = "│";
    /// The ends of a bar that meets nothing, as a rule under an open tab does.
    pub const BAR_TOP_END: &'static str = "╷";
    pub const BAR_BOTTOM_END: &'static str = "╵";
    pub const DOUBLE_BAR: &'static str = "║";
    pub const DOUBLE_TOP_TEE: &'static str = "╥";
    pub const DOUBLE_BOTTOM_TEE: &'static str = "╨";
    pub const CROSS: &'static str = "┼";
    pub const LEFT_TEE: &'static str = "├";
    pub const RIGHT_TEE: &'static str = "┤";
    pub const DOUBLE_CROSS: &'static str = "╫";
    pub const DOUBLE_TOP_RIGHT_TEE: &'static str = "╖";
    pub const DOUBLE_RIGHT_TEE: &'static str = "╢";
    pub const DOUBLE_BOTTOM_RIGHT_TEE: &'static str = "╜";
    pub const DOUBLE_RULE_DOUBLE_RIGHT_TEE: &'static str = "╣";
    pub const TOP_LEFT: &'static str = "┌";
    pub const TOP_TEE: &'static str = "┬";
    pub const TOP_RIGHT: &'static str = "┐";
    pub const BOTTOM_LEFT: &'static str = "└";
    pub const BOTTOM_TEE: &'static str = "┴";
    pub const BOTTOM_RIGHT: &'static str = "┘";
    pub const HEAVY_TOP_LEFT: &'static str = "┏";
    pub const HEAVY_TOP_RIGHT: &'static str = "┓";
    pub const HEAVY_BOTTOM_LEFT: &'static str = "┗";
    pub const HEAVY_BOTTOM_RIGHT: &'static str = "┛";
    pub const HEAVY_BAR: &'static str = "┃";
    pub const DOUBLE_RULE: &'static str = "═";
    pub const DOUBLE_RULE_LEFT_TEE: &'static str = "╞";
    pub const DOUBLE_RULE_RIGHT_TEE: &'static str = "╡";
    pub const DOUBLE_RULE_CROSS: &'static str = "╪";
    pub const DOUBLE_RULE_DOUBLE_CROSS: &'static str = "╬";
    pub const DOUBLE_RULE_DOUBLE_BOTTOM_TEE: &'static str = "╩";
    pub const DOUBLE_TOP_LEFT: &'static str = "╔";
    pub const DOUBLE_TOP_RIGHT: &'static str = "╗";
    pub const DOUBLE_BOTTOM_LEFT: &'static str = "╚";
    pub const DOUBLE_BOTTOM_RIGHT: &'static str = "╝";
    pub const MORE: &'static str = "›";
}

pub fn padded(text: &str) -> String {
    format!(" {text} ")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Right,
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
        Align::Right => format!("{}{text}", " ".repeat(room)),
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

pub struct Canvas {
    characters: Vec<char>,
    styles: Vec<RichStyle>,
}

impl Canvas {
    pub fn new(width: usize) -> Canvas {
        Canvas { characters: vec![' '; width], styles: vec![RichStyle::default(); width] }
    }

    pub fn write(&mut self, column: i64, text: &str, style: &str) {
        self.write_style(column, text, &RichStyle::parse(style));
    }

    pub fn write_style(&mut self, column: i64, text: &str, style: &RichStyle) {
        for (offset, character) in text.chars().enumerate() {
            let place = column + offset as i64;
            if place >= 0 && (place as usize) < self.characters.len() {
                self.characters[place as usize] = character;
                self.styles[place as usize] = style.clone();
            }
        }
    }

    pub fn text(&self) -> Text {
        let mut result = Text::default();
        let mut start = 0;
        for place in 1..=self.characters.len() {
            if place == self.characters.len() || self.styles[place] != self.styles[start] {
                let piece: String = self.characters[start..place].iter().collect();
                result.append_style(&piece, self.styles[start].clone());
                start = place;
            }
        }
        result
    }
}
