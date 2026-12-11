// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a generator's page draws the settings its rows cannot say alone: each setting edited in an editor of its own,
//! with the field that opens it, a choice that stands for a setting left out, a track of the song chosen by name, a
//! length chosen from the plain lengths, a Drift's row of a value's two versions, a Shapes generator's parts, a word
//! taken from above where the generator leaves it out, the settings drawn at the top of a generator's tab, and the
//! settings drawn as a table of rows of their own.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::setting_declaration::{SettingDeclaration, SettingId};
use llamatron_model::file::constants::file_format::TIME_CHOICES;
use llamatron_model::objects::choices::drifted_value::DriftedValue;
use llamatron_model::objects::choices::shape::{Shape, ShapePart};
use llamatron_model::objects::choices::time_lengths::time_name;
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::shapes::SWELL;
use llamatron_model::objects::generators::timing::TimingPart;
use llamatron_model::objects::generators::{
    arp, chords, drift, hocket, musician, timing, CHORDS_FROM, EVERY,
};
use llamatron_model::objects::scene::{ARTICULATE, DENSITY};

use crate::document::settings::sorted_names;
use crate::fields::field::{ChoiceField, Clearing, Field};
use crate::fields::marked_choice::MarkedChoice;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::SettingsTarget;
use crate::pages::generators::drift_values::drift_row;
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::pages::generators::musician_sections::section_rows;
use crate::pages::generators::offsets_editor::OffsetsEditor;
use crate::pages::generators::progression_field::progression_field;
use crate::pages::generators::shape_fields::shape_part_field;
use crate::pages::generators::step_row_editor::StepRowEditor;
use crate::pages::one_row_editor::OneRowEditor;
use crate::prelude::*;

/// How many steps a new row of offsets has, each leaving its note where it is.
const NEW_OFFSET_STEPS: usize = 8;

/// The kinds whose page shows each headed column of its tab under its heading, marked where one of its settings is set,
/// as a Timing's parts and a Shapes generator's shapes.
pub(crate) const PAGES_OF_SECTIONS: &[&str] = &[generators::TIMING, generators::SHAPES];

/// The settings a generator's tab draws at its top, under its Enabled, as a Chords' Mode.
pub(crate) const TOP_SETTINGS: &[SettingId] = &[chords::MODE.id()];

/// A setting a generator's tab draws as the rows of a table of its own, in place of one field.
pub(crate) type TableRows = fn(&App, &GeneratorRef) -> Vec<Field>;

/// The settings a generator's tab draws as a table, as a Musician's sections.
pub(crate) const TABLES: &[(SettingId, TableRows)] = &[(musician::BY_SECTION.id(), section_rows)];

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

/// A Musician's settings drawn by fields of their own; its Notes shares its word with a Phrasing's.
static MUSICIAN_SETTINGS: &[SettingSpec<GeneratorRef>] = &[
    built(musician::TUNE_FROM.id(), |app, generator| {
        track_setting_field(app, generator, &musician::TUNE_FROM)
    }),
    built(musician::GIVES_WAY.id(), |app, generator| {
        from_above_field(app, generator, musician::GIVES_WAY.id())
    }),
    built(musician::NOTES.id(), |app, generator| {
        from_above_field(app, generator, musician::NOTES.id())
    }),
];

/// The settings a kind of generator draws its own way, by the kind, found before the settings every kind shares.
const KIND_SETTINGS: &[(&str, &[SettingSpec<GeneratorRef>])] =
    &[(generators::MUSICIAN, MUSICIAN_SETTINGS)];

/// The spec a kind of generator draws a setting by: the kind's own, else the one every kind shares.
pub(crate) fn spec_of(kind: Option<&str>, setting: SettingId) -> Option<SettingSpec<GeneratorRef>> {
    let own = KIND_SETTINGS.iter().find(|(each, _)| Some(*each) == kind);
    let own = own.map_or(&[][..], |(_, specs)| *specs);
    own.iter().chain(SETTINGS).copied().find(|spec| spec.setting == setting)
}

pub(crate) static SETTINGS: &[SettingSpec<GeneratorRef>] = &[
    pattern_step(arp::STEP.id()),
    built(arp::OFFSETS.id(), offsets_field),
    built(hocket::SOURCE.id(), |app, generator| {
        track_setting_field(app, generator, &hocket::SOURCE)
    }),
    built(CHORDS_FROM.id(), |app, generator| track_setting_field(app, generator, &CHORDS_FROM)),
    built(chords::PROGRESSION.id(), progression_field),
    pattern_step(timing::RUSH_STEP.id()),
    pattern_step(timing::DRAG_STEP.id()),
    pattern_step(timing::SHORTEN_STEP.id()),
    pattern_step(timing::GLIDE_STEP.id()),
    built(timing::RUSH_STEPS.id(), |app, timing| steps_field(app, timing, TimingPart::Rush)),
    built(timing::DRAG_STEPS.id(), |app, timing| steps_field(app, timing, TimingPart::Drag)),
    built(timing::SHORTEN_STEPS.id(), |app, timing| steps_field(app, timing, TimingPart::Shorten)),
    built(timing::GLIDE_STEPS.id(), |app, timing| steps_field(app, timing, TimingPart::Glide)),
    built(EVERY.id(), every_field),
    built(drift::VELOCITY.a.id(), |app, drift| drift_row(app, drift, DriftedValue::Velocity)),
    built(drift::PROBABILITY.a.id(), |app, drift| drift_row(app, drift, DriftedValue::Probability)),
    built(drift::DEGREE.a.id(), |app, drift| drift_row(app, drift, DriftedValue::Degree)),
    built(drift::DEGREE_RANDOM.a.id(), |app, drift| {
        drift_row(app, drift, DriftedValue::DegreeRandom)
    }),
    built(drift::SCALE.a.id(), |app, drift| drift_row(app, drift, DriftedValue::Scale)),
    built(drift::SCALE_PROBABILITY.a.id(), |app, drift| {
        drift_row(app, drift, DriftedValue::ScaleProbability)
    }),
    built(drift::ROOT.a.id(), |app, drift| drift_row(app, drift, DriftedValue::Root)),
    built(drift::ROOT_PROBABILITY.a.id(), |app, drift| {
        drift_row(app, drift, DriftedValue::RootProbability)
    }),
    built(DENSITY.start.id(), |app, shapes| {
        shape_part_field(app, shapes, Shape::Density, ShapePart::Start)
    }),
    built(DENSITY.end.id(), |app, shapes| {
        shape_part_field(app, shapes, Shape::Density, ShapePart::End)
    }),
    built(DENSITY.over.id(), |app, shapes| {
        shape_part_field(app, shapes, Shape::Density, ShapePart::Over)
    }),
    built(DENSITY.then.id(), |app, shapes| {
        shape_part_field(app, shapes, Shape::Density, ShapePart::Then)
    }),
    built(SWELL.start.id(), |app, shapes| {
        shape_part_field(app, shapes, Shape::Swell, ShapePart::Start)
    }),
    built(SWELL.end.id(), |app, shapes| {
        shape_part_field(app, shapes, Shape::Swell, ShapePart::End)
    }),
    built(SWELL.over.id(), |app, shapes| {
        shape_part_field(app, shapes, Shape::Swell, ShapePart::Over)
    }),
    built(SWELL.then.id(), |app, shapes| {
        shape_part_field(app, shapes, Shape::Swell, ShapePart::Then)
    }),
    built(ARTICULATE.start.id(), |app, shapes| {
        shape_part_field(app, shapes, Shape::Articulate, ShapePart::Start)
    }),
    built(ARTICULATE.end.id(), |app, shapes| {
        shape_part_field(app, shapes, Shape::Articulate, ShapePart::End)
    }),
    built(ARTICULATE.over.id(), |app, shapes| {
        shape_part_field(app, shapes, Shape::Articulate, ShapePart::Over)
    }),
    built(ARTICULATE.then.id(), |app, shapes| {
        shape_part_field(app, shapes, Shape::Articulate, ShapePart::Then)
    }),
];

/// A field that chooses a length from the plain lengths, showing the length written, else the first choice, which
/// stands for none written.
pub(crate) fn time_field(label: &str, written: Option<Data>, first: &str) -> Field {
    let mut times: Vec<String> =
        TIME_CHOICES.iter().filter(|time| **time != first).map(|time| time.to_string()).collect();
    let current = written.map_or(first.to_string(), |value| value.as_written());
    if current != first && !times.contains(&current) {
        times.push(current.clone());
    }
    let mut choices = vec![first.to_string()];
    choices.extend(times);
    let name = |choice: &str| time_name(choice).unwrap_or(choice).to_string();
    let names: Vec<String> = choices.iter().map(|choice| name(choice)).collect();
    Field::choice(ChoiceField {
        label,
        choices,
        names: Some(names),
        current: &current,
        shown: Some(name(&current)),
        ..ChoiceField::default()
    })
    .with_clear(Clearing::Reset)
}

/// How long one step of the generator lasts, a bar where it names none.
fn every_field(app: &App, generator_ref: &GeneratorRef) -> Field {
    let every = generator_ref.stored_value(&app.document, EVERY.id());
    time_field(EVERY.label(), every, marks::MSG_ONE_BAR_SHOWN)
        .store_in_setting(generator_ref, EVERY.id())
}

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

/// A setting naming a track of the song or none, such as a Hocket's source.
fn track_setting_field(
    app: &App,
    generator_ref: &GeneratorRef,
    setting: &'static SettingDeclaration<TypedTextKind>,
) -> Field {
    let settings = generator_ref.settings(&app.document);
    let track = settings.and_then(|settings| settings.own(setting));
    track_field(app, setting.label(), track)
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

/// A word the generator takes from above where it leaves it out, the first choice giving it back, shown with where it
/// comes from.
fn from_above_field(app: &App, generator_ref: &GeneratorRef, setting: SettingId) -> Field {
    let facts = generator_ref.row_facts(&app.document, setting);
    let marked = facts.as_ref().and_then(MarkedChoice::of_row);
    marked.map_or_else(|| Field::fixed("", marks::MSG_NONE_SHOWN), MarkedChoice::field)
}

/// A Timing part's row of steps, ENTER opening its editor.
fn steps_field(_app: &App, generator_ref: &GeneratorRef, part: TimingPart) -> Field {
    let opened = generator_ref.clone();
    Field::opener(part.steps().label(), marks::MSG_CONFIGURE_STEPS).on_open(move |app| {
        let editor = StepRowEditor { generator_ref: opened.clone(), part };
        app.show_page(Box::new(OneRowEditor::new(editor)));
    })
}
