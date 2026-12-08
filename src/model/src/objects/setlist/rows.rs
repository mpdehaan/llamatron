// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set's description as its page shows it: each setting's row, with its label, its value and the values it
//! allows. The set stands on its own, so its rows need nothing around it.

use llamatron_description::allowed::{Allowed, Choice};
use llamatron_description::control::Control;
use llamatron_description::row::Row;
use llamatron_description::shown::Shown;
use llamatron_strings::labels;

use super::{SetField, Setlist};
use crate::objects::row_choices::{described_choices, Names};

impl SetField {
    /// The field's row on the set's page; None for a field its page draws in its own way, its notes, its visualizers,
    /// its default octaves and its step size.
    pub fn row(self) -> Option<Row<Setlist, ()>> {
        let (label, allowed, control) = match self {
            SetField::Title => (labels::MSG_TITLE_LABEL, Allowed::Text, Control::Typed),
            SetField::Author => (labels::MSG_AUTHOR_LABEL, Allowed::Text, Control::Typed),
            SetField::Description => (labels::MSG_DESCRIPTION_LABEL, Allowed::Text, Control::Typed),
            SetField::Protected => (
                labels::MSG_PROTECTED_LABEL,
                Allowed::YesOrNo,
                Control::Toggle,
            ),
            SetField::OctaveLabels => (
                labels::MSG_OCTAVE_LABELS_LABEL,
                Allowed::OneOf(octave_labels),
                Control::Chosen,
            ),
            SetField::DefaultFollowAction => (
                labels::MSG_DEFAULT_FOLLOW_ACTION_LABEL,
                Allowed::OneOf(follow_actions),
                Control::Chosen,
            ),
            _ => return None,
        };
        Some(Row {
            label,
            value: self.value(),
            allowed,
            control,
            shown: Shown::Always,
            above: None,
        })
    }
}

fn octave_labels(_set: &Setlist, _around: &()) -> Vec<Choice> {
    let names = Names::Table(labels::MSG_OCTAVE_LABEL_NAMES);
    described_choices(SetField::OctaveLabels.described(), names)
}

fn follow_actions(_set: &Setlist, _around: &()) -> Vec<Choice> {
    let names = Names::Table(labels::MSG_FOLLOW_ACTION_NAMES);
    described_choices(SetField::DefaultFollowAction.described(), names)
}
