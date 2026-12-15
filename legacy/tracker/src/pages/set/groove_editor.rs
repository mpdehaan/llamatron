// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page that shows a groove's cells, and edits them unless it is a factory groove.

use llamatron_core::editing::allowed::KindValues;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::kind::ValueKind as _;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::value_error::ValueError;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::choices::set_section::SetSection;
use llamatron_model::objects::named::{
    CELLS, CELL_LENGTH, MAX_GROOVE_AMOUNT, MAX_GROOVE_CELLS, MIN_GROOVE_CELLS,
};
use llamatron_session::document::history::Renames;
use llamatron_session::document::named::{groove_cells, is_factory_groove};
use llamatron_session::drawing::groove_cells::groove_lines;
use llamatron_session::drawing::pattern_grid::CELL_WIDTH;
use llamatron_session::drawing::row_grid::{HeadingStyle, RowGridLine, VisibleRowSteps};
use llamatron_strings::messages;

use crate::dialogs::rename::NameQuestion;
use crate::fields::settings_target::change_set;
use crate::keybindings::{Binding, GrooveEditor as Keys, KeyClass};
use crate::page_core::page::{editing_caption, item_crumb, named_exists, HasKeyClass, Identity};
use crate::pages::one_row_editor::{on_every_step, OneRow, StepKeyEntry};
use crate::prelude::*;
use crate::screen::themes::{self, Color};

pub(crate) struct GrooveEditor {
    pub(crate) name: String,
}

impl GrooveEditor {
    fn store_cells(&self, app: &mut App, cells: &[Option<i64>]) {
        let name = self.name.clone();
        let cells = cells.iter().map(|cell| cell.unwrap_or(0)).collect();
        change_set(app, |edited| {
            let groove = edited.setlist.groove_mut(&name);
            groove
                .map_or(Ok(()), |groove| groove.set(&CELLS, Some(cells)))
                .map_err(ValueError::into_message)
        });
    }

    /// Stores how long the groove's cells are, None putting the default back.
    fn store_cell_length(&self, app: &mut App, length: Option<Rational>) {
        let name = self.name.clone();
        change_set(app, |edited| {
            let groove = edited.setlist.groove_mut(&name);
            groove
                .map_or(Ok(()), |groove| groove.set(&CELL_LENGTH, length))
                .map_err(ValueError::into_message)
        });
    }

    /// Makes the groove's cells the next length the cell length offers, after the longest the shortest.
    fn next_cell_length(&self, app: &mut App) {
        let (_, current) = groove_cells(app.session.document.setlist(), &self.name);
        let KindValues::Listed(lengths) = CELL_LENGTH.kind().offered() else { return };
        let current = PlainValue::Text(current);
        let place = lengths.iter().position(|length| length.value == current);
        let following = &lengths[place.map_or(0, |place| (place + 1) % lengths.len())];
        self.store_cell_length(app, CELL_LENGTH.kind().value_of(&following.value));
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
        renames.follow(&mut self.name, section);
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
        groove_cells(app.session.document.setlist(), &self.name).0
    }

    fn can_edit(&self, _app: &App) -> bool {
        !is_factory_groove(&self.name)
    }

    fn set_value(&mut self, app: &mut App, step: usize, value: Option<i64>) {
        let (mut cells, _) = groove_cells(app.session.document.setlist(), &self.name);
        if step < cells.len() {
            cells[step] = Some(value.unwrap_or(0).clamp(-MAX_GROOVE_AMOUNT, MAX_GROOVE_AMOUNT));
            self.store_cells(app, &cells);
        }
    }

    fn add_step(&mut self, app: &mut App, step: usize) {
        let (mut cells, _) = groove_cells(app.session.document.setlist(), &self.name);
        if cells.len() >= MAX_GROOVE_CELLS as usize {
            return;
        }
        cells.insert(step.min(cells.len()), Some(0));
        self.store_cells(app, &cells);
    }

    fn remove_step(&mut self, app: &mut App, step: usize) {
        let (mut cells, _) = groove_cells(app.session.document.setlist(), &self.name);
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
        groove_lines(app.session.document.setlist(), &self.name, heading, window)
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
        binding: &Keys::CLEAR,
        when: on_every_step,
        action: |row, app, _| row.store_cell_length(app, None),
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
        NameQuestion::renaming_item(app, SetSectionWords::GROOVES, &self.name, prompt).ask(app);
    }
}

#[cfg(test)]
mod tests {
    use llamatron_screen_reader::reader::{press, Screen};

    use super::*;
    use crate::keybindings::GroovesPage as ListKeys;
    use crate::testing::scenarios::Scenario;

    #[test]
    fn backspace_puts_the_cells_back_to_the_length_a_groove_plays_when_it_leaves_it_out() {
        let mut tracker = Scenario::ONE_CLIP.on_grooves();
        press(&mut tracker, &ListKeys::ADD);
        let left_out = CELL_LENGTH.default_value();
        let note = named(messages::MSG_GROOVE_NOTE, &[(fill::LENGTH, left_out.to_string().into())]);
        // The note's first sentence, which names the length; the rest runs past the page's edge.
        let length: String = note.trim().chars().take_while(|letter| *letter != '.').collect();
        assert!(Screen::of(&tracker).shows(&length), "a new groove's cells: {length}");
        press(&mut tracker, &Keys::CELL_LENGTH);
        assert!(!Screen::of(&tracker).shows(&length), "S makes the cells another length");
        assert!(Screen::of(&tracker).has_key(&Keys::CLEAR));
        press(&mut tracker, &Keys::CLEAR);
        assert!(Screen::of(&tracker).shows(&length), "Bksp puts the length back");
    }
}
