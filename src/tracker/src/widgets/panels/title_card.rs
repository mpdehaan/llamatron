// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the animated title that a recording starts and ends with, and the start screen.

use std::f64::consts::{PI, TAU};

use llamatron_names::characters::SPACE;
use llamatron_names::style_names;
use llamatron_strings::texts::about;

use crate::screen::style::Style;
use crate::screen::text::{cell_width, centered_start, Text};
use crate::visualizers::picture::CHANNELS;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::Widget;

const TWO: f64 = 2.0;
const SQUARE: i32 = 2;

type Rgb = [f64; CHANNELS];

const TITLE_BLUE: Rgb = [60.0, 120.0, 255.0];
const ADDRESS_BLUE: Rgb = [80.0, 120.0, 210.0];
const SCANNER_BLUE: Rgb = [110.0, 165.0, 255.0];
const ON_BLACK: &str = "on rgb(0,0,0)";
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
const ADDRESS_FADE_SECONDS: f64 = 0.6;
const SCANNER_ROW: usize = LETTER_ROWS + 1;
const ADDRESS_ROW: usize = SCANNER_ROW + 2;
const PROMPT_ROW: usize = ADDRESS_ROW + 6;
const PROMPT_FADE_SECONDS: f64 = 0.5;
const PULSE_SECONDS: f64 = 1.6;
const PULSE_FLOOR: f64 = 0.4;
const PROMPT_LETTERS_LEAD: f64 = 2.5;
const PROMPT_DIM: Rgb = [40.0, 80.0, 170.0];
const PROMPT_BRIGHT: Rgb = [110.0, 160.0, 255.0];
const FADE_OUT_SECONDS: f64 = 0.8;
/// Levels are rounded to these steps so that many neighboring cells share one style.
const LEVEL_STEPS: f64 = 64.0;

fn ease(fraction: f64) -> f64 {
    (1.0 - (fraction.clamp(0.0, 1.0) * PI).cos()) / TWO
}

fn settle_end() -> f64 {
    WAVE_SECONDS + SETTLE_SECONDS
}

fn scan_start() -> f64 {
    settle_end() + SCAN_DELAY_SECONDS
}

fn scan_end() -> f64 {
    scan_start() + SCAN_SECONDS
}

fn scaled_letter(letter: char, scale: usize) -> Vec<String> {
    let rows = about::MSG_BLOCK_LETTERS
        .iter()
        .find(|(found, _)| found.starts_with(letter))
        .map_or(&[][..], |(_, rows)| *rows);
    rows.iter()
        .map(|row| {
            row.chars()
                .map(|character| character.to_string().repeat(scale))
                .collect()
        })
        .collect()
}

fn word_width(word: &str, scale: usize) -> usize {
    let letters: usize = word
        .chars()
        .map(|letter| {
            scaled_letter(letter, scale)
                .first()
                .map_or(0, |row| cell_width(row))
        })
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

fn prompt_level(elapsed: f64) -> f64 {
    let seconds_since_scan = elapsed - scan_end();
    if seconds_since_scan < 0.0 {
        return 0.0;
    }
    let pulse = (1.0 + (TAU * seconds_since_scan / PULSE_SECONDS).cos()) / TWO;
    ease(seconds_since_scan / PROMPT_FADE_SECONDS) * (PULSE_FLOOR + (1.0 - PULSE_FLOOR) * pulse)
}

fn fade_level(elapsed: f64, duration: Option<f64>) -> f64 {
    duration.map_or(1.0, |duration| {
        ease((duration - elapsed) / FADE_OUT_SECONDS)
    })
}

fn shaded_style(color: Rgb, level: f64) -> String {
    let step = (level.clamp(0.0, 1.0) * LEVEL_STEPS).round() / LEVEL_STEPS;
    let [red, green, blue] = color.map(|channel| (channel * step).round() as i64);
    Style::words_of(&[&Style::rgb_parts(red, green, blue), ON_BLACK])
}

type Cell = Option<(char, String)>;

fn line_from_cells(cells: &[Cell]) -> Text {
    let black = Style::words_of(&[style_names::DEFAULT, ON_BLACK]);
    let mut line = Text::default();
    let mut run = String::new();
    let mut style: Option<String> = None;
    for cell in cells {
        let (character, cell_style) = match cell {
            Some((character, style)) => (*character, style.clone()),
            None => (SPACE, black.clone()),
        };
        if style.as_ref() != Some(&cell_style) && !run.is_empty() {
            line.append(&run, style.as_deref().unwrap_or(""));
            run.clear();
        }
        style = Some(cell_style);
        run.push(character);
    }
    if !run.is_empty() {
        line.append(&run, style.as_deref().unwrap_or(""));
    }
    line
}

fn centered_text(text: &str, width: usize, color: Rgb, level: f64) -> Text {
    let mut cells: Vec<Cell> = vec![None; width];
    if level > 0.0 {
        let left = centered_start(width, cell_width(text));
        let style = shaded_style(color, level);
        for (offset, character) in text.chars().enumerate().take(width.saturating_sub(left)) {
            cells[left + offset] = Some((character, style.clone()));
        }
    }
    line_from_cells(&cells)
}

pub fn title_lines(width: usize, height: usize, elapsed: f64, duration: Option<f64>) -> Vec<Text> {
    let card = TitleCard {
        height,
        elapsed,
        duration,
        prompt: Prompt::Hidden,
    };
    card.draw(width, &mut Map::default())
}

pub fn start_lines(width: usize, height: usize, elapsed: f64) -> Vec<Text> {
    let card = TitleCard {
        height,
        elapsed,
        duration: None,
        prompt: Prompt::Shown,
    };
    card.draw(width, &mut Map::default())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prompt {
    Shown,
    Hidden,
}

/// `elapsed` and `duration` are in seconds.
pub struct TitleCard {
    pub height: usize,
    pub elapsed: f64,
    pub duration: Option<f64>,
    pub prompt: Prompt,
}

struct Layout {
    scale: usize,
    letters_width: usize,
    left: usize,
    top: usize,
    fade: f64,
}

struct LetterRow<'a> {
    line: i64,
    column: usize,
    text: &'a str,
    style: &'a str,
}

impl TitleCard {
    fn layout(&self, width: usize) -> Layout {
        let word = about::MSG_SPLASH_WORD;
        let scale = if word_width(word, WIDE_SCALE) <= width {
            WIDE_SCALE
        } else {
            NARROW_SCALE
        };
        let letters_width = word_width(word, scale);
        Layout {
            scale,
            letters_width,
            left: centered_start(width, letters_width),
            top: centered_start(self.height, self.title_height()),
            fade: fade_level(self.elapsed, self.duration),
        }
    }

    fn title_height(&self) -> usize {
        let last = match self.prompt {
            Prompt::Shown => PROMPT_ROW,
            Prompt::Hidden => ADDRESS_ROW,
        };
        last + 1
    }

    fn lines(&self, width: usize) -> Vec<Text> {
        let layout = self.layout(width);
        let mut cells: Vec<Vec<Cell>> = vec![vec![None; width]; self.height];
        self.draw_letters(&layout, &mut cells);
        self.draw_scanner(&layout, &mut cells);
        let mut lines: Vec<Text> = cells.iter().map(|row| line_from_cells(row)).collect();
        self.draw_address(&layout, width, &mut lines);
        self.draw_prompt(&layout, width, &mut lines);
        lines
    }

    fn draw_letters(&self, layout: &Layout, cells: &mut [Vec<Cell>]) {
        let word = about::MSG_SPLASH_WORD;
        let style = shaded_style(
            TITLE_BLUE,
            ease(self.elapsed / FADE_IN_SECONDS) * layout.fade,
        );
        let count = cell_width(word);
        let mut column = layout.left;
        for (index, letter) in word.chars().enumerate() {
            let rows = scaled_letter(letter, layout.scale);
            let wave = wave_offset(self.elapsed, index, count);
            for (row, text) in rows.iter().enumerate() {
                let letter_row = LetterRow {
                    line: layout.top as i64 + row as i64 - wave,
                    column,
                    text,
                    style: &style,
                };
                draw_row(cells, &letter_row);
            }
            column += rows.first().map_or(0, |row| cell_width(row)) + LETTER_GAP * layout.scale;
        }
    }

    fn draw_scanner(&self, layout: &Layout, cells: &mut [Vec<Cell>]) {
        let Some(line) = cells.get_mut(layout.top + SCANNER_ROW) else {
            return;
        };
        let block = about::MSG_BLOCK.chars().next().unwrap_or(SPACE);
        for offset in 0..layout.letters_width {
            let level = scanner_level(offset, layout.letters_width, self.elapsed);
            let cell_column = layout.left + offset;
            if level > 0.0 && cell_column < line.len() {
                line[cell_column] = Some((block, shaded_style(SCANNER_BLUE, level * layout.fade)));
            }
        }
    }

    fn draw_address(&self, layout: &Layout, width: usize, lines: &mut [Text]) {
        let Some(line) = lines.get_mut(layout.top + ADDRESS_ROW) else {
            return;
        };
        let level = ease((self.elapsed - settle_end()) / ADDRESS_FADE_SECONDS) * layout.fade;
        *line = centered_text(about::MSG_SPLASH_ADDRESS, width, ADDRESS_BLUE, level);
    }

    fn draw_prompt(&self, layout: &Layout, width: usize, lines: &mut [Text]) {
        if self.prompt == Prompt::Hidden {
            return;
        }
        let Some(line) = lines.get_mut(layout.top + PROMPT_ROW) else {
            return;
        };
        let level = prompt_level(self.elapsed);
        let color: Rgb = std::array::from_fn(|channel| {
            PROMPT_DIM[channel] + (PROMPT_BRIGHT[channel] - PROMPT_DIM[channel]) * level
        });
        let letters = (level * PROMPT_LETTERS_LEAD).min(1.0) * layout.fade;
        *line = centered_text(about::MSG_START_PROMPT, width, color, letters);
    }
}

fn draw_row(cells: &mut [Vec<Cell>], row: &LetterRow<'_>) {
    let Ok(line) = usize::try_from(row.line) else {
        return;
    };
    let Some(cells_line) = cells.get_mut(line) else {
        return;
    };
    for (offset, character) in row.text.chars().enumerate() {
        let cell_column = row.column + offset;
        if character != SPACE && cell_column < cells_line.len() {
            cells_line[cell_column] = Some((character, row.style.to_string()));
        }
    }
}

impl Widget for TitleCard {
    fn measure(&self, width: usize) -> Size {
        Size {
            width,
            height: self.height,
        }
    }

    fn draw(&self, width: usize, _map: &mut Map) -> Vec<Text> {
        self.lines(width)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_title_fills_its_screen_once_settled() {
        let (width, height) = (100, 30);
        let settled = settle_end() + SCAN_SECONDS + 1.0;
        let lines = title_lines(width, height, settled, None);
        assert_eq!(lines.len(), height);
        assert!(lines.iter().all(|line| line.cell_len() == width));
        let card = TitleCard {
            height,
            elapsed: settled,
            duration: None,
            prompt: Prompt::Hidden,
        };
        assert_eq!(card.measure(width), Size { width, height });
        assert!(lines
            .iter()
            .any(|line| line.text().contains(about::MSG_SPLASH_ADDRESS)));
    }

    #[test]
    fn the_start_screen_prompts_once_the_title_has_come_in() {
        let (width, height) = (100, 30);
        let shows = |elapsed: f64| {
            start_lines(width, height, elapsed)
                .iter()
                .any(|line| line.text().contains(about::MSG_START_PROMPT))
        };
        let early = settle_end();
        let settled = scan_end() + PROMPT_FADE_SECONDS;
        assert!(!shows(early));
        assert!(shows(settled));
    }
}
