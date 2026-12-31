// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a kit pattern's grid, a row a voice, under the line of its steps and voices on screen; under it the line that
//! describes the cursor's step, and the lanes of the voice a hit was last put on; lays it out so that the cursor is on
//! screen, and finds the row and step under a character.

use llamatron_model::objects::pattern::beat_steps::BeatSteps;
use llamatron_model::objects::pattern::kit_hits::KitHit;
use llamatron_model::objects::pattern::kit_lanes::{KitLane, LANES};
use llamatron_model::objects::pattern::kit_rows::{kit_rows, voice_line, KitRow};
use llamatron_model::objects::pattern::note_settings::NoteSettings;
use llamatron_model::objects::pattern::step_description::hit_description;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::pages::pattern_cursor::KitCursorRow;
use llamatron_strings::marks;

use crate::drawn::Drawing;
use crate::geometry::Size;
use crate::map::{Map, PageImage};
use crate::pattern::header::{places_line, steps_shown_text, voices_shown_text};
use crate::pattern::roll::{description_lines, LINES_AFTER_GRID};
use crate::pattern::rows_map::MappedRows;
use crate::pattern::step_box::FRAME_LINES;
use crate::pattern::PatternDrawing;
use crate::pattern_grid::{LabelKind, PatternGridWidths, RuledLineKind, StepGridRow, StepSpan};
use crate::step_grid::{StepGrid, StepGridPart};
use crate::text::{cell_width, Text};
use crate::viewport::ScrollingList;

const HIT_CELL_WIDTH: usize = 3;
/// The widest column of names that leaves sixteen steps on a screen of 80 columns.
const MAX_LABEL_WIDTH: usize = 14;
const LABEL_MARGIN: usize = 2;
/// The page's lines besides its voices: the line of what is on screen, the frame's top, the step numbers, the lines of
/// the cursor's step, and the lanes in their frame.
const LINES_AROUND_VOICES: usize = 3 + LINES_AFTER_GRID + FRAME_LINES + LANES.len();

/// The steps on screen, and the height there is for the page.
#[derive(Clone, Copy)]
struct KitView<'a> {
    steps: StepSpan<'a>,
    height: usize,
}

/// A kit's page as drawn: the line of the steps and voices on screen, the voices' grid, which of them are on screen, the
/// line that describes the cursor's step, and the lanes' grid.
struct DrawnKit {
    above: Text,
    grid: StepGrid,
    voices: ScrollingList,
    description: String,
    lanes: StepGrid,
}

impl DrawnKit {
    /// The line the voices' grid starts on, under the line of what is on screen.
    const GRID_TOP: usize = 1;

    /// The line the lanes' grid starts on.
    fn lanes_top(&self) -> usize {
        DrawnKit::GRID_TOP + self.grid.height() + LINES_AFTER_GRID
    }
}

/// A row with nothing selected in it, of a cell a step.
fn row(label: &str, kind: LabelKind, steps: StepSpan<'_>, cells: Vec<String>) -> StepGridRow {
    StepGridRow {
        label: label.to_string(),
        label_kind: kind,
        cells,
        first: steps.first,
        selected: false,
        blocked: Vec::new(),
        hits: Vec::new(),
    }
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

    /// The widths of the voices' and the lanes' names, as wide as the widest within its limit, and of a hit's cell.
    fn kit_widths(&self) -> PatternGridWidths {
        let voices = self.voices();
        let names = voices.iter().map(|row| row.name.as_str());
        let names = names.chain(LANES.iter().map(|lane| lane.label()));
        PatternGridWidths {
            label: (names.map(cell_width).max().unwrap_or(0) + LABEL_MARGIN).min(MAX_LABEL_WIDTH),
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

    /// The drawing with its cursor's step and voice limited to the pattern's, scrolled to show both in a body of a size.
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

    /// A voice's row, its cells blank and each of its hits a bar in its cell.
    fn voice_row(&self, voice: &KitRow, pattern: &Pattern, steps: StepSpan<'_>) -> StepGridRow {
        let cells = vec![String::new(); steps.last - steps.first];
        let mut drawn = row(&voice.name, LabelKind::Plain, steps, cells);
        let hit_at =
            |step| Some((step, NoteSettings::from_hit(pattern.hits().at(voice.sound, step)?)));
        drawn.hits = (steps.first..steps.last).filter_map(hit_at).collect();
        drawn
    }

    /// The row of the voice the cursor is on, or whose lanes it is on.
    fn chosen_voice_row(
        &self,
        voice: &KitRow,
        pattern: &Pattern,
        steps: StepSpan<'_>,
    ) -> StepGridRow {
        let is_on_voice = matches!(self.cursor.kit, KitCursorRow::Voice(_));
        StepGridRow {
            label_kind: if is_on_voice { LabelKind::Cursor } else { LabelKind::Chosen },
            selected: is_on_voice,
            ..self.voice_row(voice, pattern, steps)
        }
    }

    fn lane_row(&self, lane: KitLane, hits: &[Option<KitHit>], steps: StepSpan<'_>) -> StepGridRow {
        let has_cursor = self.cursor.kit.lane() == Some(lane);
        let kind = if has_cursor { LabelKind::Cursor } else { LabelKind::Plain };
        let shown = &hits[steps.first..steps.last];
        let cell = |hit: &Option<KitHit>| {
            hit.map_or(marks::MSG_BLOCKED_CELL.to_string(), |hit| lane.cell(hit))
        };
        let blocked = (steps.first..).zip(shown).filter(|(_, hit)| hit.is_none());
        StepGridRow {
            blocked: blocked.map(|(step, _)| step).collect(),
            selected: has_cursor,
            ..row(lane.label(), kind, steps, shown.iter().map(cell).collect())
        }
    }

    /// The parts of the voices' grid, the voices on screen from the top.
    fn voice_parts(&self, pattern: &Pattern, view: KitView<'_>) -> Vec<StepGridPart> {
        let voices = self.voices();
        let chosen = self.cursor.kit.voice();
        let mut parts = StepGridPart::head();
        for line in self.voices_window(voices.len(), view.height).visible_items() {
            let place = voice_line(line, voices.len());
            let voice = &voices[place];
            let drawn = if place == chosen {
                self.chosen_voice_row(voice, pattern, view.steps)
            } else {
                self.voice_row(voice, pattern, view.steps)
            };
            parts.push(StepGridPart::Row(Box::new(drawn)));
        }
        parts.push(StepGridPart::Rule(RuledLineKind::Bottom));
        parts
    }

    /// The parts of the lanes' grid, of the hits of the voice the lanes show.
    fn lane_parts(&self, pattern: &Pattern, steps: StepSpan<'_>) -> Vec<StepGridPart> {
        let voices = self.voices();
        let sound = voices[self.lanes_voice.min(voices.len() - 1)].sound;
        let hits: Vec<Option<KitHit>> =
            (0..pattern.step_count() as usize).map(|step| pattern.hits().at(sound, step)).collect();
        StepGridPart::framed(LANES.map(|lane| self.lane_row(lane, &hits, steps)))
    }

    /// The kit's voices for their map, from the top, those with a hit marked.
    fn mapped_voices(&self, pattern: &Pattern, window: &ScrollingList) -> MappedRows {
        let voices = self.voices();
        let sounds = pattern.hits().sounds();
        let has_hit = |line: &usize| sounds.contains(&voices[voice_line(*line, voices.len())].sound);
        MappedRows {
            on_screen: window.visible_items(),
            count: voices.len(),
            with_notes: (0..voices.len()).filter(has_hit).collect(),
            octaves: Vec::new(),
        }
    }

    /// The line that describes the cursor's step on its voice, the velocity of the hit there with it.
    fn kit_description(&self, pattern: &Pattern) -> String {
        let voices = self.voices();
        let voice = &voices[self.cursor.kit.voice().min(voices.len() - 1)];
        let hit = pattern.hits().at(voice.sound, self.cursor.step);
        hit_description((&voice.name, hit.map(|hit| hit.velocity)), self.cursor.step)
    }

    /// The kit's grid under the line of its steps and voices on screen in a body of a size, over the line of the cursor's
    /// step and the lanes.
    pub fn kit_body(&self, pattern: &Pattern, size: Size) -> PageImage {
        let drawn = self.kit_drawn(pattern, size);
        let (mut voices_map, mut lanes_map) = (Map::default(), Map::default());
        let mut lines = vec![drawn.above.clone()];
        lines.extend(drawn.grid.draw(&mut voices_map));
        lines.extend(description_lines(&drawn.description, LINES_AFTER_GRID, size.width));
        lines.extend(drawn.lanes.draw(&mut lanes_map));
        let mut drawing = Drawing::from_lines(&lines);
        let lanes_top = drawn.lanes_top();
        drawn.grid.add_shapes(&mut drawing, DrawnKit::GRID_TOP);
        drawn.lanes.add_shapes(&mut drawing, lanes_top);
        let rows_top = (DrawnKit::GRID_TOP + drawn.grid.lines_over_rows()) as u32;
        let rows = self.mapped_voices(pattern, &drawn.voices);
        drawing.rows_map = Some(rows.map(&drawn.grid.columns(), rows_top, size.width));
        let map = match self.cursor.kit {
            KitCursorRow::Voice(_) => voices_map.below(DrawnKit::GRID_TOP),
            KitCursorRow::Lane { .. } => lanes_map.below(lanes_top),
        };
        PageImage { drawing, map }
    }

    /// The row of the kit's page and the step of the cell a window draws at a line and a column of its drawing, in the
    /// room it has: on a voice's cell its voice, on a lane's its lane of the voice the lanes show; none where no cell
    /// is drawn there.
    pub fn kit_view_on_cell(
        &self,
        pattern: &Pattern,
        size: Size,
        (line, column): (usize, usize),
    ) -> Option<(KitCursorRow, usize)> {
        let drawn = self.kit_drawn(pattern, size);
        let DrawnKit { grid, voices, lanes, .. } = &drawn;
        if let Some(lane_line) = line.checked_sub(drawn.lanes_top()) {
            let (lane, step) = lanes.cell_at(lane_line, column)?;
            let row = KitCursorRow::Lane { voice: self.lanes_voice, lane: *LANES.get(lane)? };
            return Some((row, step));
        }
        let (row, step) = grid.cell_at(line.checked_sub(DrawnKit::GRID_TOP)?, column)?;
        let first = voices.visible_items().start;
        Some((KitCursorRow::Voice(voice_line(first + row, voices.item_count)), step))
    }

    /// A kit's page as it is drawn in the room a window has.
    fn kit_drawn(&self, pattern: &Pattern, size: Size) -> DrawnKit {
        let widths = self.kit_widths();
        let count = pattern.step_count() as usize;
        let (first, last) = self.shown_steps(count, widths.steps_across(size.width));
        let beats = BeatSteps::of(pattern);
        let steps = StepSpan { first, last, beats: &beats };
        let height = size.height;
        let grid = |parts| StepGrid {
            parts,
            first,
            last,
            cursor_step: self.cursor.step,
            beats: beats.clone(),
            widths,
        };
        let voices = self.voices_window(self.voices().len(), height);
        let places = [steps_shown_text(count, first, last), voices_shown_text(&voices)];
        DrawnKit {
            above: places_line(&places, size.width),
            grid: grid(self.voice_parts(pattern, KitView { steps, height })),
            voices,
            description: self.kit_description(pattern),
            lanes: grid(self.lane_parts(pattern, steps)),
        }
    }
}
