// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lanes under a kit's grid, a row a value of the hits of one drum.

use llamatron_model::objects::pattern::kit_grid::KitGrid;
use llamatron_model::objects::pattern::kit_hits::KitHit;
use llamatron_model::objects::pattern::kit_lanes::{KitLane, LANES};
use llamatron_model::pages::pattern_cursor::PatternCursor;
use llamatron_strings::marks;

use crate::pattern::step_box::BoxRows;
use crate::pattern_grid::{LabelKind, StepGridRow, StepSpan};
use crate::step_grid::StepGridPart;
use crate::text::cell_width;

/// The widest column of names that leaves sixteen steps on a screen of 80 columns.
const MAX_LABEL_WIDTH: usize = 14;
const LABEL_MARGIN: usize = 2;

/// The width of the names of a kit's drums and lanes.
pub(super) fn label_width(kit: &KitGrid<'_>) -> usize {
    let names = kit.drums().iter().map(|drum| drum.name.as_str());
    let names = names.chain(LANES.iter().map(|lane| lane.label()));
    (names.map(cell_width).max().unwrap_or(0) + LABEL_MARGIN).min(MAX_LABEL_WIDTH)
}

/// The hits of one drum, a place a step.
pub(super) struct KitLanes {
    hits: Vec<Option<KitHit>>,
}

impl KitLanes {
    pub(super) fn new(kit: &KitGrid<'_>, row: i64) -> KitLanes {
        let steps = 0..kit.pattern.step_count() as usize;
        KitLanes { hits: steps.map(|step| kit.hit(row, step)).collect() }
    }

    fn cell(&self, lane: KitLane, step: usize) -> String {
        self.hits[step].map_or(marks::MSG_BLOCKED_CELL.to_string(), |hit| lane.cell(hit))
    }
}

impl BoxRows for KitLanes {
    fn count(&self) -> usize {
        LANES.len()
    }

    fn cursor_row(&self, cursor: &PatternCursor) -> usize {
        cursor.kit.lane().map_or(0, KitLane::index)
    }

    fn part(&self, place: usize, steps: StepSpan<'_>, selected: bool) -> StepGridPart {
        let on_screen = steps.first..steps.last;
        let row = StepGridRow {
            label: LANES[place].label().to_string(),
            label_kind: LabelKind::Plain,
            cells: on_screen.clone().map(|step| self.cell(LANES[place], step)).collect(),
            first: steps.first,
            selected,
            blocked: on_screen.filter(|step| self.hits[*step].is_none()).collect(),
        };
        row.into()
    }
}
