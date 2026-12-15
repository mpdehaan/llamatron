// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the animated title that a recording starts and ends with, and the start screen: the session's lit cells of the
//! title colored, with the program's address and the start screen's prompt under them.

use std::f64::consts::TAU;

use llamatron_session::constants::styles;
use llamatron_session::drawing::map::Map;
use llamatron_session::drawing::style::Style;
use llamatron_session::drawing::text::{cell_width, centered_start};
use llamatron_session::drawing::title_card::{
    ease, scan_end, settle_end, TitleLayout, TitleLight, TitlePart, ADDRESS_ROW,
};
use llamatron_strings::text::about;

use crate::prelude::*;
use crate::widgets::Widget;

const TWO: f64 = 2.0;
/// A color's channels: red, green and blue.
const CHANNELS: usize = 3;

type Rgb = [f64; CHANNELS];

const TITLE_BLUE: Rgb = [60.0, 120.0, 255.0];
const ADDRESS_BLUE: Rgb = [80.0, 120.0, 210.0];
const SCANNER_BLUE: Rgb = [110.0, 165.0, 255.0];
const ON_BLACK: &str = "on rgb(0,0,0)";
const ADDRESS_FADE_SECONDS: f64 = 0.6;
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

fn prompt_level(elapsed: f64) -> f64 {
    let seconds_since_scan = elapsed - scan_end();
    if seconds_since_scan < 0.0 {
        return 0.0;
    }
    let pulse = (1.0 + (TAU * seconds_since_scan / PULSE_SECONDS).cos()) / TWO;
    ease(seconds_since_scan / PROMPT_FADE_SECONDS) * (PULSE_FLOOR + (1.0 - PULSE_FLOOR) * pulse)
}

fn fade_level(elapsed: f64, duration: Option<f64>) -> f64 {
    duration.map_or(1.0, |duration| ease((duration - elapsed) / FADE_OUT_SECONDS))
}

fn shaded_style(color: Rgb, level: f64) -> String {
    let step = (level.clamp(0.0, 1.0) * LEVEL_STEPS).round() / LEVEL_STEPS;
    let [red, green, blue] = color.map(|channel| (channel * step).round() as i64);
    Style::words_of(&[&Style::rgb_parts(red, green, blue), ON_BLACK])
}

/// A lit cell of the title: its character, its color and how bright it is, 0 to 1.
#[derive(Clone, Copy)]
struct LitCell {
    character: char,
    color: Rgb,
    level: f64,
}

type TitleCell = Option<LitCell>;

/// A cell the session lights, in its part's color.
fn colored(light: TitleLight) -> LitCell {
    let color = match light.part {
        TitlePart::Letter => TITLE_BLUE,
        TitlePart::Scanner => SCANNER_BLUE,
    };
    LitCell { character: light.character, color, level: light.level }
}

fn line_from_cells(cells: &[TitleCell]) -> Text {
    let black = Style::words_of(&[styles::DEFAULT, ON_BLACK]);
    let mut line = Text::default();
    let mut run = String::new();
    let mut style: Option<String> = None;
    for cell in cells {
        let (character, cell_style) = match cell {
            Some(lit) => (lit.character, shaded_style(lit.color, lit.level)),
            None => (' ', black.clone()),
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
    let mut cells: Vec<TitleCell> = vec![None; width];
    if level > 0.0 {
        let left = centered_start(width, cell_width(text));
        for (offset, character) in text.chars().enumerate().take(width.saturating_sub(left)) {
            cells[left + offset] = Some(LitCell { character, color, level });
        }
    }
    line_from_cells(&cells)
}

pub(crate) fn title_lines(
    width: usize,
    height: usize,
    elapsed: f64,
    duration: Option<f64>,
) -> Vec<Text> {
    let card = TitleCard { height, elapsed, duration, prompt: PromptVisibility::Hidden };
    card.draw(width, &mut Map::default())
}

pub(crate) fn start_lines(width: usize, height: usize, elapsed: f64) -> Vec<Text> {
    let card = TitleCard { height, elapsed, duration: None, prompt: PromptVisibility::Shown };
    card.draw(width, &mut Map::default())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PromptVisibility {
    Shown,
    Hidden,
}

/// `elapsed` and `duration` are in seconds.
pub(crate) struct TitleCard {
    pub(crate) height: usize,
    pub(crate) elapsed: f64,
    pub(crate) duration: Option<f64>,
    pub(crate) prompt: PromptVisibility,
}

impl TitleCard {
    fn title_height(&self) -> usize {
        let last = match self.prompt {
            PromptVisibility::Shown => PROMPT_ROW,
            PromptVisibility::Hidden => ADDRESS_ROW,
        };
        last + 1
    }

    fn lines(&self, width: usize) -> Vec<Text> {
        let layout = TitleLayout::new(width, self.height, self.title_height());
        let fade = fade_level(self.elapsed, self.duration);
        let lights = layout.lights(self.elapsed, fade);
        let mut lines: Vec<Text> = lights
            .iter()
            .map(|row| {
                line_from_cells(&row.iter().map(|cell| cell.map(colored)).collect::<Vec<_>>())
            })
            .collect();
        self.draw_address(&layout, fade, &mut lines);
        self.draw_prompt(&layout, fade, &mut lines);
        lines
    }

    fn draw_address(&self, layout: &TitleLayout, fade: f64, lines: &mut [Text]) {
        let Some(line) = lines.get_mut(layout.top + ADDRESS_ROW) else {
            return;
        };
        let level = ease((self.elapsed - settle_end()) / ADDRESS_FADE_SECONDS) * fade;
        *line = centered_text(about::MSG_SPLASH_ADDRESS, layout.width, ADDRESS_BLUE, level);
    }

    fn draw_prompt(&self, layout: &TitleLayout, fade: f64, lines: &mut [Text]) {
        if self.prompt == PromptVisibility::Hidden {
            return;
        }
        let Some(line) = lines.get_mut(layout.top + PROMPT_ROW) else {
            return;
        };
        let level = prompt_level(self.elapsed);
        let color: Rgb = std::array::from_fn(|channel| {
            PROMPT_DIM[channel] + (PROMPT_BRIGHT[channel] - PROMPT_DIM[channel]) * level
        });
        let letters = (level * PROMPT_LETTERS_LEAD).min(1.0) * fade;
        *line = centered_text(about::MSG_START_PROMPT, layout.width, color, letters);
    }
}

impl Widget for TitleCard {
    fn draw(&self, width: usize, _map: &mut Map) -> Vec<Text> {
        self.lines(width)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Long enough after the scanner's sweep for anything still coming in to have come in.
    const AFTER_SWEEP: f64 = 1.0;

    #[test]
    fn the_title_fills_its_screen_once_settled() {
        let (width, height) = (100, 30);
        let settled = scan_end() + AFTER_SWEEP;
        let lines = title_lines(width, height, settled, None);
        assert_eq!(lines.len(), height);
        assert!(lines.iter().all(|line| line.cell_len() == width));
        assert!(lines.iter().any(|line| line.text().contains(about::MSG_SPLASH_ADDRESS)));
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
