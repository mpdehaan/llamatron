// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pattern editor's whole-pattern keys: S asks for the number of steps, N renames the
//! pattern, R reconfigures it (load over, step size, time signature, drum, direction, rename, scale length) and M munges
//! it, rearranging, copying, clearing and reshaping its steps. Each answers through the editor's cursor request: a step to
//! put the cursor on, or the top of the rows view.

mod munging;
mod reconfiguring;

use llamatron_math::Rational;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::schema::tables::file_format::Section;
use llamatron_model::schema::tables::limits::{MAX_STEPS, MIN_STEPS};
use llamatron_names::fill;
use llamatron_strings::{errors, messages, named};

pub use self::munging::munge;
pub use self::reconfiguring::reconfigure;
use crate::dialogs::rename::ask_rename;
use crate::dialogs::{typed_integer, Answer, ConfirmDialog, OpensOn, PromptDialog};
use crate::document::uses::counted;
use crate::page_core::app::App;
use crate::widgets::panels::dialog::Asks;

/// The fewest steps a pattern is rolled or split into.
const FIRST_ROLL: usize = 1;

/// How many steps each new pattern of a split has unless told otherwise, and how many of their names a split lists.
const SPLIT_STEPS: usize = 16;
const SPLIT_NAMES_SHOWN: usize = 8;

/// Voice leading moves a chord toward the chord before it, so a pattern needs this many chords.
const FEWEST_CHORDS_TO_LEAD: usize = 2;

/// The fewest steps a pattern is reversed, pivoted or randomized from, and the doubling a mirror and a stretch make.
const FEWEST_STEPS: usize = 2;
const DOUBLED: usize = 2;

/// Where the editor is: its pattern, the cursor's step, and what the pattern's notes are measured against.
#[derive(Clone)]
pub struct Place {
    pub name: String,
    pub step: usize,
    pub steps: usize,
    pub drum: bool,
    pub default_octave: i64,
    /// How many notes the scale the pattern is known to play under has, or None where no one scale is known.
    pub scale_size: Option<i64>,
    /// The editor's step length, which dividing long notes measures their gates by.
    pub step_size: Rational,
}

/// Change a pattern of the set by its name, as one edit, saying on the status line why where it refuses.
pub fn change_pattern(
    app: &mut App,
    name: &str,
    change: impl FnOnce(&mut Pattern) -> Result<(), String>,
) {
    let mut refusal = None;
    app.document.change_set(|setlist| {
        if let Some(pattern) = setlist.get_pattern_mut(name) {
            if let Err(problem) = change(pattern) {
                refusal = Some(problem);
            }
        }
    });
    if let Some(refusal) = refusal {
        app.refuse(&refusal);
    }
}

/// Ask for a line of text and hand on what was typed.
fn ask_text(app: &mut App, title: &str, value: &str, then: impl Fn(&mut App, &str) + 'static) {
    let dialog =
        PromptDialog::new(title, value).then(Box::new(move |app: &mut App, answer: &Answer| {
            if let Answer::Typed(text) = answer {
                then(app, text);
            }
        }));
    app.show_dialog(Box::new(dialog));
}

/// Ask YES or NO, and do something on YES alone.
fn confirm(app: &mut App, title: &str, lines: Vec<String>, then: impl Fn(&mut App) + 'static) {
    let dialog = ConfirmDialog::new(title, lines, OpensOn::Yes, Asks::ToConfirm)
        .then(Box::new(move |app: &mut App, _: &Answer| then(app)));
    app.show_dialog(Box::new(dialog));
}

/// S: ask for the number of steps, asking first where steps that hold anything would go.
pub fn ask_steps(app: &mut App, place: &Place) {
    let name = place.name.clone();
    ask_text(
        app,
        messages::MSG_STEPS_PROMPT,
        &place.steps.to_string(),
        move |app, text| {
            let Some(steps) = typed_integer(app, text) else {
                return;
            };
            if !(MIN_STEPS..=MAX_STEPS).contains(&steps) {
                app.refuse(&named(
                    errors::ERR_STEPS_OUT_OF_RANGE,
                    &[
                        (fill::LOW, MIN_STEPS.into()),
                        (fill::HIGH, MAX_STEPS.into()),
                    ],
                ));
                return;
            }
            let lost = app
                .document
                .get_setlist()
                .get_pattern(&name)
                .map_or(0, |pattern| {
                    pattern.steps_with_anything_from(steps as usize)
                });
            let name = name.clone();
            let set = move |app: &mut App| {
                change_pattern(app, &name, |pattern| {
                    pattern
                        .set_steps(steps as i128)
                        .map_err(|problem| problem.message)
                });
            };
            if lost > 0 {
                confirm(
                    app,
                    &counted(lost, messages::MSG_SHORTEN_QUESTION),
                    Vec::new(),
                    set,
                );
            } else {
                set(app);
            }
        },
    );
}

/// N, and Reconfigure's rename: ask for the pattern's new name, which every clip and chain naming it follows.
pub fn rename(app: &mut App, name: &str) {
    ask_rename(
        app,
        Section::PATTERNS,
        name,
        messages::MSG_RENAME_PATTERN_PROMPT,
    );
}
