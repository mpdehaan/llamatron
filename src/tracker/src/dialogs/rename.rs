// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Asks for a name, and refuses one that is empty or already used.

use llamatron_model::objects::naming::is_taken;
use llamatron_model::schema::tables::limits::MAX_NAME_LENGTH;
use llamatron_strings::errors;

use crate::dialogs::PromptDialog;
use crate::prelude::*;

/// A name to ask for: its title, the name the line starts on, the names it cannot be, and what takes the answer.
pub(crate) struct NameQuestion {
    title: String,
    initial: String,
    taken: Vec<String>,
    /// Whether the line starts on the thing's own name, so that an answer leaving it unchanged does nothing.
    is_rename: bool,
    most: usize,
    then: OnNameGiven,
}

type OnNameGiven = Box<dyn Fn(&mut App, &str)>;

impl NameQuestion {
    /// Asks a new thing's name, starting on a free one.
    pub(crate) fn naming(
        title: &str,
        suggested: &str,
        taken: Vec<String>,
        then: impl Fn(&mut App, &str) + 'static,
    ) -> NameQuestion {
        NameQuestion {
            title: title.to_string(),
            initial: suggested.to_string(),
            taken,
            is_rename: false,
            most: MAX_NAME_LENGTH as usize,
            then: Box::new(then),
        }
    }

    /// Asks a thing's new name, starting on its own; the prompt is filled with the old name.
    pub(crate) fn renaming(
        prompt: &str,
        old: &str,
        taken: Vec<String>,
        then: impl Fn(&mut App, &str) + 'static,
    ) -> NameQuestion {
        let title = named(prompt, &[(fill::NAME, old.into())]);
        NameQuestion { is_rename: true, ..NameQuestion::naming(&title, old, taken, then) }
    }

    /// Asks a new name of an item of a section of the set, which renames it there and tells the pages.
    pub(crate) fn renaming_item(
        app: &App,
        section: &'static str,
        old: &str,
        prompt: &str,
    ) -> NameQuestion {
        let taken = app.document.names_taken(section).into_iter().filter(|each| each != old);
        let renamed = old.to_string();
        NameQuestion::renaming(prompt, old, taken.collect(), move |app, new| {
            match app.document.rename_named(section, &renamed, new) {
                Ok(()) => app.renamed(section, &renamed, new),
                Err(problem) => app.refuse(&problem),
            }
        })
    }

    /// The most characters the name may have.
    pub(crate) fn at_most(self, most: usize) -> NameQuestion {
        NameQuestion { most, ..self }
    }

    pub(crate) fn ask(self, app: &mut App) {
        let dialog = PromptDialog::new(&self.title, &self.initial).at_most(self.most);
        let dialog = dialog.then(move |app, typed| self.answer(app, typed.trim()));
        app.show_dialog(Box::new(dialog));
    }

    fn answer(&self, app: &mut App, text: &str) {
        if self.is_rename && text == self.initial && !text.is_empty() {
            return;
        }
        if let Some(refusal) = self.refused(text) {
            app.refuse(&refusal);
            return;
        }
        (self.then)(app, text);
    }

    fn refused(&self, text: &str) -> Option<String> {
        if text.is_empty() {
            return Some(errors::ERR_EMPTY_NAME.to_string());
        }
        if !is_taken(text, &self.taken) {
            return None;
        }
        Some(named(errors::ERR_NAME_IN_USE, &[(fill::NAME, text.into())]))
    }
}
