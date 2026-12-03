// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Asks for a new name, and refuses one that is empty or already used.

use llamatron_model::objects::naming::is_taken;
use llamatron_model::schema::tables::limits::MAX_NAME_LENGTH;
use llamatron_names::fill;
use llamatron_strings::{errors, named};

use crate::dialogs::{Answer, PromptDialog};
use crate::page_core::app::App;

pub type StoreName = Box<dyn Fn(&mut App, &str)>;

/// A new name to ask for, and the names that it cannot be.
pub struct SongRename<'a> {
    pub prompt: &'a str,
    pub name: &'a str,
    pub max_length: usize,
    pub taken: Vec<String>,
    pub store: StoreName,
}

pub fn ask_new_name(app: &mut App, rename: SongRename<'_>) {
    let SongRename {
        prompt,
        name,
        max_length,
        taken,
        store,
    } = rename;
    let old = name.to_string();
    let title = named(prompt, &[(fill::NAME, name.into())]);
    let mut dialog = PromptDialog::new(&title, name);
    dialog.max_length = Some(max_length);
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
