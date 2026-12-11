// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set's description as its page shows it: each setting's row, with its label, its value and the values it
//! allows. The set stands on its own, so its rows need nothing around it.

use llamatron_core::editing::allowed::{AllowedValues, ShownChoice};
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::format::Format;
use llamatron_core::editing::row::SettingRow;
use llamatron_core::editing::shown::Visibility;
use llamatron_strings::labels;
use llamatron_strings::utils::pairs::lookup;

use super::{SetField, Setlist};
use crate::file::constants::file_format::{STEP_SIZE_CHOICES, VISUALIZER_NAMES};
use crate::objects::choices::follow_action::FOLLOW_ACTION_NAMES;
use crate::objects::choices::octave_labels::OctaveLabels;
use crate::objects::choices::visualizer::Visualizer;
use crate::objects::named_choice::shown_name_of;
use crate::objects::row_choices::{choice_of, described_choices, described_range, ChoiceNaming};

impl SetField {
    /// How a page shows the field's value where it is a whole number.
    fn format(self) -> Format {
        match self {
            SetField::DefaultOctave | SetField::DefaultDrumOctave => Format::octave(),
            _ => Format::plain(),
        }
    }

    /// The field's row on the set's page.
    pub fn row(self) -> SettingRow<Setlist, ()> {
        let (label, allowed, control) = match self {
            SetField::Title => (labels::MSG_TITLE_LABEL, AllowedValues::Text, ControlKind::Typed),
            SetField::Author => (labels::MSG_AUTHOR_LABEL, AllowedValues::Text, ControlKind::Typed),
            SetField::Description => {
                (labels::MSG_DESCRIPTION_LABEL, AllowedValues::Text, ControlKind::Typed)
            }
            SetField::Protected => {
                (labels::MSG_PROTECTED_LABEL, AllowedValues::YesOrNo, ControlKind::Toggle)
            }
            SetField::OctaveLabels => (
                labels::MSG_OCTAVE_LABELS_LABEL,
                AllowedValues::OneOf(octave_labels),
                ControlKind::Chosen,
            ),
            SetField::DefaultFollowAction => (
                labels::MSG_DEFAULT_FOLLOW_ACTION_LABEL,
                AllowedValues::OneOf(follow_actions),
                ControlKind::Chosen,
            ),
            SetField::Notes => (labels::MSG_NOTES_LABEL, AllowedValues::Text, ControlKind::Typed),
            SetField::Visualizer => (
                labels::MSG_VISUALIZER_LABEL,
                AllowedValues::OneOf(visualizers),
                ControlKind::Chosen,
            ),
            SetField::HiddenVisualizers => (
                labels::MSG_HIDE_VISUALIZERS_LABEL,
                AllowedValues::OneOf(visualizers),
                ControlKind::Chosen,
            ),
            SetField::DefaultDrumOctave => (
                labels::MSG_DEFAULT_DRUM_OCTAVE_LABEL,
                described_range(SetField::DefaultDrumOctave.described()),
                ControlKind::StepOnly,
            ),
            SetField::DefaultOctave => (
                labels::MSG_DEFAULT_OCTAVE_LABEL,
                described_range(SetField::DefaultOctave.described()),
                ControlKind::StepOnly,
            ),
            SetField::StepSize => {
                (labels::MSG_STEP_SIZE_LABEL, AllowedValues::OneOf(step_sizes), ControlKind::Chosen)
            }
        };
        SettingRow {
            label,
            short_label: None,
            setting: None,
            line: None,
            number: None,
            value: self.value(),
            allowed,
            control,
            format: self.format(),
            measured: None,
            prompt: None,
            shown: Visibility::Always,
            locked: None,
            above: None,
        }
    }
}

fn visualizers(_set: &Setlist, _around: &()) -> Vec<ShownChoice> {
    VISUALIZER_NAMES
        .iter()
        .map(|name| choice_of(name, ChoiceNaming::Named(shown_name_of::<Visualizer>)))
        .collect()
}

fn step_sizes(_set: &Setlist, _around: &()) -> Vec<ShownChoice> {
    STEP_SIZE_CHOICES.iter().map(|size| choice_of(size, ChoiceNaming::AsWritten)).collect()
}

fn octave_labels(_set: &Setlist, _around: &()) -> Vec<ShownChoice> {
    let names = ChoiceNaming::Named(shown_name_of::<OctaveLabels>);
    described_choices(SetField::OctaveLabels.described(), names)
}

fn follow_actions(_set: &Setlist, _around: &()) -> Vec<ShownChoice> {
    let names = ChoiceNaming::Named(|word| lookup(FOLLOW_ACTION_NAMES, &word).copied());
    described_choices(SetField::DefaultFollowAction.described(), names)
}
