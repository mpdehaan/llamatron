// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set's description as its page shows it: each setting's row, with its label, its value and the values it
//! allows. The set stands on its own, so its rows need nothing around it.

use llamatron_description::allowed::{Allowed, Choice};
use llamatron_description::control::Control;
use llamatron_description::format::Format;
use llamatron_description::row::Row;
use llamatron_description::shown::Shown;
use llamatron_names::file_format::{STEP_SIZE_CHOICES, VISUALIZER_NAMES};
use llamatron_strings::labels;

use super::{SetField, Setlist};
use crate::objects::choices::follow_action::FollowAction;
use crate::objects::choices::octave_labels::OctaveLabels;
use crate::objects::choices::visualizer::Visualizer;
use crate::objects::named_choice::shown_name_of;
use crate::objects::row_choices::{choice_of, described_choices, described_range, Names};

impl SetField {
    /// How a page shows the field's value where it is a whole number.
    fn format(self) -> Format {
        match self {
            SetField::DefaultOctave | SetField::DefaultDrumOctave => Format::octave(),
            _ => Format::plain(),
        }
    }

    /// The field's row on the set's page.
    pub fn row(self) -> Row<Setlist, ()> {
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
            SetField::Notes => (labels::MSG_NOTES_LABEL, Allowed::Text, Control::Typed),
            SetField::Visualizer => (
                labels::MSG_VISUALIZER_LABEL,
                Allowed::OneOf(visualizers),
                Control::Chosen,
            ),
            SetField::HiddenVisualizers => (
                labels::MSG_HIDE_VISUALIZERS_LABEL,
                Allowed::OneOf(visualizers),
                Control::Chosen,
            ),
            SetField::DefaultDrumOctave => (
                labels::MSG_DEFAULT_DRUM_OCTAVE_LABEL,
                described_range(SetField::DefaultDrumOctave.described()),
                Control::StepOnly,
            ),
            SetField::DefaultOctave => (
                labels::MSG_DEFAULT_OCTAVE_LABEL,
                described_range(SetField::DefaultOctave.described()),
                Control::StepOnly,
            ),
            SetField::StepSize => (
                labels::MSG_STEP_SIZE_LABEL,
                Allowed::OneOf(step_sizes),
                Control::Chosen,
            ),
        };
        Row {
            label,
            value: self.value(),
            allowed,
            control,
            format: self.format(),
            shown: Shown::Always,
            locked: None,
            above: None,
        }
    }
}

fn visualizers(_set: &Setlist, _around: &()) -> Vec<Choice> {
    VISUALIZER_NAMES
        .iter()
        .map(|name| choice_of(name, Names::Named(shown_name_of::<Visualizer>)))
        .collect()
}

fn step_sizes(_set: &Setlist, _around: &()) -> Vec<Choice> {
    STEP_SIZE_CHOICES
        .iter()
        .map(|size| choice_of(size, Names::AsWritten))
        .collect()
}

fn octave_labels(_set: &Setlist, _around: &()) -> Vec<Choice> {
    let names = Names::Named(shown_name_of::<OctaveLabels>);
    described_choices(SetField::OctaveLabels.described(), names)
}

fn follow_actions(_set: &Setlist, _around: &()) -> Vec<Choice> {
    let names = Names::Named(shown_name_of::<FollowAction>);
    described_choices(SetField::DefaultFollowAction.described(), names)
}
