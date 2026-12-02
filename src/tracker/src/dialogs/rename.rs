// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Renaming a named thing of the set: a prompt for a
//! new name, which cannot be empty or another thing's, the rename followed through every reference by name and by every
//! open page that shows the thing.

use llamatron_model::objects::naming::is_taken;
use llamatron_model::schema::tables::limits::MAX_NAME_LENGTH;
use llamatron_names::fill;
use llamatron_strings::{errors, named};

use crate::dialogs::{Answer, PromptDialog};
use crate::page_core::app::App;

/// What stores a new name once it is accepted.
pub type StoreName = Box<dyn Fn(&mut App, &str)>;

/// A new name asked for a thing of the current song that is no section's, a scene or a clip.
pub struct SongRename<'a> {
    /// The prompt's title, a template taking the old name.
    pub prompt: &'a str,
    pub name: &'a str,
    /// The most characters the name takes.
    pub most: usize,
    /// The names a new one cannot be.
    pub taken: Vec<String>,
    pub store: StoreName,
}

/// Ask for a new name for a thing of the current song that is no section's: a prompt refusing an empty name or one
/// the taken names hold, and storing the new one.
pub fn ask_song_name(app: &mut App, rename: SongRename<'_>) {
    let SongRename {
        prompt,
        name,
        most,
        taken,
        store,
    } = rename;
    let old = name.to_string();
    let title = named(prompt, &[(fill::NAME, name.into())]);
    let mut dialog = PromptDialog::new(&title, name);
    dialog.max_length = Some(most);
    let dialog = dialog.then(Box::new(move |app: &mut App, answer: &Answer| {
        let Answer::Typed(typed) = answer else { return };
        let text = typed.trim();
        if text.is_empty() {
            app.refuse(errors::ERR_EMPTY_NAME);
        } else if text != old && is_taken(text, &taken) {
            app.refuse(&named(
                errors::ERR_NAME_IN_USE,
                &[(fill::NAME, text.into())],
            ));
        } else if text != old {
            store(app, text);
        }
    }));
    app.show_dialog(Box::new(dialog));
}

/// Ask for a new name for a thing of a section, titled by a prompt template that takes the old name.
pub fn ask_rename(app: &mut App, section: &'static str, name: &str, prompt: &str) {
    let old = name.to_string();
    let taken: Vec<String> = app
        .document
        .names_taken(section)
        .into_iter()
        .filter(|each| *each != old)
        .collect();
    let title = named(prompt, &[(fill::NAME, name.into())]);
    let mut dialog = PromptDialog::new(&title, name);
    dialog.max_length = Some(MAX_NAME_LENGTH as usize);
    let dialog = dialog.then(Box::new(move |app: &mut App, answer: &Answer| {
        let Answer::Typed(typed) = answer else { return };
        let text = typed.trim();
        if text.is_empty() {
            app.refuse(errors::ERR_EMPTY_NAME);
        } else if text != old && is_taken(text, &taken) {
            app.refuse(&named(
                errors::ERR_NAME_IN_USE,
                &[(fill::NAME, text.into())],
            ));
        } else if text != old {
            match app.document.rename_named(section, &old, text) {
                Ok(()) => app.renamed(section, &old, text),
                Err(problem) => app.refuse(&problem),
            }
        }
    }));
    app.show_dialog(Box::new(dialog));
}
