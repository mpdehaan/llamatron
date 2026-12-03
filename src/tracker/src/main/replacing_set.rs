// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Opens another set or starts a new one, asking first if there are unsaved changes.

use llamatron_strings::messages;

use crate::dialogs::{Answer, ConfirmDialog, OpensOn};
use crate::document::Document;
use crate::page_core::app::App;
use crate::pages::set::open_page::OpenPage;
use crate::preferences::track_instrument::for_new_track;
use crate::widgets::panels::dialog::TitleKind;

pub(super) fn open_set(app: &mut App) {
    confirm_if_unsaved(app, |app: &mut App| {
        let page = OpenPage::new(app);
        app.show_page(Box::new(page));
    });
}

pub(super) fn new_set(app: &mut App) {
    confirm_if_unsaved(app, |app: &mut App| {
        let instrument =
            |drum: bool| for_new_track(&app.preferences, app.fluidsynth_installed, drum);
        let for_a_notes_track = false;
        let for_a_drum_track = true;
        let main = instrument(for_a_notes_track);
        let drum = instrument(for_a_drum_track);
        match Document::new_set(main, drum) {
            Ok(document) => {
                app.document = document;
                app.say(messages::MSG_STARTED_NEW);
            }
            Err(problem) => app.refuse(&problem),
        }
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
        OpensOn::Yes,
        TitleKind::Confirm,
    );
    let question = question.then(Box::new(move |app: &mut App, _answer: &Answer| then(app)));
    app.show_dialog(Box::new(question));
}
