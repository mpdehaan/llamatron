// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a kit pattern's grid and its lanes, and describes the step under the cursor.

use llamatron_model::objects::kit_hits::KitHit;
use llamatron_model::objects::pattern::Pattern;
use llamatron_names::fill;
use llamatron_names::midi::MAX_VELOCITY;
use llamatron_strings::{marks, messages, named, shown};

use super::lane::{Lane, LANES};
use super::{voice_line, Part};
use crate::music::kit_rows::KitRow;
use crate::page_core::app::App;
use crate::page_core::page::Drawn;
use crate::pages::listening::sounding_step;
use crate::pages::pattern::pattern_editor::PatternEditor;
use crate::screen::text::cell_width;
use crate::widgets::geometry::Size;
use crate::widgets::grids::pattern_grid::{
    GridWidths, LabelKind, RowLines, Rule, RuleKind, StepSpan,
};
use crate::widgets::grids::step_grid::{GridPart, StepGrid};
use crate::widgets::map::Map;
use crate::widgets::Widget;

const HIT_CELL_WIDTH: usize = 3;
/// The widest column of names that leaves sixteen steps on a screen of 80 columns.
const MAX_LABEL_WIDTH: usize = 14;
const LABEL_MARGIN: usize = 2;
/// The velocities are in thirds, each drawn as a block of its own.
const BLOCKS: i64 = 3;

/// The steps on screen, and the height there is for the page.
#[derive(Clone, Copy)]
struct KitView<'a> {
    steps: StepSpan<'a>,
    height: usize,
}

fn block(hit: KitHit) -> &'static str {
    let blocks = [
        marks::MSG_SOFT_HIT,
        marks::MSG_MEDIUM_HIT,
        marks::MSG_HARD_HIT,
    ];
    let place = (hit.velocity * BLOCKS / (MAX_VELOCITY + 1)).clamp(0, BLOCKS - 1);
    blocks[place as usize]
}

fn rule(kind: RuleKind, steps: StepSpan<'_>) -> GridPart {
    GridPart::Rule(Rule {
        kind,
        first: steps.first,
        last: steps.last,
        beats: steps.beats.to_vec(),
        boxed: None,
        joints: true,
    })
}

/// A row with nothing selected in it, of a cell a step.
fn row(label: &str, kind: LabelKind, steps: StepSpan<'_>, cells: Vec<String>) -> RowLines {
    RowLines {
        labels: vec![label.to_string()],
        label_kinds: vec![kind],
        heading: false,
        cells: cells.into_iter().map(|cell| vec![cell]).collect(),
        first: steps.first,
        last: steps.last,
        beats: steps.beats.to_vec(),
        selected: None,
        blocked: Vec::new(),
    }
}

fn voice_row(voice: &KitRow, pattern: &Pattern, steps: StepSpan<'_>) -> RowLines {
    let mut cells = Vec::new();
    for step in steps.first..steps.last {
        let hit = pattern.hits().at(voice.sound, step);
        cells.push(hit.map_or(String::new(), |hit| block(hit).to_string()));
    }
    row(&voice.name, LabelKind::Plain, steps, cells)
}

impl PatternEditor {
    pub(super) fn kit_widths(&self, app: &App) -> GridWidths {
        let mut widest = 0;
        for row in self.kit_rows(app) {
            widest = widest.max(cell_width(&row.name));
        }
        GridWidths {
            label: (widest + LABEL_MARGIN).min(MAX_LABEL_WIDTH),
            cell: HIT_CELL_WIDTH,
        }
    }

    /// The row of the voice under the cursor, whose cell there says its hit's velocity in place of a block.
    fn chosen_voice_row(&self, voice: &KitRow, pattern: &Pattern, steps: StepSpan<'_>) -> RowLines {
        let mut drawn = voice_row(voice, pattern, steps);
        if self.kit.part == Part::Lanes {
            drawn.label_kinds = vec![LabelKind::Chosen];
            return drawn;
        }
        drawn.label_kinds = vec![LabelKind::Cursor];
        let line = 0;
        drawn.selected = Some((self.step, line));
        if let Some(hit) = pattern.hits().at(voice.sound, self.step) {
            drawn.cells[self.step - steps.first] = vec![hit.velocity.to_string()];
        }
        drawn
    }

    fn lane_row(&self, lane: Lane, hits: &[Option<KitHit>], steps: StepSpan<'_>) -> RowLines {
        let has_cursor = self.kit.part == Part::Lanes && self.kit.lane == lane;
        let kind = if has_cursor {
            LabelKind::Cursor
        } else {
            LabelKind::Plain
        };
        let mut cells = Vec::new();
        let mut blocked = Vec::new();
        for step in steps.first..steps.last {
            let hit = hits.get(step).copied().flatten();
            if hit.is_none() {
                blocked.push(step);
            }
            let empty = marks::MSG_BLOCKED_CELL.to_string();
            cells.push(hit.map_or(empty, |hit| lane.cell(hit)));
        }
        let mut drawn = row(&lane.label(), kind, steps, cells);
        drawn.blocked = blocked;
        let line = 0;
        drawn.selected = has_cursor.then_some((self.step, line));
        drawn
    }

    fn kit_grid_parts(&self, app: &App, pattern: &Pattern, view: KitView<'_>) -> Vec<GridPart> {
        let KitView { steps, height } = view;
        let voices = self.kit_rows(app);
        let mut parts = vec![
            rule(RuleKind::Top, steps),
            GridPart::StepNumbers,
            rule(RuleKind::Heading, steps),
        ];
        for line in self.voices_window(app, height).visible_items() {
            let place = voice_line(line, voices.len());
            let voice = &voices[place];
            let drawn = if place == self.kit.voice {
                self.chosen_voice_row(voice, pattern, steps)
            } else {
                voice_row(voice, pattern, steps)
            };
            parts.push(GridPart::Row(drawn));
        }
        parts.push(rule(RuleKind::Inner, steps));
        let sound = self.kit_row(app).sound;
        let mut hits = Vec::new();
        for step in 0..pattern.step_count() as usize {
            hits.push(pattern.hits().at(sound, step));
        }
        for lane in LANES {
            parts.push(GridPart::Row(self.lane_row(lane, &hits, steps)));
        }
        parts.push(rule(RuleKind::Bottom, steps));
        parts
    }

    fn voices_shown_text(&self, app: &App, height: usize) -> String {
        let window = self.voices_window(app, height);
        let visible = window.visible_items();
        if visible.len() == window.item_count {
            return String::new();
        }
        let is_above = visible.start > 0;
        let is_below = visible.end < window.item_count;
        let before = if is_above { marks::MSG_MORE_ABOVE } else { "" };
        let after = if is_below { marks::MSG_MORE_BELOW } else { "" };
        let words = [
            (fill::BEFORE, before.into()),
            (fill::FIRST, (window.item_count - visible.end + 1).into()),
            (fill::LAST, (window.item_count - visible.start).into()),
            (fill::AFTER, after.into()),
        ];
        named(marks::MSG_VOICES_SHOWN, &words)
    }

    /// What the step of the voice under the cursor plays.
    pub(in crate::pages::pattern::pattern_editor) fn describe_hit(&self, app: &App) -> String {
        let voice = self.kit_row(app).name;
        let place = [
            (fill::VOICE, voice.as_str().into()),
            (fill::STEP, (self.cursor_step(app) + 1).into()),
        ];
        let Some(hit) = self.hit(app) else {
            return named(messages::MSG_DESCRIBE_NO_HIT, &place);
        };
        let accent = if hit.accent {
            messages::MSG_DESCRIBE_HIT_ACCENT
        } else {
            ""
        };
        let chance = hit.chance.map_or(String::new(), |chance| {
            let percent = shown::percent(chance);
            let words = [(fill::CHANCE, percent.as_str().into())];
            named(messages::MSG_DESCRIBE_HIT_CHANCE, &words)
        });
        let [voice, step] = place;
        let words = [
            voice,
            step,
            (fill::VELOCITY, hit.velocity.into()),
            (fill::ACCENT, accent.into()),
            (fill::CHANCE, chance.as_str().into()),
        ];
        named(messages::MSG_DESCRIBE_HIT, &words)
    }

    pub(in crate::pages::pattern::pattern_editor) fn kit_body(
        &self,
        app: &App,
        pattern: &Pattern,
        size: Size,
    ) -> Drawn {
        let widths = self.kit_widths(app);
        let count = pattern.step_count() as usize;
        let (first, last) = self.window_of_steps(count, widths.steps_across(size.width));
        let beats = self.beats(app, pattern);
        let steps = StepSpan {
            first,
            last,
            beats: &beats,
        };
        let height = size.height;
        let grid = StepGrid {
            parts: self.kit_grid_parts(app, pattern, KitView { steps, height }),
            first,
            last,
            beats: beats.clone(),
            sounding: sounding_step(app, &self.name),
            widths,
        };
        let places = [
            self.steps_shown_text(count, first, last),
            self.voices_shown_text(app, height),
        ];
        let mut lines = vec![self.kit_header(app, pattern, (&places, size.width))];
        let above = lines.len();
        let mut map = Map::default();
        lines.extend(grid.draw(size.width, &mut map));
        Drawn {
            lines,
            map: map.below(above),
        }
    }
}
