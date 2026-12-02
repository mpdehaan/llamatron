// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reconfiguring a pattern: loading another over it, its step size, its time signature, whether it is a drum
//! pattern, its direction and the length of the scale it is written for.

use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::schema::tables::file_format::{Section, DIRECTIONS};
use llamatron_model::schema::tables::limits::{MAX_SCALE_LENGTH, MAX_STEP_SIZE, MIN_SCALE_LENGTH};
use llamatron_model::values::time_signature::TimeSignature;
use llamatron_names::{file_format, fill, page_names};
use llamatron_strings::spoken::as_words;
use llamatron_strings::{errors, labels, legends, marks, messages, named};

use super::{ask_text, change_pattern, confirm, rename, Place};
use crate::dialogs::{typed_length, ChoiceDialog, Pick};
use crate::document::settings::sorted_names;
use crate::music::patterns::shown_pattern_name;
use crate::page_core::app::App;
use crate::screen::text::{cell_width, padded};

/// The whole-pattern actions Reconfigure offers, in the order it lists them.
#[derive(Clone, Copy)]
enum Reconfiguring {
    LoadOver,
    StepSize,
    TimeSignature,
    Drum,
    Direction,
    Rename,
    ScaleLength,
}

/// R: offer the whole-pattern actions in one dialog, and run the chosen one, which may ask on in a dialog of its own; the
/// scale length is offered only for a pattern that is not a drum pattern.
pub fn reconfigure(app: &mut App, place: &Place) {
    let drum_switch = if place.drum {
        legends::MSG_DRUM_OFF_WHAT
    } else {
        legends::MSG_DRUM_ON_WHAT
    };
    let mut actions = vec![
        (Reconfiguring::LoadOver, legends::MSG_LOAD_OVER_WHAT),
        (Reconfiguring::StepSize, legends::MSG_STEP_SIZE_WHAT),
        (
            Reconfiguring::TimeSignature,
            legends::MSG_TIME_SIGNATURE_WHAT,
        ),
        (Reconfiguring::Drum, drum_switch),
        (Reconfiguring::Direction, legends::MSG_DIRECTION_WHAT),
        (Reconfiguring::Rename, legends::What::RENAME),
    ];
    if !place.drum {
        actions.push((Reconfiguring::ScaleLength, legends::MSG_SCALE_LENGTH_WHAT));
    }
    let picks = actions
        .iter()
        .map(|(action, option)| Pick::of(option, *action))
        .collect();
    let place = place.clone();
    let first = 0;
    let dialog = ChoiceDialog::running(
        messages::MSG_RECONFIGURE_TITLE,
        picks,
        first,
        move |app: &mut App, action: &Reconfiguring| reconfigure_as(app, &place, *action),
    );
    app.show_dialog(Box::new(dialog));
}

/// Run one of the whole-pattern actions.
fn reconfigure_as(app: &mut App, place: &Place, action: Reconfiguring) {
    match action {
        Reconfiguring::LoadOver => load_over(app, place),
        Reconfiguring::StepSize => ask_step_size(app, &place.name),
        Reconfiguring::TimeSignature => ask_time_signature(app, &place.name),
        Reconfiguring::Drum => toggle_drum(app, place),
        Reconfiguring::Direction => pick_direction(app, &place.name),
        Reconfiguring::Rename => rename(app, &place.name),
        Reconfiguring::ScaleLength => pick_scale_length(app, &place.name),
    }
}

/// The names of the set's other patterns, sorted, which Load over and the munges taking another's steps offer.
pub(super) fn other_pattern_names(app: &App, name: &str) -> Vec<String> {
    let names: Vec<String> = app
        .document
        .get_setlist()
        .items(Section::PATTERNS)
        .iter()
        .map(|(each, _)| each.clone())
        .filter(|each| each != name)
        .collect();
    sorted_names(&names)
}

/// Whether a pattern of the set has any notes.
fn has_notes(app: &App, name: &str) -> bool {
    app.document
        .get_setlist()
        .get_pattern(name)
        .is_some_and(Pattern::has_note_steps)
}

/// Replace the pattern's contents with a copy of another's, asking first where the pattern has notes.
fn load_over(app: &mut App, place: &Place) {
    let others = other_pattern_names(app, &place.name);
    if others.is_empty() {
        app.refuse(errors::ERR_NO_OTHER_PATTERNS);
        return;
    }
    let name = place.name.clone();
    let shown = shown_pattern_name(&name);
    let title = named(
        messages::MSG_LOAD_OVER_CHOICE_TITLE,
        &[(fill::NAME, shown.as_str().into())],
    );
    let first = 0;
    let picks = Pick::names(&others);
    let dialog = ChoiceDialog::running(
        &title,
        picks,
        first,
        move |app: &mut App, other: &String| {
            let other = other.clone();
            let name = name.clone();
            let load = {
                let (name, other) = (name.clone(), other.clone());
                move |app: &mut App| {
                    if let Err(problem) = app.document.load_over(&name, &other) {
                        app.refuse(&problem);
                    }
                    app.cursor_to(page_names::TOP);
                }
            };
            if has_notes(app, &name) {
                let question = named(
                    messages::MSG_LOAD_OVER_QUESTION,
                    &[
                        (fill::NAME, name.as_str().into()),
                        (fill::OTHER, other.as_str().into()),
                    ],
                );
                confirm(app, &question, Vec::new(), load);
            } else {
                load(app);
            }
        },
    );
    app.show_dialog(Box::new(dialog));
}

/// A length a question asks for: the question's title, the length as written now, and the longest it takes.
#[derive(Clone, Copy)]
struct LengthAsked<'a> {
    title: &'a str,
    current: &'a str,
    most: Rational,
}

/// Ask for a length, a whole number or a fraction such as 5/16, blank for none, and hand it on where it is in range.
fn ask_length(
    app: &mut App,
    asked: LengthAsked<'_>,
    then: impl Fn(&mut App, Option<String>) + 'static,
) {
    let LengthAsked {
        title,
        current,
        most,
    } = asked;
    ask_text(app, title, current, move |app, text| {
        if text.trim().is_empty() {
            then(app, None);
            return;
        }
        if let Some(length) = typed_length(app, text, most) {
            then(app, Some(length.to_string()));
        }
    });
}

/// A pattern's own setting as written, or blank.
fn written(app: &App, name: &str, setting: &str) -> String {
    app.document
        .get_setlist()
        .get_pattern(name)
        .and_then(|pattern| pattern.get_written(setting))
        .map(|value| {
            value
                .as_str()
                .map_or_else(|| value.as_written(), str::to_string)
        })
        .unwrap_or_default()
}

/// Ask for the pattern's own step size, blank to take the set's.
fn ask_step_size(app: &mut App, name: &str) {
    let current = written(app, name, file_format::SetlistSetting::STEP_SIZE);
    let name = name.to_string();
    let asked = LengthAsked {
        title: messages::MSG_STEP_SIZE_PROMPT,
        current: &current,
        most: Rational::whole(MAX_STEP_SIZE as i128),
    };
    ask_length(app, asked, move |app, length| {
        let value = length.map(|length| Data::text(&length));
        change_pattern(app, &name, |pattern| {
            pattern.set_written(file_format::SetlistSetting::STEP_SIZE, value);
            Ok(())
        });
    });
}

/// Ask for the pattern's own time signature, written such as 6/8, blank to take the song's.
fn ask_time_signature(app: &mut App, name: &str) {
    let current = written(app, name, file_format::SongSetting::TIME_SIGNATURE);
    let name = name.to_string();
    ask_text(
        app,
        messages::MSG_TIME_SIGNATURE_PROMPT,
        &current,
        move |app, text| {
            let text = text.trim();
            let value = if text.is_empty() {
                None
            } else if TimeSignature::from_text(text).is_ok() {
                Some(Data::text(text))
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
                pattern.set_written(file_format::SongSetting::TIME_SIGNATURE, value);
                Ok(())
            });
        },
    );
}

/// Switch between a drum and a note pattern, always asking first, since the rows change and any notes go.
fn toggle_drum(app: &mut App, place: &Place) {
    let drum = !place.drum;
    let what = if drum {
        legends::MSG_LETTERS_WHAT
    } else {
        legends::MSG_DEGREES_WHAT
    };
    let question = if has_notes(app, &place.name) {
        messages::MSG_CHANGE_TYPE_QUESTION
    } else {
        messages::MSG_CHANGE_TYPE_EMPTY_QUESTION
    };
    let lines = vec![named(question, &[(fill::WHAT, what.into())])];
    let name = place.name.clone();
    confirm(app, messages::MSG_CHANGE_TYPE_TITLE, lines, move |app| {
        change_pattern(app, &name, |pattern| {
            pattern.set_drum(drum);
            Ok(())
        });
        app.cursor_to(page_names::TOP);
    });
}

/// Each direction in words beside what it does, lined up for a picker.
fn direction_choices() -> Vec<String> {
    let rows: Vec<(String, &str)> = DIRECTIONS
        .iter()
        .map(|name| {
            let said = labels::MSG_DIRECTION_NAMES
                .iter()
                .find(|(each, _)| each == name)
                .map_or("", |(_, said)| *said);
            (as_words(name), said)
        })
        .collect();
    let widest = rows
        .iter()
        .map(|(name, _)| cell_width(name))
        .max()
        .unwrap_or(0);
    rows.iter()
        .map(|(name, said)| {
            let padded = padded(name, widest);
            named(
                marks::MSG_COLUMN_LINE,
                &[
                    (fill::NAME, padded.as_str().into()),
                    (fill::DESCRIPTION, (*said).into()),
                ],
            )
            .trim_end()
            .to_string()
        })
        .collect()
}

/// Ask which way the pattern plays, opening on its own.
fn pick_direction(app: &mut App, name: &str) {
    let current = app
        .document
        .get_setlist()
        .get_pattern(name)
        .and_then(|pattern| pattern.get_written(file_format::ClipSlotSetting::DIRECTION))
        .and_then(Data::as_str)
        .unwrap_or(DIRECTIONS[0])
        .to_string();
    let place = DIRECTIONS
        .iter()
        .position(|each| *each == current)
        .unwrap_or(0);
    let name = name.to_string();
    let mut picks = Vec::new();
    for (shown, direction) in direction_choices().iter().zip(DIRECTIONS) {
        picks.push(Pick::of(shown, *direction));
    }
    let dialog = ChoiceDialog::running(
        messages::MSG_PLAY_DIRECTION_TITLE,
        picks,
        place,
        move |app: &mut App, direction: &&'static str| {
            change_pattern(app, &name, |pattern| {
                pattern.set_direction(direction);
                Ok(())
            });
        },
    );
    app.show_dialog(Box::new(dialog));
}

/// Ask how many notes the scale has that the pattern was written for, any first.
fn pick_scale_length(app: &mut App, name: &str) {
    let lengths: Vec<i64> = (MIN_SCALE_LENGTH..=MAX_SCALE_LENGTH).collect();
    let current = app
        .document
        .get_setlist()
        .get_pattern(name)
        .and_then(|pattern| pattern.get_written(file_format::PatternSetting::SCALE_LENGTH))
        .and_then(Data::as_whole);
    let place = current
        .and_then(|current| lengths.iter().position(|length| *length as i128 == current))
        .map_or(0, |place| place + 1);
    let any_length: Option<i64> = None;
    let mut picks = vec![Pick::of(marks::MSG_ANY_SCALE_LENGTH, any_length)];
    for length in &lengths {
        picks.push(Pick::of(&length.to_string(), Some(*length)));
    }
    let name = name.to_string();
    let dialog = ChoiceDialog::running(
        messages::MSG_SCALE_LENGTH_TITLE,
        picks,
        place,
        move |app: &mut App, length: &Option<i64>| {
            let value = length.map(Data::whole);
            change_pattern(app, &name, |pattern| {
                pattern.set_written(file_format::PatternSetting::SCALE_LENGTH, value);
                Ok(())
            });
        },
    );
    app.show_dialog(Box::new(dialog));
}
