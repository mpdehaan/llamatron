// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a generator's page draws the settings its rows cannot say alone: each setting edited in an editor of its own,
//! with the field that opens it, and a choice that stands for a setting left out.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::generators::arp;

use crate::fields::field::{Clearing, Field};
use crate::fields::setting_spec::SettingSpec;
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::pages::generators::offsets_editor::OffsetsEditor;
use crate::pages::one_row_editor::OneRowEditor;
use crate::prelude::*;

/// How many steps a new row of offsets has, each leaving its note where it is.
const NEW_OFFSET_STEPS: usize = 8;

pub(crate) static SETTINGS: &[SettingSpec<GeneratorRef>] = &[
    SettingSpec {
        none_label: Some(marks::MSG_PATTERN_STEP_SHOWN),
        ..SettingSpec::hints(arp::STEP.id())
    },
    SettingSpec { build_with: Some(offsets_field), ..SettingSpec::hints(arp::OFFSETS.id()) },
];

fn offsets_text(offsets: &[Option<i64>]) -> String {
    let mut shown = Vec::new();
    for offset in offsets {
        let number = offset.map(|whole| whole.to_string());
        shown.push(number.unwrap_or(marks::MSG_NO_NUMBER_MARK.to_string()));
    }
    shown.join(marks::MSG_NUMBER_ROW_GAP)
}

/// An Arp's offsets, ENTER opening their editor.
fn offsets_field(app: &App, generator_ref: &GeneratorRef) -> Field {
    let settings = generator_ref.settings(&app.document);
    let offsets = settings.and_then(|settings| settings.own(&arp::OFFSETS));
    let shown = offsets.map_or(marks::MSG_NONE_SHOWN.to_string(), |offsets| offsets_text(&offsets));
    let opened = generator_ref.clone();
    Field::opener(arp::OFFSETS.label(), &shown)
        .with_clear(Clearing::Clear)
        .on_open(move |app| open_offsets(app, &opened))
}

/// Opens an Arp's offsets editor, an Arp with no offsets given a row of steps left where they are to open on.
fn open_offsets(app: &mut App, generator_ref: &GeneratorRef) {
    let settings = generator_ref.settings(&app.document);
    if !settings.is_some_and(|settings| settings.own(&arp::OFFSETS).is_some()) {
        let row = vec![Some(0); NEW_OFFSET_STEPS];
        generator_ref.change(app, |settings| settings.set(&arp::OFFSETS, Some(row)));
    }
    let editor = OffsetsEditor { generator_ref: generator_ref.clone() };
    app.show_page(Box::new(OneRowEditor::new(editor)));
}
