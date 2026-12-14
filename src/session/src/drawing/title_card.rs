// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The animated title a recording starts and ends with and the start screen show, for every front end: its letters
//! waving in and settling, and the scanner's sweep under them, each cell lit as brightly as it is at a time into the
//! title. Each front end colors and draws the cells in its own way.

use std::f64::consts::{PI, TAU};

use llamatron_strings::text::about;

use crate::drawing::text::{cell_width, centered_start};

const TWO: f64 = 2.0;
const SQUARE: i32 = 2;
const LETTER_GAP: usize = 1;
/// A terminal's cells are about twice as tall as they are wide.
const WIDE_SCALE: usize = 2;
const NARROW_SCALE: usize = 1;
const LETTER_ROWS: usize = 5;
const FADE_IN_SECONDS: f64 = 0.8;
const WAVE_ROWS: f64 = 3.0;
const WAVE_SECONDS: f64 = 1.6;
const SETTLE_SECONDS: f64 = 0.8;
const WAVES_PER_SECOND: f64 = 1.2;
const SCAN_DELAY_SECONDS: f64 = 0.2;
const SCAN_SECONDS: f64 = 2.4;
const SCANNER_FRACTION: f64 = 0.25;
const SCANNER_ROW: usize = LETTER_ROWS + 1;
/// The row of the program's address, under the scanner's, counted from the title's top.
pub const ADDRESS_ROW: usize = SCANNER_ROW + 2;

/// A fraction from 0 to 1 eased in and out, slow at either end.
pub fn ease(fraction: f64) -> f64 {
    (1.0 - (fraction.clamp(0.0, 1.0) * PI).cos()) / TWO
}

/// When the title's letters have settled, in seconds into it.
pub fn settle_end() -> f64 {
    WAVE_SECONDS + SETTLE_SECONDS
}

fn scan_start() -> f64 {
    settle_end() + SCAN_DELAY_SECONDS
}

/// When the scanner's sweep under the letters ends, in seconds into the title.
pub fn scan_end() -> f64 {
    scan_start() + SCAN_SECONDS
}

/// When the title's letters have settled and when its scanner's sweep under them ends, in seconds into the card.
pub fn title_sweep_span() -> (f64, f64) {
    (settle_end(), scan_end())
}

/// What a lit cell of the title is part of, which a front end colors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitlePart {
    Letter,
    Scanner,
}

/// A lit cell of the title: its character, what it is part of, and how bright it is, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TitleLight {
    pub character: char,
    pub part: TitlePart,
    pub level: f64,
}

/// Where the title stands on a screen: the screen's width and height, the scale of its letters, how wide they are, their
/// left column and the title's top row.
pub struct TitleLayout {
    pub width: usize,
    height: usize,
    scale: usize,
    pub letters_width: usize,
    pub left: usize,
    pub top: usize,
}

impl TitleLayout {
    /// The title centered on a screen of a width and a height, as tall as a number of rows; its letters twice as wide
    /// where they fit.
    pub fn new(width: usize, height: usize, rows: usize) -> TitleLayout {
        let word = about::MSG_SPLASH_WORD;
        let scale = if word_width(word, WIDE_SCALE) <= width { WIDE_SCALE } else { NARROW_SCALE };
        let letters_width = word_width(word, scale);
        TitleLayout {
            width,
            height,
            scale,
            letters_width,
            left: centered_start(width, letters_width),
            top: centered_start(height, rows),
        }
    }

    /// The title's letters and the scanner under them, cell by cell on its screen, at a time into the title in seconds,
    /// each as bright as it is then times a fade from 0 to 1.
    pub fn lights(&self, elapsed: f64, fade: f64) -> Vec<Vec<Option<TitleLight>>> {
        let mut cells = vec![vec![None; self.width]; self.height];
        self.light_letters(elapsed, fade, &mut cells);
        self.light_scanner(elapsed, fade, &mut cells);
        cells
    }

    fn light_letters(&self, elapsed: f64, fade: f64, cells: &mut [Vec<Option<TitleLight>>]) {
        let word = about::MSG_SPLASH_WORD;
        let level = ease(elapsed / FADE_IN_SECONDS) * fade;
        let count = cell_width(word);
        let mut column = self.left;
        for (index, letter) in word.chars().enumerate() {
            let rows = scaled_letter(letter, self.scale);
            let wave = wave_offset(elapsed, index, count);
            for (row, text) in rows.iter().enumerate() {
                let line = self.top as i64 + row as i64 - wave;
                light_row(cells, &LetterRow { line, column, text, level });
            }
            column += rows.first().map_or(0, |row| cell_width(row)) + LETTER_GAP * self.scale;
        }
    }

    fn light_scanner(&self, elapsed: f64, fade: f64, cells: &mut [Vec<Option<TitleLight>>]) {
        let Some(line) = cells.get_mut(self.top + SCANNER_ROW) else {
            return;
        };
        let character = about::MSG_BLOCK.chars().next().unwrap_or(' ');
        for offset in 0..self.letters_width {
            let level = scanner_level(offset, self.letters_width, elapsed) * fade;
            let column = self.left + offset;
            if level > 0.0 && column < line.len() {
                line[column] = Some(TitleLight { character, part: TitlePart::Scanner, level });
            }
        }
    }
}

/// How bright each cell of the title's letters and of the scanner under them is, 0 to 1, at a time into the title in
/// seconds, on a screen of a width and a height: the title for a front end that draws it in its own way.
pub fn title_levels(width: usize, height: usize, elapsed: f64) -> Vec<Vec<f64>> {
    let layout = TitleLayout::new(width, height, ADDRESS_ROW + 1);
    let level = |cell: &Option<TitleLight>| cell.map_or(0.0, |lit| lit.level);
    let lights = layout.lights(elapsed, 1.0);
    lights.iter().map(|row| row.iter().map(level).collect()).collect()
}

fn scaled_letter(letter: char, scale: usize) -> Vec<String> {
    let rows = about::MSG_BLOCK_LETTERS
        .iter()
        .find(|(found, _)| found.starts_with(letter))
        .map_or(&[][..], |(_, rows)| *rows);
    rows.iter()
        .map(|row| row.chars().map(|character| character.to_string().repeat(scale)).collect())
        .collect()
}

fn word_width(word: &str, scale: usize) -> usize {
    let letters: usize = word
        .chars()
        .map(|letter| scaled_letter(letter, scale).first().map_or(0, |row| cell_width(row)))
        .sum();
    letters + LETTER_GAP * scale * cell_width(word).saturating_sub(1)
}

fn wave_offset(elapsed: f64, index: usize, count: usize) -> i64 {
    if elapsed >= settle_end() {
        return 0;
    }
    let height = if elapsed <= WAVE_SECONDS {
        WAVE_ROWS
    } else {
        WAVE_ROWS * (1.0 - ease((elapsed - WAVE_SECONDS) / SETTLE_SECONDS))
    };
    (height * (TAU * (WAVES_PER_SECOND * elapsed + index as f64 / count as f64)).sin()).round()
        as i64
}

fn scanner_level(column: usize, width: usize, elapsed: f64) -> f64 {
    if !(scan_start()..scan_end()).contains(&elapsed) {
        return 0.0;
    }
    let half = (width as f64 * SCANNER_FRACTION).max(1.0);
    let sweep = (elapsed - scan_start()) % SCAN_SECONDS / SCAN_SECONDS * TWO;
    let fraction = if sweep < 1.0 { sweep } else { TWO - sweep };
    let middle = -half + fraction * (width as f64 + TWO * half);
    let distance = (column as f64 - middle).abs();
    if distance >= half {
        return 0.0;
    }
    (PI / TWO * distance / half).cos().powi(SQUARE)
}

/// A row of a letter: the line it stands on, which may be above or below the screen, its first column, its text and
/// how bright it is.
struct LetterRow<'a> {
    line: i64,
    column: usize,
    text: &'a str,
    level: f64,
}

/// Light a row of a letter's text; a blank lights nothing.
fn light_row(cells: &mut [Vec<Option<TitleLight>>], row: &LetterRow<'_>) {
    let Some(cells_line) = usize::try_from(row.line).ok().and_then(|line| cells.get_mut(line))
    else {
        return;
    };
    for (offset, character) in row.text.chars().enumerate() {
        let cell_column = row.column + offset;
        if character != ' ' && cell_column < cells_line.len() {
            let level = row.level;
            cells_line[cell_column] =
                Some(TitleLight { character, part: TitlePart::Letter, level });
        }
    }
}
