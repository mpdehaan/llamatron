// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a generator's page draws the settings its rows cannot say alone: each setting edited in an editor of its own,
//! with the field that opens it, a choice that stands for a setting left out, a track of the song chosen by name, a
//! length chosen from the plain lengths, a Drift's row of a value's two versions, a shape's length, a word taken from
//! above where the generator leaves it out, and, by the generator's kind, the settings drawn at the top of its
//! tab and those drawn as a table of rows of their own.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::setting_declaration::{SettingDeclaration, SettingId};
use llamatron_model::file::constants::file_format::TIME_CHOICES;
use llamatron_model::objects::choices::drifted_value::DriftedValue;
use llamatron_model::objects::choices::time_lengths::time_name;
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::shapes::SWELL;
use llamatron_model::objects::generators::timing::TimingPart;
use llamatron_model::objects::generators::{
    accompaniment, arp, chords, drift, hocket, musician, timing, CHORDS_FROM, EVERY,
};
use llamatron_model::objects::scene::{self, ARTICULATE, DENSITY};
use llamatron_strings::messages;

use crate::document::settings::sorted_names;
use crate::fields::field::{ChoiceField, Clearing, Field};
use crate::fields::marked_choice::MarkedChoice;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::{GeneratorOwner, SettingsTarget};
use crate::pages::arrange::arrange_tabs::{chain_names, listed_generator};
use crate::pages::generators::drift_values::drift_row;
use crate::pages::generators::generator_list_page::GeneratorListPage;
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::pages::generators::guitar_bar_editor::guitar_bar_field;
use crate::pages::generators::musician_sections::section_rows;
use crate::pages::generators::offsets_editor::OffsetsEditor;
use crate::pages::generators::progression_field::progression_field;
use crate::pages::generators::step_row_editor::StepRowEditor;
use crate::pages::list_page::ListPage;
use crate::pages::one_row_editor::OneRowEditor;
use crate::prelude::*;

/// How many steps a new row of offsets has, each leaving its note where it is.
const NEW_OFFSET_STEPS: usize = 8;

/// The kinds whose page shows each headed column of its tab under its heading, marked where one of its settings is set,
/// as a Timing's parts and a Shapes generator's shapes.
pub(crate) const PAGES_OF_SECTIONS: &[&str] = &[generators::TIMING, generators::SHAPES];

/// The kinds whose page shows its tab whole, in a tab box, its columns side by side, as an Accompaniment's fingering and
/// strokes.
pub(crate) const TABBED_PAGES: &[&str] = &[generators::ACCOMPANIMENT];

/// A setting a generator's tab draws as the rows of a table of its own, in place of one field.
pub(crate) type TableRows = fn(&App, &GeneratorRef) -> Vec<Field>;

/// How a generator's tab draws one kind's settings its rows cannot say alone: those drawn by fields of their own, found
/// before the settings every kind shares; those drawn at the tab's top, under its Enabled, as a Mode; and those drawn as
/// a table of rows of their own, as a Musician's sections.
struct KindDrawing {
    kind: &'static str,
    specs: &'static [SettingSpec<GeneratorRef>],
    top: &'static [SettingId],
    tables: &'static [(SettingId, TableRows)],
}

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

/// How each kind of generator draws its settings its own way, by the kind.
static KIND_DRAWINGS: &[KindDrawing] = &[
    KindDrawing { kind: generators::CHORDS, specs: &[], top: &[chords::MODE.id()], tables: &[] },
    KindDrawing {
        kind: generators::ACCOMPANIMENT,
        specs: &[built(accompaniment::BAR.id(), guitar_bar_field)],
        top: &[accompaniment::MODE.id()],
        tables: &[],
    },
    KindDrawing {
        kind: generators::MUSICIAN,
        specs: MUSICIAN_SETTINGS,
        top: &[],
        tables: &[(musician::BY_SECTION.id(), section_rows)],
    },
];

/// How a kind of generator draws its settings its own way; None for a kind that draws every setting as its row says.
fn drawing_of(kind: Option<&str>) -> Option<&'static KindDrawing> {
    KIND_DRAWINGS.iter().find(|drawing| Some(drawing.kind) == kind)
}

/// The spec a kind of generator draws a setting by: the kind's own, else the one every kind shares.
pub(crate) fn spec_of(kind: Option<&str>, setting: SettingId) -> Option<SettingSpec<GeneratorRef>> {
    let own = drawing_of(kind).map_or(&[][..], |drawing| drawing.specs);
    own.iter().chain(SETTINGS).copied().find(|spec| spec.setting == setting)
}

/// Whether a kind of generator draws a setting at its tab's top, under its Enabled.
pub(crate) fn is_drawn_on_top(kind: Option<&str>, setting: SettingId) -> bool {
    drawing_of(kind).is_some_and(|drawing| drawing.top.contains(&setting))
}

/// The rows a kind of generator draws a setting as, where it draws it as a table of its own.
pub(crate) fn table_of(kind: Option<&str>, setting: SettingId) -> Option<TableRows> {
    let tables = drawing_of(kind)?.tables;
    tables.iter().find(|(table, _)| *table == setting).map(|(_, rows)| *rows)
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
    SettingSpec::whole_span(DENSITY.over.id()),
    SettingSpec::whole_span(SWELL.over.id()),
    SettingSpec::whole_span(ARTICULATE.over.id()),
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

/// A setting of a track, a scene or a clip edited on a page of its own: what its field shows, and the page ENTER on
/// the field opens.
struct OwnEditor {
    setting: SettingId,
    shown: fn(&App, &GeneratorOwner) -> String,
    open: fn(&mut App, GeneratorOwner),
}

/// The settings of a track, a scene or a clip edited on a page of their own; a track's and a clip's generators share
/// the scene's word.
static OWN_EDITORS: &[OwnEditor] =
    &[OwnEditor { setting: scene::CHAINS.id(), shown: listed_chains, open: open_chains }];

/// The field of a setting edited on a page of its own, showing what the setting holds, ENTER opening its page; None
/// for a setting no page edits.
pub(crate) fn own_editor_field(
    app: &App,
    facts: &ResolvedRow,
    owner: GeneratorOwner,
) -> Option<Field> {
    let is_edited = |editor: &&OwnEditor| Some(editor.setting.name()) == facts.setting;
    let editor = OWN_EDITORS.iter().find(is_edited)?;
    let shown = (editor.shown)(app, &owner);
    let open = editor.open;
    Some(Field::opener(facts.label, &shown).on_open(move |app| open(app, owner.clone())))
}

/// The generators a track, a scene or a clip lists, each by its kind and name, else none.
fn listed_chains(app: &App, owner: &GeneratorOwner) -> String {
    let chains = owner.chains(&app.document);
    let listed: Vec<String> = chain_names(chains.as_ref())
        .iter()
        .map(|name| listed_generator(app.document.setlist(), name))
        .collect();
    if listed.is_empty() {
        return marks::MSG_NONE_SHOWN.to_string();
    }
    listed.join(messages::MSG_LIST_JOIN)
}

fn open_chains(app: &mut App, holder: GeneratorOwner) {
    app.show_page(Box::new(ListPage::new(GeneratorListPage { holder })));
}
