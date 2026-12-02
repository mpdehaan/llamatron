// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The rows view's edits: what a key does to the row under the cursor, the dialogs a row asks its value in, and the
//! writing of a step's value or statement.

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::limits::MAX_STATEMENT_NUMBER;
use llamatron_names::fill;
use llamatron_strings::{errors, labels, named};

use super::PatternEditor;
use crate::dialogs::{typed_integer, typed_length, Answer, ChoiceDialog, Pick, PromptDialog, Then};
use crate::document::settings::named_in;
use crate::keybindings::SectionRow;
use crate::keys::shown::KeyItem;
use crate::page_core::app::App;
use crate::page_core::typed_digits::Digit;
use crate::pages::pattern::rows_view::{RowEdit, RowKey, RowName, StatementAsking};

/// Give a step the statement an edit holds, as one change, or say why it was refused.
fn write_statement(app: &mut App, name: &str, step: usize, edit: RowEdit) {
    if let Some(refusal) = edit.refusal {
        app.refuse(&refusal);
        return;
    }
    let Some((kind, statement)) = edit.statement else {
        return;
    };
    let mut refusal = None;
    app.document.change_set(|setlist| {
        if let Some(pattern) = setlist.get_pattern_mut(name) {
            if let Err(problem) = pattern.set_statement(kind, step, statement.as_ref()) {
                refusal = Some(problem.message);
            }
        }
    });
    if let Some(refusal) = refusal {
        app.refuse(&refusal);
    }
}

/// A value of a pattern's step by its place: the pattern, the row and the step.
struct StepValue<'a> {
    pattern: &'a str,
    row: &'a str,
    step: usize,
}

/// Write one value of a pattern's step, as one change, saying why where the pattern refused it.
fn write_value(app: &mut App, at: &StepValue<'_>, value: Option<Data>) {
    let mut refusal = None;
    app.document.change_set(|setlist| {
        if let Some(pattern) = setlist.get_pattern_mut(at.pattern) {
            if let Err(problem) = pattern.set_value(at.row, at.step, value) {
                refusal = Some(problem.message);
            }
        }
    });
    if let Some(refusal) = refusal {
        app.refuse(&refusal);
    }
}

impl PatternEditor {
    /// The keys of the row the cursor is on, in the rows view: a section's to open or close it, or a row's own.
    pub(super) fn cursor_row_keys(&self, app: &App) -> Vec<KeyItem> {
        let rows = self.rows(app);
        let (_, cursor) = self.row_cursor(&rows);
        rows.keys(&cursor, self.cursor_step(app))
    }

    /// Do what a key of the row under the cursor does: open or close a section, or edit the cursor's step.
    pub(super) fn press_cursor_row(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        let opens = item.is(&SectionRow::OPEN);
        let closes = item.is(&SectionRow::CLOSE);
        if !opens && !closes {
            self.press_row(app, item, key);
            return;
        }
        let rows = self.rows(app);
        if let (_, RowName::Section(section)) = self.row_cursor(&rows) {
            app.session.open_sections.toggle(section);
        }
    }

    /// Do what a key of the row under the cursor does to the cursor's step, where it is one of the row's own keys.
    fn press_row(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        let step = self.cursor_step(app);
        let edit = {
            let rows = self.rows(app);
            let (_, row) = self.row_cursor(&rows);
            let RowName::Row(name) = row else {
                return;
            };
            if !rows
                .keys(&RowName::Row(name), step)
                .iter()
                .any(|own| own.binding == item.binding)
            {
                return;
            }
            let typed = self.rows.typed.text().to_string();
            rows.edit(
                name,
                step,
                &RowKey {
                    item,
                    key,
                    typed: &typed,
                },
            )
        };
        self.apply_row_edit(app, step, edit);
    }

    /// Make a row's edit of a step as one change, or ask in its dialog.
    fn apply_row_edit(&mut self, app: &mut App, step: usize, edit: RowEdit) {
        if let Some(typed) = edit.typed.clone() {
            let digit = if edit.continues {
                Digit::Extends
            } else {
                Digit::Begins
            };
            self.rows.typed.keep(app, typed, digit);
        }
        if let Some(asking) = edit.asking {
            self.ask_row(app, step, asking);
            return;
        }
        if !edit.writes.is_empty() || edit.clear_sound || edit.statement.is_some() {
            let (writes, clear, statement) = (edit.writes, edit.clear_sound, edit.statement);
            self.change_pattern(app, |pattern| {
                if clear {
                    pattern
                        .clear_sound(step)
                        .map_err(|problem| problem.message)?;
                }
                for (row, value) in writes {
                    pattern
                        .set_value(&row, step, value)
                        .map_err(|problem| problem.message)?;
                }
                if let Some((kind, statement)) = statement {
                    pattern
                        .set_statement(kind, step, statement.as_ref())
                        .map_err(|problem| problem.message)?;
                }
                Ok(())
            });
        }
        if let Some(refusal) = edit.refusal {
            app.refuse(&refusal);
        }
    }

    /// Ask for a row's number or length in a prompt, and write what was typed where it is in range.
    fn ask_row(
        &self,
        app: &mut App,
        step: usize,
        asking: crate::pages::pattern::rows_view::RowAsking,
    ) {
        use crate::pages::pattern::rows_view::RowAsking;
        let name = self.name.clone();
        if let RowAsking::Chord { opens_on } = asking {
            self.pick_chord(app, step, opens_on);
            return;
        }
        if let RowAsking::Statement(statement) = asking {
            self.ask_statement(app, step, &statement);
            return;
        }
        let (title, shown, then): (String, String, Then) = match asking {
            RowAsking::Chord { .. } | RowAsking::Statement(_) => return,
            RowAsking::Number {
                row,
                title,
                value,
                lowest,
                highest,
            } => {
                let label = named_in(labels::MSG_ROW_LABELS, &row);
                let then: Then = Box::new(move |app: &mut App, answer: &Answer| {
                    let Answer::Typed(text) = answer else {
                        return;
                    };
                    let Some(number) = typed_integer(app, text) else {
                        return;
                    };
                    if !(lowest..=highest).contains(&number) {
                        let words = [
                            (fill::ROW, label.as_str().into()),
                            (fill::LOW, lowest.into()),
                            (fill::HIGH, highest.into()),
                        ];
                        app.refuse(&named(errors::ERR_ROW_OUT_OF_RANGE, &words));
                        return;
                    }
                    let at = StepValue {
                        pattern: &name,
                        row: &row,
                        step,
                    };
                    write_value(app, &at, Some(Data::whole(number)));
                });
                (title, value.to_string(), then)
            }
            RowAsking::Length {
                row,
                title,
                value,
                most,
            } => {
                let then: Then = Box::new(move |app: &mut App, answer: &Answer| {
                    let Answer::Typed(text) = answer else {
                        return;
                    };
                    let Some(length) = typed_length(app, text, most) else {
                        return;
                    };
                    let at = StepValue {
                        pattern: &name,
                        row: &row,
                        step,
                    };
                    write_value(app, &at, Some(Data::text(&length.to_string())));
                });
                (title, value, then)
            }
        };
        let prompt = PromptDialog::new(&title, &shown).then(then);
        app.show_dialog(Box::new(prompt));
    }

    /// Ask for a statement's part: a picker of its choices on the one held now, or a prompt for its number within the
    /// statements' bounds; the answer is given to the step's statement as stepping the part would give it.
    fn ask_statement(&self, app: &mut App, step: usize, asking: &StatementAsking) {
        let name = self.name.clone();
        let change = asking.change.clone();
        let Some(choices) = asking.choices.clone() else {
            let label = asking.title.clone();
            let then: Then = Box::new(move |app: &mut App, answer: &Answer| {
                let Answer::Typed(text) = answer else {
                    return;
                };
                let Some(number) = typed_integer(app, text) else {
                    return;
                };
                if number.abs() > MAX_STATEMENT_NUMBER {
                    let words = [
                        (fill::ROW, label.as_str().into()),
                        (fill::LOW, (-MAX_STATEMENT_NUMBER).into()),
                        (fill::HIGH, MAX_STATEMENT_NUMBER.into()),
                    ];
                    app.refuse(&named(errors::ERR_ROW_OUT_OF_RANGE, &words));
                    return;
                }
                let edit = change.given(Some(Data::whole(number)));
                write_statement(app, &name, step, edit);
            });
            let prompt = PromptDialog::new(&asking.title, &asking.current_text()).then(then);
            app.show_dialog(Box::new(prompt));
            return;
        };
        let mut picks = Vec::new();
        for (shown, choice) in asking.shown_choices().iter().zip(choices) {
            picks.push(Pick::of(shown, choice));
        }
        let picker = ChoiceDialog::running(
            &asking.title,
            picks,
            asking.current_place(),
            move |app: &mut App, chosen: &Option<Data>| {
                write_statement(app, &name, step, change.given(chosen.clone()));
            },
        );
        app.show_dialog(Box::new(picker));
    }
}
