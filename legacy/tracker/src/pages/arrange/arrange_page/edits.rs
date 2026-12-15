// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Adds and pastes clips on Arrange, and asks the questions that several of its edits share.

use llamatron_session::document::arrangement::CopiedPatterns;
use llamatron_session::document::clip_slots::ArrangeCell;
use llamatron_session::document::Document;
use llamatron_strings::messages;

use super::grid_cursor::ArrangeGridCursor;
use super::ArrangePage;
use crate::dialogs::{ConfirmDialog, DefaultAnswer, PickerDialog, PickerOption};
use crate::page_core::page::Identity;
use crate::pages::pattern::open_clip_pattern;
use crate::prelude::*;
use crate::widgets::panels::dialog::TitleKind;

type OnPatternsChosen = dyn Fn(&mut App, CopiedPatterns);

pub(super) fn ask_how_patterns_copy(app: &mut App, title: &str, then: Box<OnPatternsChosen>) {
    let picks = CopiedPatterns::ALL.map(|copies| PickerOption::of(copies.label(), copies)).to_vec();
    let dialog =
        PickerDialog::running(title, picks, 0, move |app: &mut App, copies: &CopiedPatterns| {
            then(app, *copies);
        });
    app.show_dialog(Box::new(dialog));
}

pub(super) fn confirm_delete(
    app: &mut App,
    question: &str,
    lines: Vec<String>,
    then: Box<dyn Fn(&mut App) -> bool>,
) {
    let dialog = ConfirmDialog::new(question, lines, DefaultAnswer::Yes, TitleKind::Delete).then(
        move |app: &mut App| {
            then(app);
        },
    );
    app.show_dialog(Box::new(dialog));
}

pub(super) fn ask_fracture(app: &mut App) {
    let dialog = ConfirmDialog::new(
        messages::MSG_FRACTURE_TITLE,
        Vec::new(),
        DefaultAnswer::Yes,
        TitleKind::Confirm,
    )
    .then(|app: &mut App| match app.session.document.fracture() {
        Ok(copies) if copies.is_empty() => app.say(messages::MSG_NOTHING_TO_FRACTURE),
        Ok(copies) => {
            app.say(&named(messages::MSG_FRACTURED, &[(fill::COUNT, copies.len().into())]));
        }
        Err(problem) => app.refuse(&problem),
    });
    app.show_dialog(Box::new(dialog));
}

/// What is on screen after a new pattern is made for a clip.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum AfterNewPattern {
    ItsEditor,
    Arrange,
}

/// Puts a clip of a new blank pattern in a scene's cell, and gives back the pattern's name.
fn put_blank_pattern(app: &mut App, row: usize, track: &str) -> Option<String> {
    let made = app.session.document.add_blank_clip(ArrangeCell { scene: row, track });
    made.map_err(|problem| app.refuse(&problem)).ok()
}

fn edit_blank_pattern(app: &mut App, row: usize, track: &str, crumbs: Vec<String>) {
    if let Some(name) = put_blank_pattern(app, row, track) {
        app.show_page(open_clip_pattern(app, &name, crumbs, track));
    }
}

impl ArrangePage {
    pub(super) fn add_blank_pattern(&self, app: &mut App) {
        let Some(track) = self.cursor_track(app) else {
            return;
        };
        let row = self.scene_index();
        let crumbs = self.crumbs(app);
        edit_blank_pattern(app, row, &track, crumbs);
    }

    pub(super) fn put_cursor_at(&mut self, row: &str) {
        self.cursor = ArrangeGridCursor::from_text(row).unwrap_or(self.cursor);
    }

    pub(super) fn edited(
        app: &mut App,
        edit: impl FnOnce(&mut Document) -> Result<(), String>,
    ) -> bool {
        match edit(&mut app.session.document) {
            Ok(()) => true,
            Err(problem) => {
                app.refuse(&problem);
                false
            }
        }
    }

    /// Asks for the pattern of a new clip in the cell under the cursor.
    pub(super) fn add_clip(&self, app: &mut App, after: AfterNewPattern) {
        let row = self.scene_index();
        let Some(track) = self.cursor_track(app) else {
            return;
        };
        let patterns = app.session.document.patterns_for_track(&track);
        let new_pattern_choice: Option<String> = None;
        let mut picks =
            vec![PickerOption::of(messages::MSG_NEW_PATTERN_CHOICE, new_pattern_choice)];
        for pattern in &patterns {
            picks.push(PickerOption::of(pattern, Some(pattern.clone())));
        }
        let crumbs = self.crumbs(app);
        let first = 0;
        let dialog = PickerDialog::running(
            messages::MSG_PATTERN_FOR_CLIP_TITLE,
            picks,
            first,
            move |app: &mut App, pattern: &Option<String>| {
                let Some(pattern) = pattern else {
                    match after {
                        AfterNewPattern::ItsEditor => {
                            edit_blank_pattern(app, row, &track, crumbs.clone());
                        }
                        AfterNewPattern::Arrange => {
                            put_blank_pattern(app, row, &track);
                        }
                    }
                    return;
                };
                let cell = ArrangeCell { scene: row, track: &track };
                ArrangePage::edited(app, |document| document.add_clip(cell, pattern));
            },
        );
        app.show_dialog(Box::new(dialog));
    }

    pub(super) fn paste_clip(&self, app: &mut App) {
        let Some(copied) = &self.copied else { return };
        let row = self.scene_index();
        let Some(track) = self.cursor_track(app) else {
            return;
        };
        let cell = ArrangeCell { scene: row, track: &track };
        match app.session.document.paste_clip(cell, copied) {
            Ok(said) => said.into_iter().for_each(|said| app.say(&said)),
            Err(problem) => app.refuse(&problem),
        }
    }

    pub(super) fn delete_clip(&self, app: &mut App) {
        let row = self.scene_index();
        let Some(track) = self.cursor_track(app) else {
            return;
        };
        let question =
            named(messages::MSG_DELETE_CLIP_QUESTION, &[(fill::TRACK, track.as_str().into())]);
        confirm_delete(
            app,
            &question,
            Vec::new(),
            Box::new(move |app: &mut App| {
                app.session.document.remove_clip(row, &track);
                true
            }),
        );
    }
}
