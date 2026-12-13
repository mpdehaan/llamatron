// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Reconfigure dialog and its edits, which change a pattern's settings or load another pattern over it.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::value_error::ValueError;
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::choices::step_direction::StepDirection;
use llamatron_model::objects::pattern::{
    Pattern, DIRECTION, MAX_SCALE_LENGTH, MAX_STEP_SIZE, MIN_SCALE_LENGTH, SCALE_LENGTH, STEP_SIZE,
    TIME_SIGNATURE,
};
use llamatron_model::objects::track_type::TRACK_TYPE;
use llamatron_model::values::time_signature::TimeSignature;
use llamatron_session::document::settings::sorted_names;
use llamatron_session::drawing::text::{cell_width, padded};
use llamatron_session::music::patterns::{scales_of_pattern, shown_pattern_name};
use llamatron_strings::spoken::as_words;
use llamatron_strings::{errors, legends, messages};

use super::{ask_text, change_pattern, confirm, PatternTarget};
use crate::constants::pages;
use crate::dialogs::{typed_length, PickerDialog, PickerOption};
use crate::prelude::*;

#[derive(Clone, Copy)]
enum Reconfiguration {
    LoadOver,
    StepSize,
    TimeSignature,
    Direction,
    ScaleLength,
}

pub(crate) fn reconfigure(app: &mut App, target: &PatternTarget) {
    let mut actions = vec![
        (Reconfiguration::LoadOver, legends::MSG_LOAD_OVER_WHAT),
        (Reconfiguration::StepSize, legends::MSG_STEP_SIZE_WHAT),
        (Reconfiguration::TimeSignature, legends::MSG_TIME_SIGNATURE_WHAT),
        (Reconfiguration::Direction, legends::MSG_DIRECTION_WHAT),
    ];
    if !target.kind.is_drum() {
        actions.push((Reconfiguration::ScaleLength, legends::MSG_SCALE_LENGTH_WHAT));
    }
    let picks = actions.iter().map(|(action, option)| PickerOption::of(option, *action)).collect();
    let target = target.clone();
    let first = 0;
    let dialog = PickerDialog::running(
        messages::MSG_RECONFIGURE_TITLE,
        picks,
        first,
        move |app: &mut App, action: &Reconfiguration| apply_reconfiguration(app, &target, *action),
    );
    app.show_dialog(Box::new(dialog));
}

fn apply_reconfiguration(app: &mut App, target: &PatternTarget, action: Reconfiguration) {
    match action {
        Reconfiguration::LoadOver => load_over(app, target),
        Reconfiguration::StepSize => ask_step_size(app, &target.name),
        Reconfiguration::TimeSignature => ask_time_signature(app, &target.name),
        Reconfiguration::Direction => pick_direction(app, &target.name),
        Reconfiguration::ScaleLength => pick_scale_length(app, &target.name),
    }
}

pub(super) fn other_pattern_names(app: &App, name: &str) -> Vec<String> {
    let names: Vec<String> = app
        .session
        .document
        .setlist()
        .items(SetSectionWords::PATTERNS)
        .iter()
        .map(|(each, _)| each.clone())
        .filter(|each| each != name)
        .collect();
    sorted_names(&names)
}

fn has_notes(app: &App, name: &str) -> bool {
    app.session.document.setlist().pattern(name).is_some_and(Pattern::has_note_steps)
}

/// Asks which pattern of the same kind to load over a pattern.
pub(crate) fn load_over(app: &mut App, target: &PatternTarget) {
    let mut others = other_pattern_names(app, &target.name);
    let setlist = app.session.document.setlist();
    let is_of_kind = |name: &str| {
        let other = setlist.pattern(name);
        other.is_some_and(|other| other.get(&TRACK_TYPE) == target.kind)
    };
    others.retain(|name| is_of_kind(name));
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
    if !has_notes(app, name) {
        load_pattern_over(app, name, other);
        return;
    }
    let shown = shown_pattern_name(name);
    let words = [(fill::NAME, shown.as_str().into()), (fill::OTHER, other.into())];
    let question = named(messages::MSG_LOAD_OVER_QUESTION, &words);
    let (name, other) = (name.to_string(), other.to_string());
    confirm(app, &question, Vec::new(), move |app| {
        load_pattern_over(app, &name, &other);
    });
}

fn load_pattern_over(app: &mut App, name: &str, other: &str) {
    let setlist = app.session.document.setlist();
    let scales = scales_of_pattern(setlist, app.session.document.song(), other);
    let is_drum = setlist.pattern(other).is_some_and(Pattern::is_drum);
    let scale = scales.first().filter(|_| !is_drum);
    let loaded = app.session.document.load_over(name, other, scale.map(String::as_str));
    if let Err(problem) = loaded {
        app.refuse(&problem);
    }
    app.cursor_to(pages::TOP);
}

#[derive(Clone, Copy)]
struct LengthPrompt<'a> {
    title: &'a str,
    current: &'a str,
    most: Rational,
}

fn ask_length(
    app: &mut App,
    prompt: LengthPrompt<'_>,
    then: impl Fn(&mut App, Option<Rational>) + 'static,
) {
    let LengthPrompt { title, current, most } = prompt;
    ask_text(app, title, current, move |app, text| {
        if text.trim().is_empty() {
            then(app, None);
            return;
        }
        if let Some(length) = typed_length(app, text, most) {
            then(app, Some(length));
        }
    });
}

fn ask_step_size(app: &mut App, name: &str) {
    let pattern = app.session.document.setlist().pattern(name);
    let current = pattern.and_then(|pattern| pattern.own(&STEP_SIZE));
    let current = current.map(|size| size.to_string()).unwrap_or_default();
    let name = name.to_string();
    let prompt = LengthPrompt {
        title: messages::MSG_STEP_SIZE_PROMPT,
        current: &current,
        most: Rational::whole(MAX_STEP_SIZE as i128),
    };
    ask_length(app, prompt, move |app, length| {
        change_pattern(app, &name, |pattern| {
            pattern.set(&STEP_SIZE, length).map_err(ValueError::into_message)
        });
    });
}

fn ask_time_signature(app: &mut App, name: &str) {
    let pattern = app.session.document.setlist().pattern(name);
    let current = pattern.and_then(|pattern| pattern.own(&TIME_SIGNATURE));
    let current = current.map(|signature| signature.to_text()).unwrap_or_default();
    let name = name.to_string();
    ask_text(app, messages::MSG_TIME_SIGNATURE_PROMPT, &current, move |app, text| {
        let text = text.trim();
        let value = if text.is_empty() {
            None
        } else if let Ok(signature) = TimeSignature::from_text(text) {
            Some(signature)
        } else {
            use llamatron_model::values::tables::time_signature::{
                MAX_BEATS, MIN_BEATS, UNITS_LISTED,
            };
            app.refuse(&named(
                errors::ERR_TYPED_NOT_A_TIME_SIGNATURE,
                &[
                    (fill::TEXT, text.into()),
                    (fill::LOWEST, MIN_BEATS.into()),
                    (fill::HIGHEST, MAX_BEATS.into()),
                    (fill::UNITS, UNITS_LISTED.into()),
                ],
            ));
            return;
        };
        change_pattern(app, &name, |pattern| {
            pattern.set(&TIME_SIGNATURE, value).map_err(ValueError::into_message)
        });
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
            // The direction a pattern plays when it leaves it out is left out, as a file never writes it.
            let chosen = Some(*direction).filter(|chosen| *chosen != DIRECTION.default_value());
            change_pattern(app, &name, |pattern| {
                pattern.set(&DIRECTION, chosen).map_err(ValueError::into_message)
            });
        },
    );
    app.show_dialog(Box::new(dialog));
}

fn pick_scale_length(app: &mut App, name: &str) {
    let lengths: Vec<i64> = (MIN_SCALE_LENGTH..=MAX_SCALE_LENGTH).collect();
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
            let length = *length;
            change_pattern(app, &name, |pattern| {
                pattern.set(&SCALE_LENGTH, length).map_err(ValueError::into_message)
            });
        },
    );
    app.show_dialog(Box::new(dialog));
}
