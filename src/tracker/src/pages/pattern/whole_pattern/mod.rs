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

pub(crate) use self::munging::munge;
pub(crate) use self::reconfiguring::{load_over, reconfigure};
use crate::dialogs::rename::NameQuestion;
use crate::dialogs::{ConfirmDialog, DefaultAnswer, IntegerRange, PromptDialog};
use crate::prelude::*;
use crate::widgets::panels::dialog::TitleKind;

const MIN_ROLL: usize = 1;

const SPLIT_STEPS: usize = 16;
const MAX_LISTED_SPLITS: usize = 8;

const MIN_CHORDS_TO_LEAD: usize = 2;

const MIN_STEPS_TO_REORDER: usize = 2;
const DOUBLED: usize = 2;

#[derive(Clone)]
pub(crate) struct PatternTarget {
    pub(crate) name: String,
    pub(crate) step: usize,
    pub(crate) steps: usize,
    pub(crate) kind: TrackType,
    pub(crate) default_octave: i64,
    pub(crate) scale_size: Option<i64>,
    pub(crate) step_size: Rational,
}

pub(crate) fn change_pattern(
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
    app.show_dialog(Box::new(PromptDialog::new(title, value).then(then)));
}

fn confirm(app: &mut App, title: &str, lines: Vec<String>, then: impl Fn(&mut App) + 'static) {
    let dialog =
        ConfirmDialog::new(title, lines, DefaultAnswer::Yes, TitleKind::Confirm).then(then);
    app.show_dialog(Box::new(dialog));
}

pub(crate) fn ask_steps(app: &mut App, target: &PatternTarget) {
    let name = target.name.clone();
    let range = IntegerRange::refused_as(MIN_STEPS, MAX_STEPS, errors::ERR_STEPS_OUT_OF_RANGE);
    ask_text(app, messages::MSG_STEPS_PROMPT, &target.steps.to_string(), move |app, text| {
        let Some(steps) = range.typed(app, text) else {
            return;
        };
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

pub(crate) fn rename(app: &mut App, name: &str) {
    NameQuestion::renaming_item(
        app,
        SetSectionWords::PATTERNS,
        name,
        messages::MSG_RENAME_PATTERN_PROMPT,
    )
    .ask(app);
}
