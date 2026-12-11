// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Opens another set or starts a new one, asking first if there are unsaved changes.

use llamatron_strings::messages;

use crate::dialogs::{ConfirmDialog, DefaultAnswer, DialogAnswer};
use crate::document::Document;
use crate::pages::set::open_page::OpenPage;
use crate::prelude::*;
use crate::widgets::panels::dialog::TitleKind;

pub(super) fn open_set(app: &mut App) {
    if app.is_drafting() {
        app.refuse(messages::MSG_DRAFT_HELD);
        return;
    }
    confirm_if_unsaved(app, |app: &mut App| {
        let page = OpenPage::new(app);
        app.show_page(Box::new(page));
    });
}

pub(super) fn new_set(app: &mut App) {
    if app.is_drafting() {
        app.refuse(messages::MSG_DRAFT_HELD);
        return;
    }
    confirm_if_unsaved(app, |app: &mut App| match Document::new_set() {
        Ok(document) => {
            app.document = document;
            app.say(messages::MSG_STARTED_NEW);
        }
        Err(problem) => app.refuse(&problem),
    });
}

fn confirm_if_unsaved(app: &mut App, then: impl Fn(&mut App) + 'static) {
    if !app.document.is_dirty() {
        then(app);
        return;
    }
    let messages = vec![messages::MSG_UNSAVED_CONTINUE.to_string()];
    let question = ConfirmDialog::new(
        messages::MSG_UNSAVED_TITLE,
        messages,
        DefaultAnswer::Yes,
        TitleKind::Confirm,
    );
    let question = question.then(Box::new(move |app: &mut App, _answer: &DialogAnswer| then(app)));
    app.show_dialog(Box::new(question));
}
