// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a generator's page draws the settings its rows cannot say alone: each setting edited in an editor of its own,
//! with the field that opens it, a choice that stands for a setting left out, and a track of the song chosen by name.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::setting_declaration::SettingId;
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::timing::TimingPart;
use llamatron_model::objects::generators::{arp, hocket, timing};

use crate::document::settings::sorted_names;
use crate::fields::field::{ChoiceField, Clearing, Field};
use crate::fields::setting_spec::SettingSpec;
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::pages::generators::offsets_editor::OffsetsEditor;
use crate::pages::generators::step_row_editor::StepRowEditor;
use crate::pages::one_row_editor::OneRowEditor;
use crate::prelude::*;

/// How many steps a new row of offsets has, each leaving its note where it is.
const NEW_OFFSET_STEPS: usize = 8;

/// The kinds whose page shows each headed column of its tab under its heading, marked where one of its settings is set,
/// and its unheaded column after them, as a Timing's parts.
pub(crate) const PAGES_OF_SECTIONS: &[&str] = &[generators::TIMING];

/// A length of time whose first choice plays the pattern's step, the setting left out.
const fn pattern_step(setting: SettingId) -> SettingSpec<GeneratorRef> {
    SettingSpec { none_label: Some(marks::MSG_PATTERN_STEP_SHOWN), ..SettingSpec::hints(setting) }
}

/// A setting drawn by a field of its own.
const fn built(
    setting: SettingId,
    field: fn(&App, &GeneratorRef) -> Field,
) -> SettingSpec<GeneratorRef> {
    SettingSpec { build_with: Some(field), ..SettingSpec::hints(setting) }
}

pub(crate) static SETTINGS: &[SettingSpec<GeneratorRef>] = &[
    pattern_step(arp::STEP.id()),
    built(arp::OFFSETS.id(), offsets_field),
    built(hocket::SOURCE.id(), source_field),
    pattern_step(timing::RUSH_STEP.id()),
    pattern_step(timing::DRAG_STEP.id()),
    pattern_step(timing::SHORTEN_STEP.id()),
    pattern_step(timing::GLIDE_STEP.id()),
    built(timing::RUSH_STEPS.id(), |app, timing| steps_field(app, timing, TimingPart::Rush)),
    built(timing::DRAG_STEPS.id(), |app, timing| steps_field(app, timing, TimingPart::Drag)),
    built(timing::SHORTEN_STEPS.id(), |app, timing| steps_field(app, timing, TimingPart::Shorten)),
    built(timing::GLIDE_STEPS.id(), |app, timing| steps_field(app, timing, TimingPart::Glide)),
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

/// A Hocket's source, a track of the song or none.
fn source_field(app: &App, generator_ref: &GeneratorRef) -> Field {
    let settings = generator_ref.settings(&app.document);
    let source = settings.and_then(|settings| settings.own(&hocket::SOURCE));
    track_field(app, hocket::SOURCE.label(), source)
}

/// A field choosing a track of the song by name, after none; a track the song lacks that the generator names stands
/// among the choices.
pub(crate) fn track_field(app: &App, label: &str, track: Option<String>) -> Field {
    let none = marks::MSG_NONE_SHOWN;
    let mut tracks: Vec<String> =
        app.document.song().track_names().iter().map(|track| track.to_string()).collect();
    let current = track.unwrap_or_else(|| none.to_string());
    if current != none && !tracks.contains(&current) {
        tracks.push(current.clone());
    }
    let mut choices = vec![none.to_string()];
    choices.extend(sorted_names(&tracks));
    let field = Field::choice(ChoiceField {
        label,
        choices,
        current: &current,
        leaves_out: Some(none),
        ..ChoiceField::default()
    });
    field.with_clear(Clearing::Clear)
}

/// A Timing part's row of steps, ENTER opening its editor.
fn steps_field(_app: &App, generator_ref: &GeneratorRef, part: TimingPart) -> Field {
    let opened = generator_ref.clone();
    Field::opener(part.steps().label(), marks::MSG_CONFIGURE_STEPS).on_open(move |app| {
        let editor = StepRowEditor { generator_ref: opened.clone(), part };
        app.show_page(Box::new(OneRowEditor::new(editor)));
    })
}
