// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Makes the rows view's edits in the pattern through the session, and asks for a row's value.

use llamatron_session::pattern_page::rows::edits::{
    ChordList, RowCell, RowEdit, RowKeys, RowQuestion,
};
use llamatron_session::pattern_page::rows::statements::StatementQuestion;
use llamatron_session::pattern_page::rows::RowName;

use super::PatternEditor;
use crate::dialogs::chord::{QUALITY_LIST, SCALE_LIST, TENSION_LIST};
use crate::dialogs::{PickerDialog, PickerOption, PromptDialog};
use crate::keybindings::SectionRow;
use crate::keys::shown::KeyItem;
use crate::page_core::typed_digits::Digit;
use crate::pages::pattern::rows_view::{row_edit, row_keys, RowKeyPress};
use crate::prelude::*;

/// Make a row's edit of a step through the session, then show what it or the pattern refused.
fn make_row_edit(app: &mut App, name: &str, step: usize, edit: &RowEdit) {
    let made =
        if edit.changes() { app.session.document.make_row_edit(name, step, edit) } else { Ok(()) };
    if let Some(refusal) = made.err().or_else(|| edit.refusal.clone()) {
        app.refuse(&refusal);
    }
}

impl PatternEditor {
    pub(super) fn cursor_row_keys(&self, app: &App) -> Vec<KeyItem> {
        let rows = self.page(app).rows();
        let (_, cursor) = self.view.row_cursor(&rows);
        row_keys(&RowKeys { rows }, &cursor, self.page(app).cursor_step())
    }

    pub(super) fn press_cursor_row(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        let opens = item.is(&SectionRow::OPEN);
        let closes = item.is(&SectionRow::CLOSE);
        if !opens && !closes {
            self.press_row(app, item, key);
            return;
        }
        let rows = self.page(app).rows();
        if let (_, RowName::Section(section)) = self.view.row_cursor(&rows) {
            self.view.open_or_close(section);
            app.view.pattern = self.view.clone();
        }
    }

    fn press_row(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        let step = self.page(app).cursor_step();
        let edit = {
            let rows = RowKeys { rows: self.page(app).rows() };
            let (_, row) = self.view.row_cursor(&rows.rows);
            let RowName::Row(name) = row else {
                return;
            };
            if !row_keys(&rows, &RowName::Row(name), step)
                .iter()
                .any(|own| own.binding == item.binding)
            {
                return;
            }
            let typed = self.typed.text().to_string();
            let place = RowCell { row: name, step };
            row_edit(&rows, place, &RowKeyPress { item, key, typed: &typed })
        };
        self.apply_row_edit(app, step, edit);
    }

    fn apply_row_edit(&mut self, app: &mut App, step: usize, edit: RowEdit) {
        if let Some(typed) = edit.typed.clone() {
            let digit = if edit.continues { Digit::Extends } else { Digit::Begins };
            self.typed.record_digit(app, typed, digit);
        }
        if let Some(question) = edit.question {
            self.ask_row(app, step, question);
            return;
        }
        if edit.changes() || edit.refusal.is_some() {
            make_row_edit(app, &self.name, step, &edit);
        }
    }

    fn ask_row(&self, app: &mut App, step: usize, question: RowQuestion) {
        let (title, text) = match &question {
            RowQuestion::Chord { opens_on } => {
                let list = match opens_on {
                    ChordList::Quality => QUALITY_LIST,
                    ChordList::Scale => SCALE_LIST,
                    ChordList::Tension => TENSION_LIST,
                };
                self.pick_chord(app, step, list);
                return;
            }
            RowQuestion::Statement(statement) if statement.choices.is_some() => {
                self.pick_statement_part(app, step, statement);
                return;
            }
            RowQuestion::Statement(statement) => {
                (statement.title.clone(), statement.current_text())
            }
            RowQuestion::Number { title, value, .. } => (title.clone(), value.to_string()),
            RowQuestion::Length { title, value, .. } => (title.clone(), value.clone()),
        };
        let name = self.name.clone();
        let prompt =
            PromptDialog::new(&title, &text).then(move |app, text| match question.answer(text) {
                Ok(edit) => make_row_edit(app, &name, step, &edit),
                Err(refusal) => app.refuse(&refusal),
            });
        app.show_dialog(Box::new(prompt));
    }

    fn pick_statement_part(&self, app: &mut App, step: usize, question: &StatementQuestion) {
        let name = self.name.clone();
        let picks = question
            .shown_choices()
            .iter()
            .enumerate()
            .map(|(row, shown)| PickerOption::of(shown, row))
            .collect();
        let chosen = question.clone();
        let picker = PickerDialog::running(
            &question.title,
            picks,
            question.current_place(),
            move |app: &mut App, row: &usize| {
                make_row_edit(app, &name, step, &chosen.chosen(*row));
            },
        );
        app.show_dialog(Box::new(picker));
    }
}
