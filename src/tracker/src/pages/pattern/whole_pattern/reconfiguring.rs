// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Reconfigure dialog, which offers the session's reconfigurations of a pattern, and Load over.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet;
use llamatron_model::objects::choices::step_direction::StepDirection;
use llamatron_model::objects::pattern::{DIRECTION, SCALE_LENGTH, STEP_SIZE, TIME_SIGNATURE};
use llamatron_session::document::whole_pattern::{scale_lengths, Reconfiguration, WholePattern};
use llamatron_session::drawing::text::{cell_width, padded};
use llamatron_session::music::patterns::shown_pattern_name;
use llamatron_strings::spoken::as_words;
use llamatron_strings::{errors, messages};

use super::{ask_text, confirm, refused_or};
use crate::constants::pages;
use crate::dialogs::{PickerDialog, PickerOption};
use crate::prelude::*;

pub(crate) fn reconfigure(app: &mut App, target: &WholePattern) {
    let picks = Reconfiguration::offered(target.kind)
        .into_iter()
        .map(|choice| PickerOption::of(choice.label(), choice))
        .collect();
    let target = target.clone();
    let first = 0;
    let dialog = PickerDialog::running(
        messages::MSG_RECONFIGURE_TITLE,
        picks,
        first,
        move |app: &mut App, choice: &Reconfiguration| apply_reconfiguration(app, &target, *choice),
    );
    app.show_dialog(Box::new(dialog));
}

fn apply_reconfiguration(app: &mut App, target: &WholePattern, choice: Reconfiguration) {
    match choice {
        Reconfiguration::LoadOver => load_over(app, target),
        Reconfiguration::StepSize => ask_step_size(app, &target.name),
        Reconfiguration::TimeSignature => ask_time_signature(app, &target.name),
        Reconfiguration::Direction => pick_direction(app, &target.name),
        Reconfiguration::ScaleLength => pick_scale_length(app, &target.name),
    }
}

/// Asks which pattern of the same kind to load over a pattern.
pub(crate) fn load_over(app: &mut App, target: &WholePattern) {
    let others = app.session.document.patterns_to_load_over(&target.name);
    if others.is_empty() {
        app.refuse(errors::ERR_NO_OTHER_PATTERNS);
        return;
    }
    let name = target.name.clone();
    let shown = shown_pattern_name(&name);
    let title = named(messages::MSG_LOAD_OVER_CHOICE_TITLE, &[(fill::NAME, shown.as_str().into())]);
    let first = 0;
    let picks = PickerOption::names(&others);
    let dialog =
        PickerDialog::running(&title, picks, first, move |app: &mut App, other: &String| {
            confirm_load_over(app, &name, other);
        });
    app.show_dialog(Box::new(dialog));
}

/// Loads a pattern over another, after asking if the other has notes.
fn confirm_load_over(app: &mut App, name: &str, other: &str) {
    let question = app.session.document.load_over_question(name, other);
    let (name, other) = (name.to_string(), other.to_string());
    let load = move |app: &mut App| {
        let loaded = app.session.document.load_pattern_over(&name, &other);
        refused_or(app, loaded);
        app.cursor_to(pages::TOP);
    };
    match question {
        Some(question) => confirm(app, &question, Vec::new(), load),
        None => load(app),
    }
}

fn ask_step_size(app: &mut App, name: &str) {
    let pattern = app.session.document.setlist().pattern(name);
    let current = pattern.and_then(|pattern| pattern.own(&STEP_SIZE));
    let current = current.map(|size| size.to_string()).unwrap_or_default();
    let name = name.to_string();
    ask_text(app, messages::MSG_STEP_SIZE_PROMPT, &current, move |app, text| {
        let typed = app.session.document.type_step_size(&name, text);
        refused_or(app, typed);
    });
}

fn ask_time_signature(app: &mut App, name: &str) {
    let pattern = app.session.document.setlist().pattern(name);
    let current = pattern.and_then(|pattern| pattern.own(&TIME_SIGNATURE));
    let current = current.map(|signature| signature.to_text()).unwrap_or_default();
    let name = name.to_string();
    ask_text(app, messages::MSG_TIME_SIGNATURE_PROMPT, &current, move |app, text| {
        let typed = app.session.document.type_time_signature(&name, text);
        refused_or(app, typed);
    });
}
fn direction_choices() -> Vec<String> {
    let rows: Vec<(String, &str)> = StepDirection::ALL
        .iter()
        .map(|direction| (as_words(direction.word()), direction.description()))
        .collect();
    let widest = rows.iter().map(|(name, _)| cell_width(name)).max().unwrap_or(0);
    rows.iter()
        .map(|(name, said)| {
            let padded = padded(name, widest);
            named(
                marks::MSG_COLUMN_LINE,
                &[(fill::NAME, padded.as_str().into()), (fill::DESCRIPTION, (*said).into())],
            )
            .trim_end()
            .to_string()
        })
        .collect()
}

fn pick_direction(app: &mut App, name: &str) {
    let pattern = app.session.document.setlist().pattern(name);
    let current = pattern.map_or(DIRECTION.default_value(), |pattern| pattern.get(&DIRECTION));
    let index = current.index();
    let name = name.to_string();
    let mut picks = Vec::new();
    for (shown, direction) in direction_choices().iter().zip(StepDirection::ALL) {
        picks.push(PickerOption::of(shown, *direction));
    }
    let dialog = PickerDialog::running(
        messages::MSG_PLAY_DIRECTION_TITLE,
        picks,
        index,
        move |app: &mut App, direction: &StepDirection| {
            let set = app.session.document.set_pattern_direction(&name, *direction);
            refused_or(app, set);
        },
    );
    app.show_dialog(Box::new(dialog));
}

fn pick_scale_length(app: &mut App, name: &str) {
    let lengths = scale_lengths();
    let pattern = app.session.document.setlist().pattern(name);
    let current = pattern.and_then(|pattern| pattern.own(&SCALE_LENGTH));
    let index = current
        .and_then(|current| lengths.iter().position(|length| *length == current))
        .map_or(0, |index| index + 1);
    let any_length: Option<i64> = None;
    let mut picks = vec![PickerOption::of(marks::MSG_ANY_SCALE_LENGTH, any_length)];
    for length in &lengths {
        picks.push(PickerOption::of(&length.to_string(), Some(*length)));
    }
    let name = name.to_string();
    let dialog = PickerDialog::running(
        messages::MSG_SCALE_LENGTH_TITLE,
        picks,
        index,
        move |app: &mut App, length: &Option<i64>| {
            let set = app.session.document.set_pattern_scale_length(&name, *length);
            refused_or(app, set);
        },
    );
    app.show_dialog(Box::new(dialog));
}
