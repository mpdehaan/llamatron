// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page that shows a groove's cells, and edits them unless it is a factory groove.

use llamatron_core::data::Data;
use llamatron_engine::groove::FACTORY_GROOVES;
use llamatron_model::file::constants::file_format;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::choices::set_section::SetSection;
use llamatron_model::objects::named::Groove;
use llamatron_model::objects::named_choice::NamedChoice;
use llamatron_model::schema::tables::defaults::DEFAULT_GROOVE_CELL_LENGTH;
use llamatron_model::schema::tables::limits::{
    MAX_GROOVE_AMOUNT, MAX_GROOVE_CELLS, MIN_GROOVE_CELLS,
};
use llamatron_strings::messages;

use crate::dialogs::rename::ask_rename;
use crate::document::history::Renames;
use crate::document::named::is_factory_groove;
use crate::keybindings::{Binding, GrooveEditor as Keys, KeyClass};
use crate::page_core::page::{
    editing_caption, follow_name, item_crumb, named_exists, HasKeyClass, Identity,
};
use crate::pages::one_row_editor::{on_every_step, OneRow, StepKeyEntry, VisibleRowSteps};
use crate::prelude::*;
use crate::screen::drawing::Styles;
use crate::screen::themes::{self, Color};
use crate::widgets::grids::pattern_grid::CELL_WIDTH;
use crate::widgets::grids::row_grid::{HeadingStyle, RowGridLine};
use crate::widgets::panels::frame::FrameEdge;

const CELL_LENGTH_CHOICES: [&str; 4] = ["1/32", "1/16", "1/8", "1/4"];

pub fn groove_of(app: &App, name: &str) -> (Vec<Option<i64>>, String) {
    if let Some((_, cells, (numerator, denominator))) =
        FACTORY_GROOVES.iter().find(|(found, _, _)| *found == name)
    {
        return (
            cells.iter().map(|cell| Some(*cell)).collect(),
            format!("{numerator}/{denominator}"),
        );
    }
    let Some(groove) = app.document.setlist().groove(name) else {
        return (Vec::new(), DEFAULT_GROOVE_CELL_LENGTH.to_string());
    };
    let cells = groove.cells().as_list().unwrap_or(&[]).iter().map(|cell| cell.as_i64()).collect();
    let length = match groove.cell_length() {
        Some(Data::Text(text)) => text.clone(),
        Some(Data::Whole(whole)) => whole.to_string(),
        _ => DEFAULT_GROOVE_CELL_LENGTH.to_string(),
    };
    (cells, length)
}

pub struct GrooveEditor {
    pub name: String,
}

impl GrooveEditor {
    fn store_cells(&self, app: &mut App, cells: &[Option<i64>]) {
        let name = self.name.clone();
        app.document.change_set(|setlist| {
            let Some(groove) = setlist.groove_mut(&name) else {
                return;
            };
            let mut data = groove.to_data();
            if let Data::Map(pairs) = &mut data {
                let cells =
                    Data::List(cells.iter().map(|cell| Data::whole(cell.unwrap_or(0))).collect());
                match pairs
                    .iter_mut()
                    .find(|(key, _)| key.as_str() == Some(file_format::GrooveWords::CELLS))
                {
                    Some(pair) => pair.1 = cells,
                    None => pairs.insert(0, (Data::text(file_format::GrooveWords::CELLS), cells)),
                }
            }
            if let Ok(changed) = Groove::from_data(&data) {
                *groove = changed;
            }
        });
    }

    fn next_cell_length(&self, app: &mut App) {
        let (_, current) = groove_of(app, &self.name);
        let place = CELL_LENGTH_CHOICES.iter().position(|choice| *choice == current);
        let following = match place {
            Some(place) if place + 1 < CELL_LENGTH_CHOICES.len() => CELL_LENGTH_CHOICES[place + 1],
            _ => CELL_LENGTH_CHOICES[0],
        };
        let name = self.name.clone();
        app.document.change_set(|setlist| {
            if let Some(groove) = setlist.groove_mut(&name) {
                groove.set_cell_length(following);
            }
        });
    }
}

impl HasKeyClass for GrooveEditor {
    fn name(&self) -> &'static str {
        "GrooveEditor"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for GrooveEditor {
    fn follow_renames(&mut self, renames: &Renames) {
        let section = SetSectionWords::GROOVES;
        follow_name(&mut self.name, section, renames);
    }

    fn still_exists(&self, app: &App) -> bool {
        named_exists(app, SetSectionWords::GROOVES, &self.name)
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![labels::Crumb::GROOVES.to_string(), item_crumb(self.name.as_str())]
    }

    fn caption(&self, _app: &App) -> Option<String> {
        let what = SetSection::Grooves.shown_name().to_uppercase();
        Some(editing_caption(&what, self.name.as_str()))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::GROOVES)
    }
}

impl OneRow for GrooveEditor {
    fn cell_width(&self) -> usize {
        CELL_WIDTH
    }

    fn max_value(&self) -> i64 {
        MAX_GROOVE_AMOUNT
    }

    fn max_steps(&self) -> usize {
        MAX_GROOVE_CELLS as usize
    }

    fn min_steps(&self) -> usize {
        MIN_GROOVE_CELLS as usize
    }

    fn insert(&self) -> &'static Binding {
        &Keys::INSERT_CELL
    }

    fn remove(&self) -> &'static Binding {
        &Keys::REMOVE_CELL
    }

    fn steps_text(&self) -> &'static str {
        marks::MSG_CELLS_SHOWN
    }

    fn values(&self, app: &App) -> Vec<Option<i64>> {
        groove_of(app, &self.name).0
    }

    fn can_edit(&self, _app: &App) -> bool {
        !is_factory_groove(&self.name)
    }

    fn set_value(&mut self, app: &mut App, step: usize, value: Option<i64>) {
        let (mut cells, _) = groove_of(app, &self.name);
        if step < cells.len() {
            cells[step] = Some(value.unwrap_or(0).clamp(-MAX_GROOVE_AMOUNT, MAX_GROOVE_AMOUNT));
            self.store_cells(app, &cells);
        }
    }

    fn add_step(&mut self, app: &mut App, step: usize) {
        let (mut cells, _) = groove_of(app, &self.name);
        if cells.len() >= MAX_GROOVE_CELLS as usize {
            return;
        }
        cells.insert(step.min(cells.len()), Some(0));
        self.store_cells(app, &cells);
    }

    fn remove_step(&mut self, app: &mut App, step: usize) {
        let (mut cells, _) = groove_of(app, &self.name);
        if cells.len() <= MIN_GROOVE_CELLS as usize || step >= cells.len() {
            return;
        }
        cells.remove(step);
        self.store_cells(app, &cells);
    }

    fn lines(
        &self,
        app: &App,
        heading: &dyn Fn(String, HeadingStyle) -> RowGridLine,
        window: VisibleRowSteps,
    ) -> Vec<RowGridLine> {
        let VisibleRowSteps { first, last, step, .. } = window;
        let (cells, length) = groove_of(app, &self.name);
        let title = named(
            marks::MSG_GROOVE_NAME_SHOWN,
            &[
                (fill::LABEL, labels::MSG_NAME_LABEL.into()),
                (fill::NAME, self.name.as_str().into()),
            ],
        );
        let mut lines = vec![
            heading(title, HeadingStyle::Bold),
            RowGridLine::Drawn(Text::styled(
                &named(messages::MSG_GROOVE_NOTE, &[(fill::LENGTH, length.as_str().into())]),
                Styles::DIM,
            )),
            RowGridLine::Drawn(Text::styled(messages::MSG_GROOVE_REPEATS_NOTE, Styles::DIM)),
        ];
        if is_factory_groove(&self.name) {
            lines.push(RowGridLine::Drawn(Text::styled(
                messages::MSG_FACTORY_GROOVE_NOTE,
                Styles::DIM,
            )));
        }
        let count = last - first;
        lines.push(RowGridLine::Drawn(Text::default()));
        lines.push(RowGridLine::Rule { edge: FrameEdge::Top, count });
        lines.push(RowGridLine::Row {
            label: labels::MSG_CELL_ROW_LABEL.to_string(),
            cells: (first..last).map(|place| (place, (place + 1).to_string())).collect(),
            selected: None,
            bold: true,
        });
        let amounts = (first..last)
            .map(|place| (place, cells[place].map_or("None".to_string(), |cell| cell.to_string())))
            .collect();
        lines.push(RowGridLine::Row {
            label: labels::MSG_AMOUNT_ROW_LABEL.to_string(),
            cells: amounts,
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

static KEY_ENTRIES: &[StepKeyEntry<GrooveEditor>] = &[
    StepKeyEntry {
        binding: &Keys::CELL_LENGTH,
        when: on_every_step,
        action: |row, app, _| row.next_cell_length(app),
    },
    StepKeyEntry {
        binding: &Keys::RENAME,
        when: on_every_step,
        action: |row, app, _| row.rename(app),
    },
];

impl GrooveEditor {
    fn rename(&self, app: &mut App) {
        let prompt = messages::MSG_RENAME_GROOVE_PROMPT;
        ask_rename(app, SetSectionWords::GROOVES, &self.name, prompt);
    }
}
