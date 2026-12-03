// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A generator's row of steps, each on or off, such as the steps a Timing
//! rushes.

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::limits::{MAX_STEP_ROW, MIN_STEP_ROW};
use llamatron_strings::{labels, marks};

use crate::document::history::Renames;
use crate::fields::settings_target::SettingsTarget;
use crate::keybindings::{Binding, KeyClass, StepRowEditor as Keys};
use crate::page_core::app::App;
use crate::page_core::page::{Identity, Named};
use crate::pages::generators::generator_editor::caption_word;
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::pages::one_row_editor::{on_every_step, OneRow, RowWindow, StepKeyEntry};
use crate::screen::text::Text;
use crate::screen::themes::{self, Color};
use crate::widgets::grids::pattern_grid::CELL_WIDTH;
use crate::widgets::grids::row_grid::{GridLine, HeadingStyle};
use crate::widgets::panels::frame::Edge;

/// The row a generator holds where its file leaves it out.
const UNLIT_STEPS: usize = 4;

pub struct StepRowEditor {
    /// The generator's kind, and where it lives.
    pub kind: &'static str,
    pub generator_ref: GeneratorRef,
    /// The setting that holds the row, the row's name and what the row does.
    pub setting: &'static str,
    pub row_name: &'static str,
    pub note: &'static str,
}

impl StepRowEditor {
    fn steps(&self, app: &App) -> Vec<bool> {
        let written = self.generator_ref.stored_value(&app.document, self.setting);
        match written.and_then(Data::as_list) {
            Some(steps) => steps.iter().map(Data::is_true).collect(),
            None => vec![false; UNLIT_STEPS],
        }
    }

    fn store(&self, app: &mut App, steps: Vec<bool>) {
        let row = Data::List(steps.into_iter().map(Data::Bool).collect());
        self.generator_ref.write(app, self.setting, Some(row));
    }
}

impl Named for StepRowEditor {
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
        self.generator_ref.exists(&app.document)
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        self.generator_ref.crumbs(labels::Crumb::STEPS)
    }

    fn caption(&self, app: &App) -> Option<String> {
        Some(self.generator_ref.caption(app, caption_word(self.kind)))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::GENERATORS)
    }
}

impl OneRow for StepRowEditor {
    fn cell_width(&self) -> usize {
        CELL_WIDTH
    }

    fn most(&self) -> i64 {
        1
    }

    fn most_steps(&self) -> usize {
        MAX_STEP_ROW as usize
    }

    fn fewest_steps(&self) -> usize {
        MIN_STEP_ROW as usize
    }

    fn insert(&self) -> &'static Binding {
        &Keys::INSERT_STEP
    }

    fn remove(&self) -> &'static Binding {
        &Keys::REMOVE_STEP
    }

    fn steps_values(&self) -> bool {
        false
    }

    fn move_binding(&self) -> &'static Binding {
        &Keys::MOVE
    }

    fn values(&self, app: &App) -> Vec<Option<i64>> {
        self.steps(app)
            .into_iter()
            .map(|on| Some(on as i64))
            .collect()
    }

    fn lines(
        &self,
        app: &App,
        heading: &dyn Fn(String, HeadingStyle) -> GridLine,
        window: RowWindow,
    ) -> Vec<GridLine> {
        let RowWindow {
            first, last, step, ..
        } = window;
        let steps = self.steps(app);
        let count = last - first;
        vec![
            heading(self.note.to_string(), HeadingStyle::Dim),
            GridLine::Drawn(Text::default()),
            GridLine::Rule {
                edge: Edge::Top,
                count,
            },
            GridLine::Row {
                label: labels::MSG_STEP_NUMBER_ROW_LABEL.to_string(),
                cells: (first..last)
                    .map(|place| (place, (place + 1).to_string()))
                    .collect(),
                selected: Some(step),
                bold: true,
            },
            GridLine::Rule {
                edge: Edge::Between,
                count,
            },
            GridLine::Row {
                label: self.row_name.to_string(),
                cells: (first..last)
                    .map(|place| {
                        (
                            place,
                            if steps[place] {
                                marks::MSG_TOGGLE_ON
                            } else {
                                marks::MSG_TOGGLE_OFF
                            }
                            .to_string(),
                        )
                    })
                    .collect(),
                selected: Some(step),
                bold: false,
            },
            GridLine::Rule {
                edge: Edge::Bottom,
                count,
            },
        ]
    }

    fn key_entries(&self) -> &'static [StepKeyEntry<Self>] {
        OFFERS
    }

    fn add_step(&mut self, app: &mut App, step: usize) {
        let mut steps = self.steps(app);
        let off = false;
        steps.insert(step, off);
        self.store(app, steps);
    }

    fn remove_step_here(&mut self, app: &mut App, step: usize) {
        let mut steps = self.steps(app);
        steps.remove(step);
        self.store(app, steps);
    }
}

/// The step row editor's own key: Space switches the cursor's step on or off.
static OFFERS: &[StepKeyEntry<StepRowEditor>] = &[StepKeyEntry {
    binding: &Keys::TOGGLE,
    when: on_every_step,
    action: |row, app, press| row.switch(app, press.step),
}];

impl StepRowEditor {
    /// Space: the step switched on or off.
    fn switch(&mut self, app: &mut App, step: usize) {
        let mut steps = self.steps(app);
        steps[step] = !steps[step];
        self.store(app, steps);
    }
}
