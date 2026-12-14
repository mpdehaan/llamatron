// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Asks for a pattern's number of steps and its name, and shares the questions of the other whole-pattern edits.

mod munging;
mod reconfiguring;

use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::pattern::Pattern;
use llamatron_session::document::whole_pattern::{WholePattern, STEPS_RANGE};
use llamatron_strings::messages;

pub(crate) use self::munging::munge;
pub(crate) use self::reconfiguring::{load_over, reconfigure};
use crate::dialogs::rename::NameQuestion;
use crate::dialogs::{ConfirmDialog, DefaultAnswer, PromptDialog};
use crate::prelude::*;
use crate::widgets::panels::dialog::TitleKind;

pub(crate) fn change_pattern(
    app: &mut App,
    name: &str,
    change: impl FnOnce(&mut Pattern) -> Result<(), String>,
) {
    if let Err(refusal) = app.session.document.change_pattern(name, change) {
        app.refuse(&refusal);
    }
}

/// Says a refusal on the status line, or does what an edit's result goes on to do.
fn refused_or<T>(app: &mut App, result: Result<T, String>) -> Option<T> {
    result.map_err(|refusal| app.refuse(&refusal)).ok()
}

fn ask_text(app: &mut App, title: &str, value: &str, then: impl Fn(&mut App, &str) + 'static) {
    app.show_dialog(Box::new(PromptDialog::new(title, value).then(then)));
}

fn confirm(app: &mut App, title: &str, lines: Vec<String>, then: impl Fn(&mut App) + 'static) {
    let dialog =
        ConfirmDialog::new(title, lines, DefaultAnswer::Yes, TitleKind::Confirm).then(then);
    app.show_dialog(Box::new(dialog));
}

pub(crate) fn ask_steps(app: &mut App, target: &WholePattern) {
    let name = target.name.clone();
    ask_text(app, messages::MSG_STEPS_PROMPT, &target.steps.to_string(), move |app, text| {
        let Some(steps) = refused_or(app, STEPS_RANGE.whole(text, "")) else {
            return;
        };
        let question = app.session.document.shortening_question(&name, steps);
        let name = name.clone();
        let set = move |app: &mut App| {
            let set = app.session.document.set_pattern_steps(&name, steps);
            refused_or(app, set);
        };
        match question {
            Some(question) => confirm(app, &question, Vec::new(), set),
            None => set(app),
        }
    });
}

pub(crate) fn rename(app: &mut App, name: &str) {
    NameQuestion::renaming_item(
        app,
        SetSectionWords::PATTERNS,
        name,
        messages::MSG_RENAME_PATTERN_PROMPT,
    )
    .ask(app);
}
