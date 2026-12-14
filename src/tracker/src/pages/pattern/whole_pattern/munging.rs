// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Munge dialog, which lists the session's munges by group and asks the number or the pattern a munge takes.

use llamatron_session::document::munging::{
    AnsweredMunge, Munge, MungeAnswer, MungeDone, MungeQuestion,
};
use llamatron_session::document::whole_pattern::WholePattern;
use llamatron_strings::messages;

use super::{ask_text, refused_or};
use crate::dialogs::grouped_choice::{Group, GroupedPickerDialog};
use crate::dialogs::{MessageDialog, PickerDialog, PickerOption};
use crate::prelude::*;

pub(crate) fn munge(app: &mut App, target: &WholePattern) {
    let groups = Munge::groups().into_iter().map(|(heading, munges)| Group {
        heading: heading.to_string(),
        picks: munges.into_iter().map(|munge| PickerOption::of(munge.label(), munge)).collect(),
    });
    let target = target.clone();
    let opened = app.view.open_munge_groups.clone();
    app.show_dialog(Box::new(GroupedPickerDialog::new(
        messages::MSG_MUNGE_TITLE,
        groups.collect(),
        opened,
        move |app: &mut App, munge: &Munge| ask_munge(app, &target, *munge),
    )));
}

/// Asks what a munge takes, then makes it.
fn ask_munge(app: &mut App, target: &WholePattern, munge: Munge) {
    let question = app.session.document.munge_question(target, munge);
    let Some(question) = refused_or(app, question) else {
        return;
    };
    let target = target.clone();
    match question {
        MungeQuestion::Nothing => make_munge(app, &target, munge, &MungeAnswer::Nothing),
        MungeQuestion::Number(number) => {
            let initial = number.initial.map(|initial| initial.to_string()).unwrap_or_default();
            ask_text(app, number.title, &initial, move |app, text| {
                if let Some(typed) = refused_or(app, number.range.whole(text, "")) {
                    make_munge(app, &target, munge, &MungeAnswer::Number(typed));
                }
            });
        }
        MungeQuestion::Pattern { title, names } => {
            let picks = PickerOption::names(&names);
            let first = 0;
            let dialog =
                PickerDialog::running(title, picks, first, move |app: &mut App, other: &String| {
                    make_munge(app, &target, munge, &MungeAnswer::Pattern(other.clone()));
                });
            app.show_dialog(Box::new(dialog));
        }
    }
}

/// Makes a munge: the cursor stays on its note, and a split's new patterns are named in a dialog.
fn make_munge(app: &mut App, target: &WholePattern, munge: Munge, answer: &MungeAnswer) {
    let session = &mut app.session;
    let answered = AnsweredMunge { munge, answer: answer.clone() };
    let made = session.document.munge(target, &answered, &mut session.random);
    let Some(MungeDone { step, message }) = refused_or(app, made) else {
        return;
    };
    if let Some(step) = step {
        app.cursor_to(&step.to_string());
    }
    if let Some(message) = message {
        app.show_dialog(Box::new(MessageDialog::new(messages::MSG_SPLIT_TITLE, vec![message])));
    }
}
