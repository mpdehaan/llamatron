// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a pattern's page draws by the pattern's kind: the rows of its grid, and the rows of the box under it.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::pattern::kit_grid::KitGrid;
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::objects::track_type::{TrackType, TRACK_TYPE};
use llamatron_model::pages::pattern_rows::PatternRows;

use crate::pattern::kit::{label_width, KitLanes};
use crate::pattern::note_rows::NoteRows;
use crate::pattern::step_box::{BoxRows, SectionRows};
use crate::pattern::PatternDrawing;
use crate::text::cell_width;
use crate::LABEL_GAP;

pub(super) struct PatternParts<'a> {
    pub(super) rows: Box<dyn NoteRows + 'a>,
    /// The row whose notes the box under the grid shows; none where it shows those of every row.
    pub(super) chosen_row: Option<i64>,
    /// None where no box is open.
    pub(super) box_rows: Option<Box<dyn BoxRows + 'a>>,
    pub(super) label_width: usize,
}

/// The width of the labels of the roll and of the rows of every box that opens under it, the gap after them counted, so
/// that the steps of both are in line and opening a box moves none.
fn roll_label_width(settings: &PatternRows<'_>, roll: &Roll<'_>) -> usize {
    let sections = settings.boxed_sections();
    let lines = sections.into_iter().flat_map(|section| settings.box_lines(section));
    let widest_setting = lines.map(|line| cell_width(&settings.line_label(line))).max();
    let pitches = roll.widest_row_labels();
    let widest_pitch = pitches.iter().map(|label| cell_width(label)).max();
    widest_setting.max(widest_pitch).unwrap_or(0) + LABEL_GAP
}

impl<'a> PatternDrawing<'a> {
    pub(super) fn parts(&self) -> PatternParts<'a> {
        let settings = self.settings();
        match settings.pattern().get(&TRACK_TYPE) {
            TrackType::Kit => self.kit_parts(),
            TrackType::Normal | TrackType::Drum => self.roll_parts(settings),
        }
    }

    fn roll_parts(&self, settings: PatternRows<'a>) -> PatternParts<'a> {
        let roll = Roll::of(self.scope, self.name).over(self.backdrop);
        let label_width = roll_label_width(&settings, &roll);
        let box_rows = self.open_box.map(|section| -> Box<dyn BoxRows + 'a> {
            let lines = settings.box_lines(section);
            Box::new(SectionRows { settings, lines })
        });
        PatternParts {
            rows: Box::new(roll.with_fixed_rows(self.fixed_rows)),
            chosen_row: None,
            box_rows,
            label_width,
        }
    }

    fn kit_parts(&self) -> PatternParts<'a> {
        let kit = KitGrid::of(self.scope, self.name, self.fixed_rows);
        let chosen_row = kit.nearest_row(self.lanes_voice as i64);
        PatternParts {
            chosen_row: Some(chosen_row),
            box_rows: Some(Box::new(KitLanes::new(&kit, chosen_row))),
            label_width: label_width(&kit),
            rows: Box::new(kit),
        }
    }
}
