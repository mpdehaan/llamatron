// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Makes the rows view's edits in the pattern, and asks for a row's value.

use llamatron_core::data::Data;
use llamatron_model::schema::tables::pattern_rows::{row_label, MAX_STATEMENT_NUMBER};
use llamatron_session::pattern_page::rows::RowName;

use super::PatternEditor;
use crate::dialogs::{typed_length, IntegerRange, PickerDialog, PickerOption, PromptDialog};
use crate::keybindings::SectionRow;
use crate::keys::shown::KeyItem;
use crate::page_core::typed_digits::Digit;
use crate::pages::pattern::rows_view::{RowEdit, RowKeyPress, RowKeys, StatementQuestion};
use crate::prelude::*;

fn write_statement(app: &mut App, name: &str, step: usize, edit: RowEdit) {
    if let Some(refusal) = edit.refusal {
        app.refuse(&refusal);
        return;
    }
    let Some((kind, statement)) = edit.statement else {
        return;
    };
    let mut refusal = None;
    app.session.document.change_set(|setlist| {
        if let Some(pattern) = setlist.pattern_mut(name) {
            if let Err(problem) = pattern.set_statement(kind, step, statement.as_ref()) {
                refusal = Some(problem.error.into_message());
            }
        }
    });
    if let Some(refusal) = refusal {
        app.refuse(&refusal);
    }
}

struct StepValue<'a> {
    pattern: &'a str,
    row: &'a str,
    step: usize,
}

fn write_value(app: &mut App, at: &StepValue<'_>, value: Option<Data>) {
    let mut refusal = None;
    app.session.document.change_set(|setlist| {
        if let Some(pattern) = setlist.pattern_mut(at.pattern) {
            if let Err(problem) = pattern.set_value(at.row, at.step, value) {
                refusal = Some(problem.error.into_message());
            }
        }
    });
    if let Some(refusal) = refusal {
        app.refuse(&refusal);
    }
}

impl PatternEditor {
    pub(super) fn cursor_row_keys(&self, app: &App) -> Vec<KeyItem> {
        let rows = self.page(app).rows();
        let (_, cursor) = self.view.row_cursor(&rows);
        RowKeys { rows }.keys(&cursor, self.page(app).cursor_step())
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
            if !rows.keys(&RowName::Row(name), step).iter().any(|own| own.binding == item.binding) {
                return;
            }
            let typed = self.typed.text().to_string();
            rows.edit(name, step, &RowKeyPress { item, key, typed: &typed })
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
        if !edit.writes.is_empty() || edit.clear_sound || edit.statement.is_some() {
            let (writes, clear, statement) = (edit.writes, edit.clear_sound, edit.statement);
            self.change_pattern(app, |pattern| {
                if clear {
                    pattern.clear_sound(step).map_err(|problem| problem.error.into_message())?;
                }
                for (row, value) in writes {
                    pattern
                        .set_value(&row, step, value)
                        .map_err(|problem| problem.error.into_message())?;
                }
                if let Some((kind, statement)) = statement {
                    pattern
                        .set_statement(kind, step, statement.as_ref())
                        .map_err(|problem| problem.error.into_message())?;
                }
                Ok(())
            });
        }
        if let Some(refusal) = edit.refusal {
            app.refuse(&refusal);
        }
    }

    fn ask_row(
        &self,
        app: &mut App,
        step: usize,
        question: crate::pages::pattern::rows_view::RowQuestion,
    ) {
        use crate::pages::pattern::rows_view::RowQuestion;
        let name = self.name.clone();
        if let RowQuestion::Chord { opens_on } = question {
            self.pick_chord(app, step, opens_on);
            return;
        }
        if let RowQuestion::Statement(statement) = question {
            self.ask_statement(app, step, &statement);
            return;
        }
        let prompt = match question {
            RowQuestion::Chord { .. } | RowQuestion::Statement(_) => return,
            RowQuestion::Number { row, title, value, lowest, highest } => {
                let range = IntegerRange::of_row(row_label(&row), lowest, highest);
                PromptDialog::new(&title, &value.to_string()).then(move |app, text| {
                    let Some(number) = range.typed(app, text) else {
                        return;
                    };
                    let at = StepValue { pattern: &name, row: &row, step };
                    write_value(app, &at, Some(Data::whole(number)));
                })
            }
            RowQuestion::Length { row, title, value, most } => PromptDialog::new(&title, &value)
                .then(move |app, text| {
                    let Some(length) = typed_length(app, text, most) else {
                        return;
                    };
                    let at = StepValue { pattern: &name, row: &row, step };
                    write_value(app, &at, Some(Data::text(&length.to_string())));
                }),
        };
        app.show_dialog(Box::new(prompt));
    }

    fn ask_statement(&self, app: &mut App, step: usize, question: &StatementQuestion) {
        let name = self.name.clone();
        let change = question.change.clone();
        let Some(choices) = question.choices.clone() else {
            let range =
                IntegerRange::of_row(&question.title, -MAX_STATEMENT_NUMBER, MAX_STATEMENT_NUMBER);
            let then = move |app: &mut App, text: &str| {
                let Some(number) = range.typed(app, text) else {
                    return;
                };
                let edit = change.with_value(Some(Data::whole(number)));
                write_statement(app, &name, step, edit);
            };
            let prompt = PromptDialog::new(&question.title, &question.current_text()).then(then);
            app.show_dialog(Box::new(prompt));
            return;
        };
        let mut picks = Vec::new();
        for (shown, choice) in question.shown_choices().iter().zip(choices) {
            picks.push(PickerOption::of(shown, choice));
        }
        let picker = PickerDialog::running(
            &question.title,
            picks,
            question.current_place(),
            move |app: &mut App, chosen: &Option<Data>| {
                write_statement(app, &name, step, change.with_value(chosen.clone()));
            },
        );
        app.show_dialog(Box::new(picker));
    }
}
