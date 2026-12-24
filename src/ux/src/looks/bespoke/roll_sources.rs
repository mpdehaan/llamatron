// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The two fields over a piano roll that say where what is behind its notes is from: Chords from, a track of the scene,
//! and Compare with, another pattern of the set.

use llamatron_document::Document;
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::fields::picker::{FieldPicker, PickerChoice};
use llamatron_model::objects::generators::chords::MSG_CHORDS_FROM_LABEL;
use llamatron_session::navigation::focus::FieldId;
use llamatron_session::pattern_page::roll_behind::{RollBehind, RollSource, RollSourceChoice};
use llamatron_strings::labels::MSG_COMPARE_WITH_LABEL;
use llamatron_strings::text::marks::{MSG_NONE_SHOWN, MSG_TRACK_IN_SCENE_SHOWN};
use llamatron_strings::{fill, named};

use crate::description::details::{UiFieldControl, UiFieldDescription, UiFieldSubject};
use crate::window::targets::UiTargetId;

/// The fields, from the left, each with its label.
const FIELDS: [(RollSource, &str); 2] = [
    (RollSource::ChordsFrom, MSG_CHORDS_FROM_LABEL),
    (RollSource::CompareWith, MSG_COMPARE_WITH_LABEL),
];

/// The fields over a pattern's roll, numbered on from a target.
pub(super) fn source_fields(
    document: &Document,
    behind: &RollBehind,
    last: UiTargetId,
) -> Vec<UiFieldDescription> {
    let targets = (last.0 + 1..).map(UiTargetId);
    let field = |((source, label), target): ((RollSource, &str), UiTargetId)| {
        let scope = document.scope();
        let chosen = behind.chosen(source);
        let choices = behind.choices(source);
        let text = |choice: &RollSourceChoice| choice_text(choice, behind, scope);
        let picker = FieldPicker {
            title: None,
            current: choices.iter().position(|choice| *choice == chosen).unwrap_or_default(),
            choices: choices.iter().map(|choice| PickerChoice::from_name(text(choice))).collect(),
            keys: Vec::new(),
            above: None,
        };
        let control = UiFieldControl::Choice { choices: Some(picker) };
        let subject = UiFieldSubject::of(FieldId::RollSource(source));
        UiFieldDescription::edited(target, label.to_string(), control, subject)
            .with_value(text(&chosen))
    };
    FIELDS.into_iter().zip(targets).map(field).collect()
}

/// A choice as its field and its list show it: a track with the scene its chords are read in, a pattern by its name.
fn choice_text(choice: &RollSourceChoice, behind: &RollBehind, scope: ReadScope<'_>) -> String {
    match choice {
        RollSourceChoice::Nothing => MSG_NONE_SHOWN.to_string(),
        RollSourceChoice::Pattern(name) => name.clone(),
        RollSourceChoice::Track(track) => {
            let song = scope.song();
            let scene = behind.scene_index(scope).map(|at| song.scene_name(at)).unwrap_or_default();
            let track = song.track_name(*track);
            let parts =
                [(fill::TRACK, track.as_str().into()), (fill::SCENE, scene.as_str().into())];
            named(MSG_TRACK_IN_SCENE_SHOWN, &parts)
        }
    }
}
