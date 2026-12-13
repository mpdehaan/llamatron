// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Saves the set and quits the program, asking first when needed.

use std::path::{Path, PathBuf};

use llamatron_model::file::constants::file_format;
use llamatron_session::constants::environment;
use llamatron_strings::{errors, messages};

use crate::constants::characters;
use crate::dialogs::{
    ConfirmDialog, DefaultAnswer, MessageDialog, PromptDialog, QuitAnswer, QuitDialog,
};
use crate::prelude::*;
use crate::widgets::panels::dialog::TitleKind;

const DEFAULT_SAVE_NAME: &str = "untitled.yml";
const SET_SUFFIX: &str = ".yml";
pub(crate) const SET_SUFFIXES: [&str; 2] = [".yml", ".yaml"];

pub(crate) type OnSaved = Box<dyn FnOnce(&mut App)>;

pub(crate) fn save(app: &mut App, then: Option<OnSaved>) {
    if app.session.is_drafting() {
        app.refuse(messages::MSG_DRAFT_HELD);
        return;
    }
    let Some(path) = app.session.document.path().map(Path::to_path_buf) else {
        save_as(app, then);
        return;
    };
    let path_text = path.display().to_string();
    if app.session.document.file_is_protected(None) {
        let lines = vec![
            named(messages::MSG_PROTECTED_EXPLAINED, &[(fill::PATH, path_text.as_str().into())]),
            messages::MSG_PROTECTED_SAVE_COPY_QUESTION.to_string(),
        ];
        confirm(
            app,
            messages::MSG_PROTECTED_TITLE,
            lines,
            Box::new(move |app: &mut App| save_as(app, then)),
        );
        return;
    }
    if app.session.document.mark_saved_if_file_matches() {
        app.say(&named(messages::MSG_FILE_UNCHANGED, &[(fill::PATH, path_text.as_str().into())]));
        if let Some(then) = then {
            then(app);
        }
    } else if app.session.document.file_changed_elsewhere() {
        let lines = vec![named(
            messages::MSG_FILE_CHANGED_ELSEWHERE_QUESTION,
            &[(fill::PATH, path_text.as_str().into())],
        )];
        confirm(
            app,
            messages::MSG_FILE_CHANGED_ELSEWHERE_TITLE,
            lines,
            Box::new(move |app: &mut App| write(app, &path, then, SaveMode::InPlace)),
        );
    } else {
        write(app, &path, then, SaveMode::InPlace);
    }
}

pub(crate) fn save_as(app: &mut App, then: Option<OnSaved>) {
    let default =
        app.session.document.path().map(Path::to_path_buf).unwrap_or_else(|| {
            Path::new(file_format::SetSectionWords::SONGS).join(DEFAULT_SAVE_NAME)
        });
    let mut then = Some(then);
    let prompt = PromptDialog::new(messages::MSG_SAVE_AS_PROMPT, &default.display().to_string())
        .then(move |app, typed| {
            if let Some(then) = then.take() {
                save_to_typed_path(app, typed, then);
            }
        });
    app.show_dialog(Box::new(prompt));
}

fn save_to_typed_path(app: &mut App, typed: &str, then: Option<OnSaved>) {
    let typed = typed.trim();
    if typed.is_empty() {
        return;
    }
    let mut path = expand_home(typed);
    let lowercase = path.to_lowercase();
    if !SET_SUFFIXES.iter().any(|suffix| lowercase.ends_with(suffix)) {
        path.push_str(SET_SUFFIX);
    }
    let path = PathBuf::from(path);
    let path_text = path.display().to_string();
    if app.session.document.file_is_protected(Some(&path)) {
        let lines = vec![
            named(messages::MSG_PROTECTED_EXPLAINED, &[(fill::PATH, path_text.as_str().into())]),
            messages::MSG_PROTECTED_CHOOSE_ANOTHER_NAME.to_string(),
        ];
        app.show_dialog(Box::new(MessageDialog::new(messages::MSG_PROTECTED_TITLE, lines)));
    } else if Some(path.as_path()) != app.session.document.path() && path.exists() {
        let lines = vec![named(
            messages::MSG_REPLACE_FILE_QUESTION,
            &[(fill::PATH, path_text.as_str().into())],
        )];
        confirm(
            app,
            messages::MSG_REPLACE_FILE_TITLE,
            lines,
            Box::new(move |app: &mut App| write(app, &path, then, SaveMode::AsCopy)),
        );
    } else {
        write(app, &path, then, SaveMode::AsCopy);
    }
}

/// How a set is written: to its own file, or as a copy under a new name, which is not protected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SaveMode {
    InPlace,
    AsCopy,
}

fn write(app: &mut App, path: &Path, then: Option<OnSaved>, writing: SaveMode) {
    let result = match writing {
        SaveMode::AsCopy => app.session.document.save_as(path),
        SaveMode::InPlace => app.session.document.save(path),
    };
    let path_text = path.display().to_string();
    if let Err(error) = result {
        let lines = vec![named(
            errors::ERR_CANT_SAVE,
            &[(fill::PATH, path_text.as_str().into()), (fill::ERROR, error.as_str().into())],
        )];
        app.show_dialog(Box::new(MessageDialog::new(errors::ERR_CANT_SAVE_TITLE, lines)));
        return;
    }
    app.say(&named(messages::MSG_SAVED, &[(fill::PATH, path_text.as_str().into())]));
    if let Some(then) = then {
        then(app);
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

fn confirm(app: &mut App, title: &str, lines: Vec<String>, then: OnSaved) {
    let mut then = Some(then);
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

fn expand_home(typed: &str) -> String {
    match (typed.strip_prefix(characters::HOME_MARK), std::env::var(environment::HOME)) {
        (Some(rest), Ok(home)) if rest.is_empty() || rest.starts_with('/') => {
            format!("{home}{rest}")
        }
        _ => typed.to_string(),
    }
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
