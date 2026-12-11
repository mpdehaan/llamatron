// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Asks for a pattern's number of steps and its name, and shares the questions of the other whole-pattern edits.

mod munging;
mod reconfiguring;

use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::uses::counted;
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::schema::tables::limits::{MAX_STEPS, MIN_STEPS};
use llamatron_strings::{errors, messages};

pub use self::munging::munge;
pub use self::reconfiguring::{load_over, reconfigure};
use crate::dialogs::rename::NameQuestion;
use crate::dialogs::{typed_integer, ConfirmDialog, DefaultAnswer, DialogAnswer, PromptDialog};
use crate::prelude::*;
use crate::widgets::panels::dialog::TitleKind;

const MIN_ROLL: usize = 1;

const SPLIT_STEPS: usize = 16;
const MAX_LISTED_SPLITS: usize = 8;

const MIN_CHORDS_TO_LEAD: usize = 2;

const MIN_STEPS_TO_REORDER: usize = 2;
const DOUBLED: usize = 2;

#[derive(Clone)]
pub struct PatternTarget {
    pub name: String,
    pub step: usize,
    pub steps: usize,
    pub kind: TrackType,
    pub default_octave: i64,
    pub scale_size: Option<i64>,
    pub step_size: Rational,
}

pub fn change_pattern(
    app: &mut App,
    name: &str,
    change: impl FnOnce(&mut Pattern) -> Result<(), String>,
) {
    let mut refusal = None;
    app.document.change_set(|setlist| {
        if let Some(pattern) = setlist.pattern_mut(name) {
            if let Err(problem) = change(pattern) {
                refusal = Some(problem);
            }
        }
    });
    if let Some(refusal) = refusal {
        app.refuse(&refusal);
    }
}

fn ask_text(app: &mut App, title: &str, value: &str, then: impl Fn(&mut App, &str) + 'static) {
    let dialog = PromptDialog::new(title, value).then(Box::new(
        move |app: &mut App, answer: &DialogAnswer| {
            if let DialogAnswer::Typed(text) = answer {
                then(app, text);
            }
        },
    ));
    app.show_dialog(Box::new(dialog));
}

fn confirm(app: &mut App, title: &str, lines: Vec<String>, then: impl Fn(&mut App) + 'static) {
    let dialog = ConfirmDialog::new(title, lines, DefaultAnswer::Yes, TitleKind::Confirm)
        .then(Box::new(move |app: &mut App, _: &DialogAnswer| then(app)));
    app.show_dialog(Box::new(dialog));
}

pub fn ask_steps(app: &mut App, target: &PatternTarget) {
    let name = target.name.clone();
    ask_text(app, messages::MSG_STEPS_PROMPT, &target.steps.to_string(), move |app, text| {
        let Some(steps) = typed_integer(app, text) else {
            return;
        };
        if !(MIN_STEPS..=MAX_STEPS).contains(&steps) {
            app.refuse(&named(
                errors::ERR_STEPS_OUT_OF_RANGE,
                &[(fill::LOW, MIN_STEPS.into()), (fill::HIGH, MAX_STEPS.into())],
            ));
            return;
        }
        let lost = app
            .document
            .setlist()
            .pattern(&name)
            .map_or(0, |pattern| pattern.steps_with_anything_from(steps as usize));
        let name = name.clone();
        let set = move |app: &mut App| {
            change_pattern(app, &name, |pattern| {
                pattern.set_steps(steps as i128).map_err(|problem| problem.refusal.into_message())
            });
        };
        if lost > 0 {
            confirm(app, &counted(lost, messages::MSG_SHORTEN_QUESTION), Vec::new(), set);
        } else {
            set(app);
        }
    });
}

pub fn rename(app: &mut App, name: &str) {
    NameQuestion::renaming_item(
        app,
        SetSectionWords::PATTERNS,
        name,
        messages::MSG_RENAME_PATTERN_PROMPT,
    )
    .ask(app);
}
