// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page that edits a Timing part's row of steps, each on or off.

use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::timing;
use llamatron_model::objects::generators::timing::{
    part_steps, set_part_steps, TimingPart, MAX_STEP_ROW, MIN_STEP_ROW,
};
use llamatron_session::document::history::Renames;
use llamatron_session::drawing::frame::FrameEdge;
use llamatron_session::drawing::pattern_grid::CELL_WIDTH;
use llamatron_session::drawing::row_grid::{HeadingStyle, RowGridLine, VisibleRowSteps};

use crate::fields::settings_target::SettingsTarget;
use crate::keybindings::{Binding, KeyClass, StepRowEditor as Keys};
use crate::page_core::page::{HasKeyClass, Identity};
use crate::pages::generators::generator_editor::caption_word;
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::pages::one_row_editor::{on_every_step, OneRow, StepKeyEntry};
use crate::prelude::*;
use crate::screen::themes::{self, Color};

const DEFAULT_STEP_COUNT: usize = 4;

pub(crate) struct StepRowEditor {
    pub(crate) generator_ref: GeneratorRef,
    pub(crate) part: TimingPart,
}

/// The name a part's row shows by, and the note above it saying what a lit step does.
fn row_texts(part: TimingPart) -> (&'static str, &'static str) {
    match part {
        TimingPart::Rush => (
            timing::MSG_RUSH_ROW_NAME,
            timing::MSG_A_NOTE_STARTING_ON_A_STEP_THAT_IS_ON_PLAYS_EARLY_NOTE,
        ),
        TimingPart::Drag => (
            timing::MSG_DRAG_ROW_NAME,
            timing::MSG_A_NOTE_STARTING_ON_A_STEP_THAT_IS_ON_PLAYS_LATE_NOTE,
        ),
        TimingPart::Shorten => (
            timing::MSG_SHORTEN_ROW_NAME,
            timing::MSG_A_NOTE_STARTING_ON_A_STEP_THAT_IS_ON_PLAYS_SHORT_NOTE,
        ),
        TimingPart::Glide => (
            timing::MSG_GLIDE_ROW_NAME,
            timing::MSG_A_NOTE_STARTING_ON_A_STEP_THAT_IS_ON_GLIDES_INTO_THE_NEXT_NOTE_NOTE,
        ),
    }
}

impl StepRowEditor {
    fn steps(&self, app: &App) -> Vec<bool> {
        let settings = self.generator_ref.settings(&app.session.document);
        let written = settings.and_then(|settings| part_steps(&settings, self.part));
        written.unwrap_or_else(|| vec![false; DEFAULT_STEP_COUNT])
    }

    fn store(&self, app: &mut App, steps: Vec<bool>) {
        let part = self.part;
        self.generator_ref.change(app, |settings| set_part_steps(settings, part, Some(steps)));
    }
}

impl HasKeyClass for StepRowEditor {
    fn name(&self) -> &'static str {
        "StepRowEditor"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for StepRowEditor {
    fn follow_renames(&mut self, renames: &Renames) {
        self.generator_ref.follow_renames(renames);
    }

    fn still_exists(&self, app: &App) -> bool {
        self.generator_ref.exists(&app.session.document)
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        self.generator_ref.crumbs(labels::Crumb::STEPS)
    }

    fn caption(&self, app: &App) -> Option<String> {
        Some(self.generator_ref.caption(app, caption_word(generators::TIMING)))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::GENERATORS)
    }
}

impl OneRow for StepRowEditor {
    fn cell_width(&self) -> usize {
        CELL_WIDTH
    }

    fn max_value(&self) -> i64 {
        1
    }

    fn max_steps(&self) -> usize {
        MAX_STEP_ROW as usize
    }

    fn min_steps(&self) -> usize {
        MIN_STEP_ROW as usize
    }

    fn insert(&self) -> &'static Binding {
        &Keys::INSERT_STEP
    }

    fn remove(&self) -> &'static Binding {
        &Keys::REMOVE_STEP
    }

    fn edits_numbers(&self) -> bool {
        false
    }

    fn move_binding(&self) -> &'static Binding {
        &Keys::MOVE
    }

    fn values(&self, app: &App) -> Vec<Option<i64>> {
        self.steps(app).into_iter().map(|on| Some(on as i64)).collect()
    }

    fn lines(
        &self,
        app: &App,
        heading: &dyn Fn(String, HeadingStyle) -> RowGridLine,
        window: VisibleRowSteps,
    ) -> Vec<RowGridLine> {
        let VisibleRowSteps { first, last, step, .. } = window;
        let steps = self.steps(app);
        let count = last - first;
        let (row_name, note) = row_texts(self.part);
        vec![
            heading(note.to_string(), HeadingStyle::Dim),
            RowGridLine::Drawn(Text::default()),
            RowGridLine::Rule { edge: FrameEdge::Top, count },
            RowGridLine::Row {
                label: labels::MSG_STEP_NUMBER_ROW_LABEL.to_string(),
                cells: (first..last).map(|place| (place, (place + 1).to_string())).collect(),
                selected: Some(step),
                bold: true,
            },
            RowGridLine::Rule { edge: FrameEdge::Between, count },
            RowGridLine::Row {
                label: row_name.to_string(),
                cells: (first..last)
                    .map(|place| {
                        (
                            place,
                            if steps[place] { marks::MSG_TOGGLE_ON } else { marks::MSG_TOGGLE_OFF }
                                .to_string(),
                        )
                    })
                    .collect(),
                selected: Some(step),
                bold: false,
            },
            RowGridLine::Rule { edge: FrameEdge::Bottom, count },
        ]
    }

    fn key_entries(&self) -> &'static [StepKeyEntry<Self>] {
        KEY_ENTRIES
    }

    fn add_step(&mut self, app: &mut App, step: usize) {
        let mut steps = self.steps(app);
        let off = false;
        steps.insert(step, off);
        self.store(app, steps);
    }

    fn remove_step(&mut self, app: &mut App, step: usize) {
        let mut steps = self.steps(app);
        steps.remove(step);
        self.store(app, steps);
    }
}

static KEY_ENTRIES: &[StepKeyEntry<StepRowEditor>] = &[StepKeyEntry {
    binding: &Keys::TOGGLE,
    when: on_every_step,
    action: |row, app, press| row.switch(app, press.step),
}];

impl StepRowEditor {
    fn switch(&mut self, app: &mut App, step: usize) {
        let mut steps = self.steps(app);
        steps[step] = !steps[step];
        self.store(app, steps);
    }
}
