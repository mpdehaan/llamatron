// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Saves the set and quits the program, asking first when needed.

use std::path::Path;

use llamatron_session::constants::environment;
use llamatron_session::saving::{
    protected_copy, replace_question, save_as_offer, typed_set_path, SaveDialog, SaveStep,
};
use llamatron_strings::messages;

use crate::constants::characters;
use crate::dialogs::{
    ConfirmDialog, DefaultAnswer, MessageDialog, PromptDialog, QuitAnswer, QuitDialog,
};
use crate::prelude::*;
use crate::widgets::panels::dialog::TitleKind;

pub(crate) type OnSaved = Box<dyn FnOnce(&mut App)>;

pub(crate) fn save(app: &mut App, then: Option<OnSaved>) {
    match app.session.save_step() {
        SaveStep::Refused(why) => app.refuse(&why),
        SaveStep::SaveAs => save_as(app, then),
        SaveStep::AskCopy(question) => {
            confirm(app, &question, Box::new(move |app: &mut App| save_as(app, then)));
        }
        SaveStep::Unchanged(said) => {
            app.say(&said);
            if let Some(then) = then {
                then(app);
            }
        }
        SaveStep::AskOverwrite(question) => {
            confirm(app, &question, Box::new(move |app: &mut App| write(app, None, then)));
        }
        SaveStep::Write => write(app, None, then),
    }
}

pub(crate) fn save_as(app: &mut App, then: Option<OnSaved>) {
    let offer = save_as_offer(app.session.document.path());
    let mut then = Some(then);
    let prompt = PromptDialog::new(messages::MSG_SAVE_AS_PROMPT, &offer.display().to_string())
        .then(move |app, typed| {
            if let Some(then) = then.take() {
                save_to_typed_path(app, typed, then);
            }
        });
    app.show_dialog(Box::new(prompt));
}

fn save_to_typed_path(app: &mut App, typed: &str, then: Option<OnSaved>) {
    let Some(path) = typed_set_path(typed) else {
        return;
    };
    if let Some(refusal) = protected_copy(&app.session, &path) {
        app.show_dialog(Box::new(MessageDialog::new(refusal.title, refusal.lines)));
    } else if let Some(question) = replace_question(&app.session, &path) {
        confirm(app, &question, Box::new(move |app: &mut App| write(app, Some(&path), then)));
    } else {
        write(app, Some(&path), then);
    }
}

/// Write the set: to its own file, or as a copy at a path, which is not protected.
fn write(app: &mut App, copy: Option<&Path>, then: Option<OnSaved>) {
    let written = match copy {
        Some(path) => app.session.save_copy(path),
        None => app.session.save_in_place(),
    };
    match written {
        Ok(said) => {
            app.say(&said);
            if let Some(then) = then {
                then(app);
            }
        }
        Err(failure) => {
            app.show_dialog(Box::new(MessageDialog::new(failure.title, failure.lines)));
        }
    }
}

pub(crate) fn quit_program(app: &mut App) {
    // A draft is the song wizard's, never saved: quitting asks about the set being edited behind it.
    app.session.close_draft();
    if !app.session.document.is_dirty() {
        app.quitting = true;
        return;
    }
    let question = QuitDialog::new(Box::new(|app: &mut App, answer| match answer {
        QuitAnswer::SaveFirst => save(app, Some(Box::new(|app: &mut App| app.quitting = true))),
        QuitAnswer::WithoutSaving => app.quitting = true,
    }));
    app.show_dialog(Box::new(question));
}

fn confirm(app: &mut App, question: &SaveDialog, then: OnSaved) {
    let mut then = Some(then);
    let (title, lines) = (question.title, question.lines.clone());
    let question = ConfirmDialog::new(title, lines, DefaultAnswer::Yes, TitleKind::Confirm).then(
        move |app: &mut App| {
            if let Some(then) = then.take() {
                then(app);
            }
        },
    );
    app.show_dialog(Box::new(question));
}

pub(crate) fn shown_path(path: &str) -> String {
    match std::env::var(environment::HOME) {
        Ok(home) => shorten_home(path, &home),
        Err(_) => path.to_string(),
    }
}

fn shorten_home(path: &str, home: &str) -> String {
    let Some(rest) = path.strip_prefix(home).filter(|_| !home.is_empty()) else {
        return path.to_string();
    };
    if !rest.is_empty() && !rest.starts_with('/') {
        return path.to_string();
    }
    format!("{}{rest}", characters::HOME_MARK)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOME: &str = "/Users/someone";
    const LONGER_NAME: &str = "/Users/someone_else/set.yml";

    #[test]
    fn a_path_in_the_home_folder_is_shown_from_the_home_mark() {
        let inside = format!("{HOME}/Devel/set.yml");
        let path_text = format!("{}/Devel/set.yml", characters::HOME_MARK);
        assert_eq!(shorten_home(&inside, HOME), path_text);
        assert_eq!(shorten_home(HOME, HOME), characters::HOME_MARK.to_string());
        assert_eq!(shorten_home(LONGER_NAME, HOME), LONGER_NAME);
        assert_eq!(shorten_home(&inside, ""), inside);
    }
}
