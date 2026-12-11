// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Asks for a name, and refuses one that is empty or already used.

use llamatron_model::objects::naming::is_taken;
use llamatron_model::schema::tables::limits::MAX_NAME_LENGTH;
use llamatron_strings::errors;

use crate::dialogs::{DialogAnswer, PromptDialog};
use crate::prelude::*;

/// A name to ask for: its title, the name the line starts on, the names it cannot be, and what takes the answer.
pub struct NameQuestion {
    title: String,
    initial: String,
    taken: Vec<String>,
    /// Whether the line starts on the thing's own name, so that an answer leaving it unchanged does nothing.
    is_rename: bool,
    most: usize,
    /// The one text refusing a name empty or in use, where the page gives one rather than a text for each.
    refusal: Option<&'static str>,
    then: OnNameGiven,
}

type OnNameGiven = Box<dyn Fn(&mut App, &str)>;

impl NameQuestion {
    /// Asks a new thing's name, starting on a free one.
    pub fn naming(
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
            refusal: None,
            then: Box::new(then),
        }
    }

    /// Asks a thing's new name, starting on its own; the prompt is filled with the old name.
    pub fn renaming(
        prompt: &str,
        old: &str,
        taken: Vec<String>,
        then: impl Fn(&mut App, &str) + 'static,
    ) -> NameQuestion {
        let title = named(prompt, &[(fill::NAME, old.into())]);
        NameQuestion { is_rename: true, ..NameQuestion::naming(&title, old, taken, then) }
    }

    /// Asks a new name of an item of a section of the set, which renames it there and tells the pages.
    pub fn renaming_item(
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
    pub fn at_most(self, most: usize) -> NameQuestion {
        NameQuestion { most, ..self }
    }

    /// Refuses a name empty or in use with one text.
    pub fn refused_as(self, refusal: &'static str) -> NameQuestion {
        NameQuestion { refusal: Some(refusal), ..self }
    }

    pub fn ask(self, app: &mut App) {
        let mut dialog = PromptDialog::new(&self.title, &self.initial);
        dialog.max_length = Some(self.most);
        let dialog = dialog.then(Box::new(move |app: &mut App, answer: &DialogAnswer| {
            let DialogAnswer::Typed(typed) = answer else { return };
            self.answer(app, typed.trim());
        }));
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
        let is_empty = text.is_empty();
        if !is_empty && !is_taken(text, &self.taken) {
            return None;
        }
        if let Some(refusal) = self.refusal {
            return Some(refusal.to_string());
        }
        if is_empty {
            return Some(errors::ERR_EMPTY_NAME.to_string());
        }
        Some(named(errors::ERR_NAME_IN_USE, &[(fill::NAME, text.into())]))
    }
}
