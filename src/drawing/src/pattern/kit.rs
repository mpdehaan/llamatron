// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a kit pattern's grid, a row a voice over the lanes of the voice a hit was last put on, under the line of its
//! steps and voices on screen; lays it out to keep the cursor in sight, and finds the row and step under a character.

use llamatron_model::objects::pattern::beat_steps::BeatSteps;
use llamatron_model::objects::pattern::kit_hits::{HitStrength, HitVelocity, KitHit};
use llamatron_model::objects::pattern::kit_lanes::{KitLane, LANES};
use llamatron_model::objects::pattern::kit_rows::{kit_rows, voice_line, KitRow};
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::pages::pattern_cursor::KitCursorRow;
use llamatron_strings::marks;

use crate::drawn::Role;
use crate::geometry::Size;
use crate::map::{Map, PageImage};
use crate::pattern::header::{places_line, steps_shown_text, voices_shown_text};
use crate::pattern::PatternDrawing;
use crate::pattern_grid::{LabelKind, PatternGridWidths, RowLines, RuledLineKind, StepSpan};
use crate::step_grid::{StepGrid, StepGridPart};
use crate::text::{cell_width, Text};
use crate::viewport::ScrollingList;

const HIT_CELL_WIDTH: usize = 3;
/// The widest column of names that leaves sixteen steps on a screen of 80 columns.
const MAX_LABEL_WIDTH: usize = 14;
const LABEL_MARGIN: usize = 2;
/// The page's lines besides its voices: the line of what is on screen, the step numbers and the rules around them, and
/// the lanes and their rules.
const LINES_AROUND_VOICES: usize = 9;

/// The steps on screen, and the height there is for the page.
#[derive(Clone, Copy)]
struct KitView<'a> {
    steps: StepSpan<'a>,
    height: usize,
}

/// A kit's page as drawn: the line of the steps and voices on screen, the grid under it, and which voices are on screen.
struct DrawnKit {
    above: Vec<Text>,
    grid: StepGrid,
    voices: ScrollingList,
}

/// The one line of a voice's row or a lane's.
const ROW_LINE: usize = 0;

/// A row with nothing selected in it, of a cell a step.
fn row(label: &str, kind: LabelKind, steps: StepSpan<'_>, cells: Vec<String>) -> RowLines {
    RowLines {
        labels: vec![label.to_string()],
        label_kinds: vec![kind],
        heading: false,
        cells: cells.into_iter().map(|cell| vec![cell]).collect(),
        first: steps.first,
        last: steps.last,
        selected: None,
        blocked: Vec::new(),
        inherited: Vec::new(),
        gauge: Vec::new(),
        filled: Vec::new(),
    }
}

/// The role of the box a hit fills its cell with, by how hard it is.
fn hit_role(strength: HitStrength) -> Role {
    match strength {
        HitStrength::Soft => Role::SoftHit,
        HitStrength::Medium => Role::MediumHit,
        HitStrength::Hard => Role::HardHit,
    }
}

/// A voice's row, its cells blank and each of its hits a box filling its cell.
fn voice_row(voice: &KitRow, pattern: &Pattern, steps: StepSpan<'_>) -> RowLines {
    let cells = vec![String::new(); steps.last - steps.first];
    let mut drawn = row(&voice.name, LabelKind::Plain, steps, cells);
    drawn.filled = (steps.first..steps.last)
        .filter_map(|step| Some((step, hit_role(pattern.hits().at(voice.sound, step)?.strength()))))
        .collect();
    drawn
}

/// How many of a kit's voices fit in a height.
fn visible_voices(height: usize) -> usize {
    height.saturating_sub(LINES_AROUND_VOICES).max(1)
}

impl<'a> PatternDrawing<'a> {
    /// The kit's voices, the bottom of the grid's first.
    fn voices(&self) -> Vec<KitRow> {
        kit_rows(self.scope, self.name, None)
    }

    /// The widths of the voices' names, as wide as the widest within its limit, and of a hit's cell.
    pub fn kit_widths(&self) -> PatternGridWidths {
        let widest = self.voices().iter().map(|row| cell_width(&row.name)).max().unwrap_or(0);
        PatternGridWidths {
            label: (widest + LABEL_MARGIN).min(MAX_LABEL_WIDTH),
            cell: HIT_CELL_WIDTH,
        }
    }

    /// The lines of voices a height shows: from the line a person moved the view to, else scrolled only as far as shows
    /// the cursor's voice.
    fn voices_window(&self, count: usize, height: usize) -> ScrollingList {
        let (previous_first, cursor) = match self.moved.top_voice_line {
            Some(line) => (line, line),
            None => (self.scroll.first_line, voice_line(self.cursor.kit.voice(), count)),
        };
        ScrollingList {
            item_count: count,
            visible_count: visible_voices(height),
            previous_first,
            cursor,
        }
    }

    /// The drawing with its cursor's step and voice held to the pattern's, scrolled to show both in a body of a size.
    pub fn kit_laid_out(&self, body: Size, pattern: &Pattern) -> PatternDrawing<'a> {
        let count = self.voices().len();
        let mut laid = *self;
        laid.cursor.step = self.cursor_step(pattern.step_count() as usize);
        let voice = self.cursor.kit.voice().min(count.saturating_sub(1));
        laid.cursor.kit = match self.cursor.kit {
            KitCursorRow::Voice(_) => KitCursorRow::Voice(voice),
            KitCursorRow::Lane { lane, .. } => KitCursorRow::Lane { voice, lane },
        };
        laid.lanes_voice = self.lanes_voice.min(count.saturating_sub(1));
        laid.scroll.first_line = laid.voices_window(count, body.height).visible_items().start;
        let shown = laid.kit_widths().steps_across(body.width);
        laid.scroll.first_step = laid.shown_steps(pattern.step_count() as usize, shown).0;
        laid
    }

    /// The row of the voice under the cursor, whose cell there says its hit's velocity of its own in place of a box; a
    /// hit at the Default velocity keeps its box, the Velocity lane alone marking that velocity as inherited.
    fn chosen_voice_row(&self, voice: &KitRow, pattern: &Pattern, steps: StepSpan<'_>) -> RowLines {
        let mut drawn = voice_row(voice, pattern, steps);
        if let KitCursorRow::Lane { .. } = self.cursor.kit {
            drawn.label_kinds = vec![LabelKind::Chosen];
            return drawn;
        }
        drawn.label_kinds = vec![LabelKind::Cursor];
        let step = self.cursor.step;
        drawn.selected = Some(ROW_LINE);
        let hit = pattern.hits().at(voice.sound, step);
        if let Some(hit @ KitHit { velocity: HitVelocity::Own(_), .. }) = hit {
            drawn.cells[step - steps.first] = vec![KitLane::Velocity.cell(hit)];
            drawn.filled.retain(|(filled, _)| *filled != step);
        }
        drawn
    }

    fn lane_row(&self, lane: KitLane, hits: &[Option<KitHit>], steps: StepSpan<'_>) -> RowLines {
        let has_cursor =
            matches!(self.cursor.kit, KitCursorRow::Lane { lane: on, .. } if on == lane);
        let kind = if has_cursor { LabelKind::Cursor } else { LabelKind::Plain };
        let shown: Vec<Option<KitHit>> =
            (steps.first..steps.last).map(|step| hits.get(step).copied().flatten()).collect();
        let cells = shown
            .iter()
            .map(|hit| hit.map_or(marks::MSG_BLOCKED_CELL.to_string(), |hit| lane.cell(hit)))
            .collect();
        let mut drawn = row(&lane.label(), kind, steps, cells);
        drawn.blocked = (steps.first..steps.last)
            .zip(&shown)
            .filter(|(_, hit)| hit.is_none())
            .map(|(step, _)| step)
            .collect();
        drawn.selected = has_cursor.then_some(ROW_LINE);
        drawn
    }

    fn kit_grid_parts(&self, pattern: &Pattern, view: KitView<'_>) -> Vec<StepGridPart> {
        let KitView { steps, height } = view;
        let voices = self.voices();
        let chosen = self.cursor.kit.voice();
        let mut parts = StepGridPart::head();
        for line in self.voices_window(voices.len(), height).visible_items() {
            let place = voice_line(line, voices.len());
            let voice = &voices[place];
            let drawn = if place == chosen {
                self.chosen_voice_row(voice, pattern, steps)
            } else {
                voice_row(voice, pattern, steps)
            };
            parts.push(StepGridPart::Row(Box::new(drawn)));
        }
        parts.push(StepGridPart::Rule(RuledLineKind::Inner));
        let sound = voices[self.lanes_voice.min(voices.len() - 1)].sound;
        let hits: Vec<Option<KitHit>> =
            (0..pattern.step_count() as usize).map(|step| pattern.hits().at(sound, step)).collect();
        for lane in LANES {
            parts.push(StepGridPart::Row(Box::new(self.lane_row(lane, &hits, steps))));
        }
        parts.push(StepGridPart::Rule(RuledLineKind::Bottom));
        parts
    }

    /// The kit's grid under the line of its steps and voices on screen in a body of a size.
    pub fn kit_body(&self, pattern: &Pattern, size: Size) -> PageImage {
        let DrawnKit { above, grid, voices } = self.kit_drawn(pattern, size);
        let mut map = Map::default();
        let mut drawing = grid.drawing(&above, &mut map);
        drawing.scrolled_rows =
            grid.scrolled_rows(above.len(), voices.visible_items(), voices.item_count);
        PageImage { drawing, map: map.below(above.len()) }
    }

    /// The row of the kit's grid and the step of the cell a window draws at a line and a column of its drawing, in the
    /// room it has: on a voice's cell its voice, on a lane's its lane of the voice the lanes show; none where no cell
    /// is drawn there.
    pub fn kit_view_on_cell(
        &self,
        pattern: &Pattern,
        size: Size,
        (line, column): (usize, usize),
    ) -> Option<(KitCursorRow, usize)> {
        let DrawnKit { above, grid, voices } = self.kit_drawn(pattern, size);
        let (row, step) = grid.cell_at(line.checked_sub(above.len())?, column)?;
        let shown = voices.visible_items();
        let kit_row = match row.checked_sub(shown.len()) {
            None => KitCursorRow::Voice(voice_line(shown.start + row, voices.item_count)),
            Some(lane) => KitCursorRow::Lane { voice: self.lanes_voice, lane: *LANES.get(lane)? },
        };
        Some((kit_row, step))
    }

    /// A kit's page as it is drawn in the room a window has.
    fn kit_drawn(&self, pattern: &Pattern, size: Size) -> DrawnKit {
        let widths = self.kit_widths();
        let count = pattern.step_count() as usize;
        let (first, last) = self.shown_steps(count, widths.steps_across(size.width));
        let beats = BeatSteps::of(pattern, self.scope);
        let steps = StepSpan { first, last, beats: &beats };
        let height = size.height;
        let grid = StepGrid {
            parts: self.kit_grid_parts(pattern, KitView { steps, height }),
            first,
            last,
            cursor_step: self.cursor.step,
            beats: beats.clone(),
            widths,
        };
        let voices = self.voices_window(self.voices().len(), height);
        let places = [steps_shown_text(count, first, last), voices_shown_text(&voices)];
        DrawnKit { above: vec![places_line(&places, size.width)], grid, voices }
    }
}
