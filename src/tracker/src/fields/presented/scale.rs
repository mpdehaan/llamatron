// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a scale's settings are shown: its root, stepped a half step and chosen on a keyboard of the roots, and its
//! kind, stepped along every kind and chosen among them in groups.

use llamatron_model::schema::tables::file_format::ScaleSetting;
use llamatron_model::values::scale::ScaleType;
use llamatron_model::values::tables::note::{FLAT_NAMES, SHARP_NAMES};
use llamatron_strings::spoken::as_words;
use llamatron_strings::{labels, legends};

use crate::fields::field::{Field, Steps};
use crate::fields::owner::ScaleRef;
use crate::fields::presentation::Presentation;
use crate::fields::presented::scale_pickers::{kind_picker, root_and_kind, root_picker};
use crate::fields::question::Question;
use crate::ui::app::App;

pub static SETTINGS: &[Presentation<ScaleRef>] = &[
    Presentation {
        made: Some(root_field),
        ..Presentation::of(ScaleSetting::ROOT, labels::MSG_ROOT_LABEL)
    },
    Presentation {
        made: Some(kind_field),
        ..Presentation::of(ScaleSetting::TYPE, labels::MSG_KIND_LABEL)
    },
];

/// ENTER on the Root: a picker of the roots, on the scale's.
fn root_asked(app: &App, scale: &ScaleRef) -> Question {
    let (root, _) = root_and_kind(app, &scale.name);
    root_picker(&root)
}

/// The roots `[` and `]` step through a half step at a time: the flat names for a flat root, the sharp names for any
/// other.
fn root_steps(app: &App, scale: &ScaleRef) -> Steps {
    let (root, _) = root_and_kind(app, &scale.name);
    let is_flat = FLAT_NAMES.contains(&root.as_str()) && !SHARP_NAMES.contains(&root.as_str());
    let spelled = if is_flat { FLAT_NAMES } else { SHARP_NAMES };
    let mut names = Vec::new();
    for name in spelled {
        names.push(name.to_string());
    }
    Steps::from(names, &root)
}

/// The scale's Root: stepped a half step, chosen from a picker of the roots. A scale named for its notes is not
/// renamed to follow them.
fn root_field(app: &App, scale: &ScaleRef) -> Field {
    let (root, _) = root_and_kind(app, &scale.name);
    let stepped = scale.clone();
    let opened = scale.clone();
    Field::custom(labels::MSG_ROOT_LABEL, &root)
        .with_adjust()
        .with_enter(legends::What::CHOOSE)
        .steps_through(move |app| root_steps(app, &stepped))
        .asks(move |app| root_asked(app, &opened))
}

/// ENTER on the Kind: a picker of the kinds in groups, on the scale's.
fn kind_asked(app: &App, scale: &ScaleRef) -> Question {
    let (root, kind) = root_and_kind(app, &scale.name);
    kind_picker(&root, &kind)
}

/// The kinds `[` and `]` step through: every kind, in the order the file names them.
fn kind_steps(app: &App, scale: &ScaleRef) -> Steps {
    let (_, kind) = root_and_kind(app, &scale.name);
    Steps::from(ScaleType::file_names(), &kind)
}

/// The scale's Kind: stepped along every kind, chosen from a picker of them in groups.
fn kind_field(app: &App, scale: &ScaleRef) -> Field {
    let (_, kind) = root_and_kind(app, &scale.name);
    let stepped = scale.clone();
    let opened = scale.clone();
    Field::custom(labels::MSG_KIND_LABEL, &as_words(&kind))
        .with_adjust()
        .with_enter(legends::What::CHOOSE)
        .steps_through(move |app| kind_steps(app, &stepped))
        .asks(move |app| kind_asked(app, &opened))
}
