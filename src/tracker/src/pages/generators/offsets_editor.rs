// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The offsets editor: an arpeggiator's
//! offsets in a row, each step's offset a bar rising or falling from the zero line, a blank step silent.

use llamatron_model::file::data::Data;
use llamatron_names::{fill, generator_names};
use llamatron_strings::generator_texts::arp;
use llamatron_strings::{labels, marks, messages, named};

use crate::document::history::Renames;
use crate::fields::settings_target::SettingsTarget;
use crate::keybindings::{Binding, KeyClass, OffsetsEditor as Keys};
use crate::page_core::app::App;
use crate::page_core::page::{Identity, Named};
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::pages::one_row_editor::{OneRow, RowWindow, StepKeyEntry};
use crate::screen::text::Text;
use crate::screen::themes::{self, Color};
use crate::widgets::controls::vertical_gauge::{self, Resolution};
use crate::widgets::grids::row_grid::{GridLine, HeadingStyle};
use crate::widgets::panels::frame::Edge;

const CELL_WIDTH: usize = 6;
const MOST: i64 = 24;
const MOST_STEPS: usize = 16;
const LINES_AROUND_GAUGE: usize = 7;
const MAX_GAUGE_LEVELS: usize = 7;

/// The offsets of an arpeggiator, a named one or one built into a track or a clip.
pub struct OffsetsEditor {
    pub generator_ref: GeneratorRef,
}

/// What an offset that moves its note nowhere is, as a new or a played-again step holds.
const NO_OFFSET: i64 = 0;

impl OffsetsEditor {
    /// Store the arp's offsets, or take them out of the file with None.
    fn store(&self, app: &mut App, offsets: Option<Vec<Option<i64>>>) {
        let value = offsets.map(|offsets| {
            Data::List(
                offsets
                    .iter()
                    .map(|offset| offset.map_or(Data::Null, Data::whole))
                    .collect(),
            )
        });
        self.generator_ref
            .write(app, generator_names::OFFSETS, value);
    }

    fn offsets(&self, app: &App) -> Vec<Option<i64>> {
        let written = self
            .generator_ref
            .stored_value(&app.document, generator_names::OFFSETS);
        let offsets = written.and_then(Data::as_list).unwrap_or(&[]);
        offsets.iter().map(Data::as_i64).collect()
    }
}

/// A step's offset as the gauge's number row shows it: signed, marked where it passes the gauge's top or bottom.
fn value_text(value: Option<i64>, levels: i64, cursor: bool) -> String {
    let text = match value {
        None => String::new(),
        Some(value) => {
            let mark = if value > levels {
                marks::MSG_OVER_THE_TOP_MARK
            } else if value < -levels {
                marks::MSG_UNDER_THE_BOTTOM_MARK
            } else {
                ""
            };
            named(
                if value > 0 {
                    marks::MSG_POSITIVE_VALUE
                } else {
                    marks::MSG_OTHER_VALUE
                },
                &[(fill::VALUE, value.into()), (fill::MARK, mark.into())],
            )
        }
    };
    if cursor {
        named(
            marks::MSG_CURSOR_VALUE_MARKS,
            &[(fill::TEXT, text.as_str().into())],
        )
    } else {
        text
    }
}

/// A level's cell of a step's offset, drawn by the vertical gauge, empty where the step has no offset.
fn gauge_cell(value: Option<i64>, level: i64) -> String {
    value.map_or(String::new(), |value| {
        vertical_gauge::gauge_cell(value, level, Resolution::Whole).to_string()
    })
}

impl Named for OffsetsEditor {
    fn name(&self) -> &'static str {
        "OffsetsEditor"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for OffsetsEditor {
    fn follow_renames(&mut self, renames: &Renames) {
        self.generator_ref.follow_renames(renames);
    }

    fn still_exists(&self, app: &App) -> bool {
        self.generator_ref.exists(&app.document)
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        self.generator_ref.crumbs(labels::Crumb::OFFSETS)
    }

    fn caption(&self, app: &App) -> Option<String> {
        let what = arp::MSG_CAPTION_WORD;
        Some(self.generator_ref.caption(app, what))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::GENERATORS)
    }
}

impl OneRow for OffsetsEditor {
    fn cell_width(&self) -> usize {
        CELL_WIDTH
    }

    fn most(&self) -> i64 {
        MOST
    }

    fn most_steps(&self) -> usize {
        MOST_STEPS
    }

    fn insert(&self) -> &'static Binding {
        &Keys::INSERT_STEP
    }

    fn remove(&self) -> &'static Binding {
        &Keys::REMOVE_STEP
    }

    fn values(&self, app: &App) -> Vec<Option<i64>> {
        self.offsets(app)
    }

    fn set_value(&mut self, app: &mut App, step: usize, value: Option<i64>) {
        let mut offsets = self.offsets(app);
        if step < offsets.len() {
            offsets[step] = value;
            self.store(app, Some(offsets));
        }
    }

    /// A new step plays its note unmoved.
    fn add_step(&mut self, app: &mut App, step: usize) {
        let mut offsets = self.offsets(app);
        offsets.insert(step.min(offsets.len()), Some(NO_OFFSET));
        self.store(app, Some(offsets));
    }

    /// The last step taken out leaves no offsets at all.
    fn remove_step_here(&mut self, app: &mut App, step: usize) {
        let mut offsets = self.offsets(app);
        if step < offsets.len() {
            offsets.remove(step);
        }
        let kept = (!offsets.is_empty()).then_some(offsets);
        self.store(app, kept);
    }

    fn lines(
        &self,
        app: &App,
        heading: &dyn Fn(String, HeadingStyle) -> GridLine,
        window: RowWindow,
    ) -> Vec<GridLine> {
        let RowWindow {
            first,
            last,
            height,
            step,
        } = window;
        let offsets = self.offsets(app);
        let levels =
            (height.saturating_sub(LINES_AROUND_GAUGE) / 2).clamp(1, MAX_GAUGE_LEVELS) as i64;
        let count = last - first;
        let step_text = |place: usize| {
            if place == step {
                named(
                    marks::MSG_CURSOR_STEP_MARKS,
                    &[(fill::TEXT, (place + 1).to_string().as_str().into())],
                )
            } else {
                (place + 1).to_string()
            }
        };
        let mut lines = vec![
            heading(messages::MSG_OFFSETS_NOTE.to_string(), HeadingStyle::Dim),
            GridLine::Drawn(Text::default()),
            GridLine::Rule {
                edge: Edge::Top,
                count,
            },
        ];
        lines.push(GridLine::Row {
            label: labels::MSG_STEP_ROW_LABEL.to_string(),
            cells: (first..last)
                .map(|place| (place, step_text(place)))
                .collect(),
            selected: Some(step),
            bold: true,
        });
        for level in (1..=levels).rev() {
            lines.push(GridLine::Row {
                label: String::new(),
                cells: (first..last)
                    .map(|place| (place, gauge_cell(offsets[place], level)))
                    .collect(),
                selected: None,
                bold: false,
            });
        }
        lines.push(GridLine::Rule {
            edge: Edge::Between,
            count,
        });
        for level in (-levels..=-1).rev() {
            lines.push(GridLine::Row {
                label: String::new(),
                cells: (first..last)
                    .map(|place| (place, gauge_cell(offsets[place], level)))
                    .collect(),
                selected: None,
                bold: false,
            });
        }
        lines.push(GridLine::Row {
            label: labels::MSG_OFFSET_ROW_LABEL.to_string(),
            cells: (first..last)
                .map(|place| (place, value_text(offsets[place], levels, place == step)))
                .collect(),
            selected: Some(step),
            bold: false,
        });
        lines.push(GridLine::Rule {
            edge: Edge::Bottom,
            count,
        });
        lines
    }

    fn key_entries(&self) -> &'static [StepKeyEntry<Self>] {
        OFFERS
    }
}

/// The offsets editor's own keys: a step with an offset is silenced, and a silent step plays again with none.
static OFFERS: &[StepKeyEntry<OffsetsEditor>] = &[
    StepKeyEntry {
        binding: &Keys::SILENT,
        when: OffsetsEditor::on_a_playing_step,
        action: |row, app, press| row.switch_silent(app, press.step),
    },
    StepKeyEntry {
        binding: &Keys::PLAY,
        when: |row, app, step| !row.on_a_playing_step(app, step),
        action: |row, app, press| row.switch_silent(app, press.step),
    },
];

impl OffsetsEditor {
    /// Whether the cursor's step plays, holding an offset.
    fn on_a_playing_step(&self, app: &App, step: usize) -> bool {
        self.offsets(app).get(step).copied().flatten().is_some()
    }

    /// A playing step silenced, or a silent step playing with no offset.
    fn switch_silent(&mut self, app: &mut App, step: usize) {
        let value = if self.on_a_playing_step(app, step) {
            None
        } else {
            Some(NO_OFFSET)
        };
        self.set_value(app, step, value);
    }
}
