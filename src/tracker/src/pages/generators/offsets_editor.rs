// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page that edits an arpeggiator's offsets. A step without an offset is silent.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::generators::arp;
use llamatron_model::objects::generators::arp::{MOST_OFFSET, MOST_OFFSET_STEPS, OFFSETS};
use llamatron_session::document::history::Renames;
use llamatron_session::drawing::frame::FrameEdge;
use llamatron_session::drawing::row_grid::{HeadingStyle, RowGridLine, VisibleRowSteps};
use llamatron_session::drawing::vertical_gauge::{self, Resolution};
use llamatron_strings::messages;

use crate::fields::settings_target::SettingsTarget;
use crate::keybindings::{Binding, KeyClass, OffsetsEditor as Keys};
use crate::page_core::page::{HasKeyClass, Identity};
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::pages::one_row_editor::{OneRow, StepKeyEntry};
use crate::prelude::*;
use crate::screen::themes::{self, Color};

const CELL_WIDTH: usize = 6;
const LINES_AROUND_GAUGE: usize = 7;
const MAX_GAUGE_LEVELS: usize = 7;

pub(crate) struct OffsetsEditor {
    pub(crate) generator_ref: GeneratorRef,
}

const NO_OFFSET: i64 = 0;

impl OffsetsEditor {
    fn store(&self, app: &mut App, offsets: Option<Vec<Option<i64>>>) {
        self.generator_ref.change(app, |settings| settings.set(&OFFSETS, offsets));
    }

    fn offsets(&self, app: &App) -> Vec<Option<i64>> {
        let settings = self.generator_ref.settings(&app.session.document);
        let offsets = settings.and_then(|settings| settings.own(&OFFSETS));
        offsets.unwrap_or_default()
    }
}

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
                if value > 0 { marks::MSG_POSITIVE_VALUE } else { marks::MSG_OTHER_VALUE },
                &[(fill::VALUE, value.into()), (fill::MARK, mark.into())],
            )
        }
    };
    if cursor {
        named(marks::MSG_CURSOR_VALUE_MARKS, &[(fill::TEXT, text.as_str().into())])
    } else {
        text
    }
}

fn gauge_cell(value: Option<i64>, level: i64) -> String {
    value.map_or(String::new(), |value| {
        vertical_gauge::gauge_cell(value, level, Resolution::Whole).to_string()
    })
}

impl HasKeyClass for OffsetsEditor {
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
        self.generator_ref.exists(&app.session.document)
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

    fn max_value(&self) -> i64 {
        MOST_OFFSET
    }

    fn max_steps(&self) -> usize {
        MOST_OFFSET_STEPS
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

    fn add_step(&mut self, app: &mut App, step: usize) {
        let mut offsets = self.offsets(app);
        offsets.insert(step.min(offsets.len()), Some(NO_OFFSET));
        self.store(app, Some(offsets));
    }

    fn remove_step(&mut self, app: &mut App, step: usize) {
        let mut offsets = self.offsets(app);
        if step < offsets.len() {
            offsets.remove(step);
        }
        let remaining = (!offsets.is_empty()).then_some(offsets);
        self.store(app, remaining);
    }

    fn lines(
        &self,
        app: &App,
        heading: &dyn Fn(String, HeadingStyle) -> RowGridLine,
        window: VisibleRowSteps,
    ) -> Vec<RowGridLine> {
        let VisibleRowSteps { first, last, height, step } = window;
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
            RowGridLine::Drawn(Text::default()),
            RowGridLine::Rule { edge: FrameEdge::Top, count },
        ];
        lines.push(RowGridLine::Row {
            label: labels::MSG_STEP_ROW_LABEL.to_string(),
            cells: (first..last).map(|place| (place, step_text(place))).collect(),
            selected: Some(step),
            bold: true,
        });
        for level in (1..=levels).rev() {
            lines.push(RowGridLine::Row {
                label: String::new(),
                cells: (first..last)
                    .map(|place| (place, gauge_cell(offsets[place], level)))
                    .collect(),
                selected: None,
                bold: false,
            });
        }
        lines.push(RowGridLine::Rule { edge: FrameEdge::Between, count });
        for level in (-levels..=-1).rev() {
            lines.push(RowGridLine::Row {
                label: String::new(),
                cells: (first..last)
                    .map(|place| (place, gauge_cell(offsets[place], level)))
                    .collect(),
                selected: None,
                bold: false,
            });
        }
        lines.push(RowGridLine::Row {
            label: labels::MSG_OFFSET_ROW_LABEL.to_string(),
            cells: (first..last)
                .map(|place| (place, value_text(offsets[place], levels, place == step)))
                .collect(),
            selected: Some(step),
            bold: false,
        });
        lines.push(RowGridLine::Rule { edge: FrameEdge::Bottom, count });
        lines
    }

    fn key_entries(&self) -> &'static [StepKeyEntry<Self>] {
        KEY_ENTRIES
    }
}

static KEY_ENTRIES: &[StepKeyEntry<OffsetsEditor>] = &[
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
    fn on_a_playing_step(&self, app: &App, step: usize) -> bool {
        self.offsets(app).get(step).copied().flatten().is_some()
    }

    fn switch_silent(&mut self, app: &mut App, step: usize) {
        let value = if self.on_a_playing_step(app, step) { None } else { Some(NO_OFFSET) };
        self.set_value(app, step, value);
    }
}
