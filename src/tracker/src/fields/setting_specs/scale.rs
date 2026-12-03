// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Specs for the settings of a scale.

use llamatron_model::values::scale::ScaleType;
use llamatron_model::values::tables::note::{FLAT_NAMES, SHARP_NAMES};
use llamatron_names::file_format::ScaleSetting;
use llamatron_strings::labels;
use llamatron_strings::spoken::as_words;

use crate::fields::field::{Field, Steps};
use crate::fields::question::Question;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::setting_specs::scale_pickers::{kind_picker, root_and_kind, root_picker};
use crate::fields::settings_target::ScaleRef;
use crate::page_core::app::App;

pub static SETTINGS: &[SettingSpec<ScaleRef>] = &[
    SettingSpec {
        build_with: Some(root_field),
        ..SettingSpec::new(ScaleSetting::ROOT, labels::MSG_ROOT_LABEL)
    },
    SettingSpec {
        build_with: Some(kind_field),
        ..SettingSpec::new(ScaleSetting::TYPE, labels::MSG_KIND_LABEL)
    },
];

fn root_question(app: &App, scale: &ScaleRef) -> Question {
    let (root, _) = root_and_kind(app, &scale.name);
    root_picker(&root)
}

fn root_steps(app: &App, scale: &ScaleRef) -> Steps {
    let (root, _) = root_and_kind(app, &scale.name);
    let is_flat = FLAT_NAMES.contains(&root.as_str()) && !SHARP_NAMES.contains(&root.as_str());
    let spellings = if is_flat { FLAT_NAMES } else { SHARP_NAMES };
    let mut names = Vec::new();
    for name in spellings {
        names.push(name.to_string());
    }
    Steps::from(names, &root)
}

fn root_field(app: &App, scale: &ScaleRef) -> Field {
    let (root, _) = root_and_kind(app, &scale.name);
    let scale_for_steps = scale.clone();
    let scale_for_question = scale.clone();
    Field::stepped_picker(labels::MSG_ROOT_LABEL, &root)
        .with_steps(move |app| root_steps(app, &scale_for_steps))
        .with_question(move |app| root_question(app, &scale_for_question))
}

fn kind_question(app: &App, scale: &ScaleRef) -> Question {
    let (root, kind) = root_and_kind(app, &scale.name);
    kind_picker(&root, &kind)
}

fn kind_steps(app: &App, scale: &ScaleRef) -> Steps {
    let (_, kind) = root_and_kind(app, &scale.name);
    Steps::from(ScaleType::file_names(), &kind)
}

fn kind_field(app: &App, scale: &ScaleRef) -> Field {
    let (_, kind) = root_and_kind(app, &scale.name);
    let scale_for_steps = scale.clone();
    let scale_for_question = scale.clone();
    Field::stepped_picker(labels::MSG_KIND_LABEL, &as_words(&kind))
        .with_steps(move |app| kind_steps(app, &scale_for_steps))
        .with_question(move |app| kind_question(app, &scale_for_question))
}
