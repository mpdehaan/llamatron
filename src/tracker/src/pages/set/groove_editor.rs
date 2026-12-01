// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The groove editor: one groove's cells in a row, each a percentage of its cell
//! late or early, which can be edited unless the groove is a factory one, which can only be looked at.

use llamatron_engine::groove::FACTORY_GROOVES;
use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::defaults::DEFAULT_GROOVE_CELL_LENGTH;
use llamatron_model::schema::tables::file_format::Section;
use llamatron_model::schema::tables::limits::{
    MAX_GROOVE_AMOUNT, MAX_GROOVE_CELLS, MIN_GROOVE_CELLS,
};
use llamatron_names::{file_format, fill};
use llamatron_strings::{labels, marks, messages, named};

use crate::dialogs::rename::ask_rename;
use crate::keybindings::{Binding, GrooveEditor as Keys, KeyClass};
use crate::pages::one_row_editor::{on_every_step, OneRow, RowWindow, StepOffer};
use crate::pages::pattern::pattern_grid::CELL_WIDTH;
use crate::pages::set::grooves_page::is_factory;
use crate::settings::named_in;
use crate::ui::app::App;
use crate::ui::drawing::Style;
use crate::ui::page::{Identity, Named};
use crate::ui::text::Text;
use crate::ui::themes::{self, Color};
use crate::widgets::grids::row_grid::{GridLine, HeadingLook};
use crate::widgets::panels::frame::Edge;

/// How long a groove's cell can be, in the order S steps through them.
const CELL_LENGTH_CHOICES: [&str; 4] = ["1/32", "1/16", "1/8", "1/4"];

/// A groove's cells and its cell length as the file writes it, a factory one's or the set's own.
pub fn groove_of(app: &App, name: &str) -> (Vec<Option<i64>>, String) {
    if let Some((_, cells, (numerator, denominator))) =
        FACTORY_GROOVES.iter().find(|(found, _, _)| *found == name)
    {
        return (
            cells.iter().map(|cell| Some(*cell)).collect(),
            format!("{numerator}/{denominator}"),
        );
    }
    let Some(groove) = app.document.get_setlist().get_groove(name) else {
        return (Vec::new(), DEFAULT_GROOVE_CELL_LENGTH.to_string());
    };
    let cells = groove
        .get_cells()
        .as_list()
        .unwrap_or(&[])
        .iter()
        .map(|cell| cell.as_i64())
        .collect();
    let length = match groove.get_cell_length() {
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
    /// Store the groove's cells, keeping its cell length.
    fn store_cells(&self, app: &mut App, cells: &[Option<i64>]) {
        let name = self.name.clone();
        app.document.change_set(|setlist| {
            let Some(groove) = setlist.get_groove_mut(&name) else {
                return;
            };
            let mut data = groove.to_data();
            if let Data::Map(pairs) = &mut data {
                let cells = Data::List(
                    cells
                        .iter()
                        .map(|cell| Data::whole(cell.unwrap_or(0)))
                        .collect(),
                );
                match pairs
                    .iter_mut()
                    .find(|(key, _)| key.as_str() == Some(file_format::GrooveSetting::CELLS))
                {
                    Some(pair) => pair.1 = cells,
                    None => pairs.insert(0, (Data::text(file_format::GrooveSetting::CELLS), cells)),
                }
            }
            if let Ok(changed) = llamatron_model::objects::named::Groove::from_data(&data) {
                *groove = changed;
            }
        });
    }

    /// `S`: the groove's cell length stepped to the next choice, the last going round to the first.
    fn next_cell_length(&self, app: &mut App) {
        let (_, current) = groove_of(app, &self.name);
        let place = CELL_LENGTH_CHOICES
            .iter()
            .position(|choice| *choice == current);
        let following = match place {
            Some(place) if place + 1 < CELL_LENGTH_CHOICES.len() => CELL_LENGTH_CHOICES[place + 1],
            _ => CELL_LENGTH_CHOICES[0],
        };
        let name = self.name.clone();
        app.document.change_set(|setlist| {
            if let Some(groove) = setlist.get_groove_mut(&name) {
                groove.set_cell_length(following);
            }
        });
    }
}

impl Named for GrooveEditor {
    fn name(&self) -> &'static str {
        "GrooveEditor"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for GrooveEditor {
    fn follow_renames(&mut self, renames: &crate::history::Renames) {
        let section = Section::GROOVES;
        crate::ui::page::follow_name(&mut self.name, section, renames);
    }

    fn still_exists(&self, app: &App) -> bool {
        crate::ui::page::named_exists(app, Section::GROOVES, &self.name)
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![
            labels::Crumb::GROOVES.to_string(),
            named(
                labels::MSG_ITEM_CRUMB,
                &[(fill::NAME, self.name.as_str().into())],
            ),
        ]
    }

    fn caption(&self, _app: &App) -> Option<String> {
        let what = named_in(labels::MSG_CAPTION_WORDS, Section::GROOVES).to_uppercase();
        Some(named(
            labels::MSG_EDITING_CAPTION,
            &[
                (fill::WHAT, what.as_str().into()),
                (fill::NAME, self.name.as_str().into()),
            ],
        ))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::GROOVES)
    }
}

impl OneRow for GrooveEditor {
    fn cell_width(&self) -> usize {
        CELL_WIDTH
    }

    fn most(&self) -> i64 {
        MAX_GROOVE_AMOUNT
    }

    fn most_steps(&self) -> usize {
        MAX_GROOVE_CELLS as usize
    }

    fn fewest_steps(&self) -> usize {
        MIN_GROOVE_CELLS as usize
    }

    fn insert(&self) -> &'static Binding {
        &Keys::INSERT_CELL
    }

    fn remove(&self) -> &'static Binding {
        &Keys::REMOVE_CELL
    }

    fn steps_shown(&self) -> &'static str {
        marks::MSG_CELLS_SHOWN
    }

    fn values(&self, app: &App) -> Vec<Option<i64>> {
        groove_of(app, &self.name).0
    }

    fn can_edit(&self, _app: &App) -> bool {
        !is_factory(&self.name)
    }

    fn set_value(&mut self, app: &mut App, step: usize, value: Option<i64>) {
        let (mut cells, _) = groove_of(app, &self.name);
        if step < cells.len() {
            cells[step] = Some(
                value
                    .unwrap_or(0)
                    .clamp(-MAX_GROOVE_AMOUNT, MAX_GROOVE_AMOUNT),
            );
            self.store_cells(app, &cells);
        }
    }

    /// A new cell is straight, and a groove keeps within its fewest and most cells.
    fn add_step(&mut self, app: &mut App, step: usize) {
        let (mut cells, _) = groove_of(app, &self.name);
        if cells.len() >= MAX_GROOVE_CELLS as usize {
            return;
        }
        cells.insert(step.min(cells.len()), Some(0));
        self.store_cells(app, &cells);
    }

    fn remove_step_here(&mut self, app: &mut App, step: usize) {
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
        heading: &dyn Fn(String, HeadingLook) -> GridLine,
        window: RowWindow,
    ) -> Vec<GridLine> {
        let RowWindow {
            first, last, step, ..
        } = window;
        let (cells, length) = groove_of(app, &self.name);
        let title = named(
            marks::MSG_GROOVE_NAME_SHOWN,
            &[
                (fill::LABEL, labels::MSG_NAME_LABEL.into()),
                (fill::NAME, self.name.as_str().into()),
            ],
        );
        let mut lines = vec![
            heading(title, HeadingLook::Bold),
            GridLine::Drawn(Text::styled(
                &named(
                    messages::MSG_GROOVE_NOTE,
                    &[(fill::LENGTH, length.as_str().into())],
                ),
                Style::DIM,
            )),
            GridLine::Drawn(Text::styled(messages::MSG_GROOVE_REPEATS_NOTE, Style::DIM)),
        ];
        if is_factory(&self.name) {
            lines.push(GridLine::Drawn(Text::styled(
                messages::MSG_FACTORY_GROOVE_NOTE,
                Style::DIM,
            )));
        }
        let count = last - first;
        lines.push(GridLine::Drawn(Text::default()));
        lines.push(GridLine::Rule {
            edge: Edge::Top,
            count,
        });
        lines.push(GridLine::Row {
            label: labels::MSG_CELL_ROW_LABEL.to_string(),
            cells: (first..last)
                .map(|place| (place, (place + 1).to_string()))
                .collect(),
            selected: None,
            bold: true,
        });
        let amounts = (first..last)
            .map(|place| {
                (
                    place,
                    cells[place].map_or("None".to_string(), |cell| cell.to_string()),
                )
            })
            .collect();
        lines.push(GridLine::Row {
            label: labels::MSG_AMOUNT_ROW_LABEL.to_string(),
            cells: amounts,
            selected: Some(step),
            bold: false,
        });
        lines.push(GridLine::Rule {
            edge: Edge::Bottom,
            count,
        });
        lines
    }

    fn offers(&self) -> &'static [StepOffer<Self>] {
        OFFERS
    }
}

/// The groove editor's own keys: the cells' length stepped, and `N` to rename the groove.
static OFFERS: &[StepOffer<GrooveEditor>] = &[
    StepOffer {
        binding: &Keys::CELL_LENGTH,
        on: on_every_step,
        act: |row, app, _| row.next_cell_length(app),
    },
    StepOffer {
        binding: &Keys::RENAME,
        on: on_every_step,
        act: |row, app, _| row.rename(app),
    },
];

impl GrooveEditor {
    /// `N`: a prompt for the groove's new name.
    fn rename(&self, app: &mut App) {
        let prompt = messages::MSG_RENAME_GROOVE_PROMPT;
        ask_rename(app, Section::GROOVES, &self.name, prompt);
    }
}
