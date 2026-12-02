// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What every screen draws with: the styles, the box characters, and the helpers
//! that fit text to a width.

use llamatron_names::units::HALVES;
use llamatron_names::{characters, style_names};

use crate::screen::style::Style as RichStyle;
use crate::screen::text::{cell_width, Text};

/// A blank cell as text; a page's indent; and the drawing characters several grids draw with, a solid block, a light
/// horizontal line and a dashed vertical one, a bar's line in a roll.
pub const SPACE: &str = " ";
pub const INDENT: &str = "  ";
pub const FULL_BLOCK: char = '█';
pub const LINE_CHARACTER: char = '─';
pub const DASHED_BAR: char = '┊';
/// The cursor's mark, drawn in the cursor's color; and the mark of a list's chosen value where the cursor is in another
/// list beside it, as on the Chord dialog.
pub const SELECTED_MARK: &str = "❯ ";
pub const PICKED_MARK: &str = "• ";

/// What a row starts with: the mark when the cursor is on it, and the indent otherwise.
pub fn cursor_mark(selected: bool) -> &'static str {
    if selected {
        SELECTED_MARK
    } else {
        INDENT
    }
}

/// What a row starts with, drawn: the cursor's mark in the cursor's color where the cursor is on it, else the plain
/// indent.
pub fn cursor_text(selected: bool) -> Text {
    let style = if selected {
        Style::CURSOR
    } else {
        Style::PLAIN
    };
    let mut text = Text::default();
    text.append(cursor_mark(selected), style);
    text
}

/// A row's line: the cursor's mark in the cursor's color, then the row's text in its style, fitted together to a width.
pub fn marked_row(selected: bool, text: &str, width: usize, style: &str) -> Text {
    let mark = cursor_mark(selected);
    let mut line = cursor_text(selected);
    line.append(&fit(text, width.saturating_sub(cell_width(mark))), style);
    line
}

/// The only styles the tracker draws with, so that it suits any terminal background.
pub struct Style;

impl Style {
    /// Bold, for a label under the cursor and a heading.
    pub const BOLD: &'static str = style_names::BOLD;
    /// Dim, for what only reports, such as the status line and a remark.
    pub const DIM: &'static str = style_names::DIM;
    /// Reverse video, only for things that act.
    pub const REVERSE: &'static str = style_names::REVERSE;
    pub const PLAIN: &'static str = "";
    pub const SELECTED_EDGE: &'static str = "";
    /// The cursor's mark and a list's chosen value, azure: an exact color of middling brightness, which reads alike on
    /// a white and a black terminal, and which nothing else in the program uses.
    pub const CURSOR: &'static str = "rgb(30,120,230)";
    /// A list's chosen value where the cursor is on it, in the cursor's color and bold.
    pub const CURSOR_HERE: &'static str = "bold rgb(30,120,230)";
    pub const PLAYING: &'static str = "bold red";
    pub const SOUNDING: &'static str = "bold green";
    /// The pattern grid's ghost line.
    pub const CHORD_NOTE: &'static str = style_names::GREEN;
    /// A chord's keys and a scale's on a dialog's keyboard, green and cyan by the terminal's palette numbers.
    pub const CHORD_KEY: &'static str = "bold color(2)";
    pub const SCALE_KEY: &'static str = "color(6)";
    /// The playing step's mark on the pattern grid.
    pub const READ_HEAD: &'static str = style_names::KHAKI1;
    pub const KEYSWITCH_LIGHT: &'static str = "bold magenta";
    pub const DRAW_LIGHT: &'static str = "bold #be5aff";
    pub const DRAW_LIGHT_REVERSED: &'static str = "bold reverse #be5aff";
    pub const REFUSAL: &'static str = "rgb(255,176,0)";
    /// Red, by the terminal's palette number, which is its red.
    pub const DELETE_TITLE: &'static str = "bold color(1)";
    /// The rules between Arrange's rows.
    pub const DETAILS_DIVIDER: &'static str = style_names::BLUE;
    /// Arrange's frame of its headings and the line between its main and drum tracks.
    pub const GRID_FRAME: &'static str = style_names::GREEN;
    /// The frame of Arrange's chosen cell while a clip is picked or cut.
    pub const DETAILS_LOCKED: &'static str = style_names::GREEN;
    /// An Arrange cell's stock value.
    pub const DETAILS_STOCK: &'static str = style_names::RED;
    pub const KEY: &'static str = "bold reverse";
}

/// The box-drawing characters the pages draw with.
pub struct BoxCharacters;

impl BoxCharacters {
    pub const HEAVY_RULE: &'static str = "━";
    pub const RULE: &'static str = "─";
    pub const BAR: &'static str = "│";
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

/// Text with a space on each side, as a key label or a selected value is shown.
pub fn padded(text: &str) -> String {
    format!(" {text} ")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Right,
    Center,
}

/// Text cut or padded to exactly a width, cut with an ellipsis.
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
        cut.push(characters::ELLIPSIS);
        return cut;
    }
    let room = width - characters.len();
    match align {
        Align::Right => format!("{}{text}", " ".repeat(room)),
        // Python's str.center puts the odd space on the right, unless the text's length is odd and the room odd too.
        Align::Center => {
            let left = room / HALVES + (room & width & 1);
            format!("{}{text}{}", " ".repeat(left), " ".repeat(room - left))
        }
        Align::Left => format!("{text}{}", " ".repeat(room)),
    }
}

/// Text as lines of at most width characters, broken between words, as a dialog shows a message.
pub fn wrapped(text: &str, width: usize) -> Vec<Text> {
    let mut lines = Vec::new();
    let mut line = String::new();
    let words = text
        .split_whitespace()
        .flat_map(|word| pieces_of(word, width));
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

/// A word as pieces no wider than a width, so that a word wider than the room, such as a long path, is broken across
/// lines rather than running past them; a word that fits is one piece.
fn pieces_of(word: &str, width: usize) -> Vec<String> {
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

/// One line of a screen, drawn in pieces that can overlap, for pages that lay a frame over a grid: later writes cover
/// earlier ones.
pub struct Canvas {
    characters: Vec<char>,
    styles: Vec<RichStyle>,
}

impl Canvas {
    pub fn new(width: usize) -> Canvas {
        Canvas {
            characters: vec![characters::SPACE; width],
            styles: vec![RichStyle::default(); width],
        }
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

    /// The finished line, one span per run of the same style.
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
