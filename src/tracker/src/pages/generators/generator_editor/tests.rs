// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests what the keys store on a generator's page.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format;
use llamatron_model::file::constants::file_format::AccompanimentStyle;
use llamatron_model::objects::choices::drifted_value::DriftedValue;
use llamatron_model::objects::choices::musician::NoteLength;
use llamatron_model::objects::choices::shape::Shape;
use llamatron_model::objects::generators::accompaniment::{
    AccompanimentMode, MODE, POSITION, STYLE,
};
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::musician::{sections, MAX_LOUDNESS, NOTES};
use llamatron_model::objects::generators::{
    accompaniment, chords, drift, musician, GeneratorSettings, GeneratorSettingsContext, ENABLED,
};
use llamatron_model::objects::scene::DENSITY;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_screen_reader::reader::{go_to, press, press_until_visible, Screen};
use llamatron_session::document::addresses::{GeneratorOwner, TrackRef};
use llamatron_strings::{shown, synths};

use super::*;
use crate::keybindings::{
    ChoiceDialog as ChoiceKeys, GeneratorsPage as ListKeys, TreeView as TreeKeys,
};
use crate::keys::constants::keys;
use crate::keys::shown::first_key;
use crate::main::tracker::Tracker;
use crate::pages::generators::editors::PAGES_OF_SECTIONS;
use crate::testing::scenarios::Scenario;
use crate::testing::test_names;

fn page_of(generator: &str) -> Tracker {
    let mut tracker = Scenario::GENERATORS_WITH_CELLS.on_generators();
    go_to(&mut tracker, &[generator]);
    press(&mut tracker, &ListKeys::EDIT);
    tracker
}

fn open_density() -> Tracker {
    let mut tracker = page_of(generators::SHAPES);
    let density = Shape::Density.shown_name();
    go_to(&mut tracker, &[density]);
    press(&mut tracker, &TreeKeys::OPEN);
    tracker
}

/// A generator's settings as the set holds them.
fn settings_of(tracker: &Tracker, generator: &str, kind: &'static str) -> GeneratorSettings {
    let editor = GeneratorEditor { kind, name: generator.to_string() };
    let generator_ref = editor.generator_ref();
    generator_ref.settings(&tracker.app.session.document).expect("the generator")
}

fn cursor_row_shows(tracker: &Tracker, text: &str) -> bool {
    let screen = Screen::of(tracker);
    screen.cursor_row().is_some_and(|row| row.contains(text))
}

#[test]
fn a_shapes_start_can_be_nothing_at_all() {
    let mut tracker = open_density();
    let start = labels::MSG_START_SHAPE_PART;
    go_to(&mut tracker, &[start]);
    press_until_visible(&mut tracker, first_key(&Keys::LESS), &shown::percent(1));
    press(&mut tracker, &Keys::LESS);
    assert!(cursor_row_shows(&tracker, &shown::percent(0)));
    let settings = settings_of(&tracker, generators::SHAPES, generators::SHAPES);
    let nothing = 0;
    assert_eq!(settings.own(&DENSITY.start), Some(nothing));
}

#[test]
fn a_shape_over_its_whole_span_writes_no_length() {
    let mut tracker = open_density();
    let over = labels::MSG_OVER_SHAPE_PART;
    go_to(&mut tracker, &[over]);
    press(&mut tracker, &Keys::LESS);
    assert!(cursor_row_shows(&tracker, labels::MSG_WHOLE_SPAN));
    let settings = settings_of(&tracker, generators::SHAPES, generators::SHAPES);
    assert_eq!(settings.own(&DENSITY.over), None);
}

/// The heading of the first section of a kind of generator's page.
fn first_heading(kind: &str) -> &'static str {
    let settings = GeneratorSettings::of_kind(kind).expect("a kind of generator");
    let layout = settings.layout().expect("the kind's layout");
    let tab = layout.tab_placements().into_iter().next().expect("the kind's tab");
    tab.columns.iter().find_map(|(heading, _)| *heading).expect("a page of sections has a heading")
}

#[test]
fn restart_stands_above_the_closed_sections_of_every_page_of_sections() {
    for kind in PAGES_OF_SECTIONS {
        let tracker = page_of(kind);
        let screen = Screen::of(&tracker);
        let line_of = |text: &str| screen.lines().iter().position(|line| line.contains(text));
        let restart = line_of(labels::MSG_RESTART_LABEL);
        let heading = line_of(first_heading(kind));
        let lines = screen.lines();
        assert!(restart.is_some() && heading.is_some() && restart < heading, "{kind}: {lines:#?}");
    }
}

#[test]
fn a_musician_sits_out_a_section_and_plays_it_another_way() {
    let mut tracker = page_of(generators::MUSICIAN);
    let verse = file_format::SectionKindWords::VERSE;
    go_to(&mut tracker, &[verse, generators::HITS]);
    press(&mut tracker, &Keys::TOGGLE);
    assert!(cursor_row_shows(&tracker, marks::MSG_SITS_OUT_SHOWN));
    press(&mut tracker, &Keys::TOGGLE);
    assert!(cursor_row_shows(&tracker, generators::HITS));
    tracker.press(keys::RIGHT);
    press_until_visible(&mut tracker, first_key(&Keys::LESS), generators::SOFTER);
    press(&mut tracker, &Keys::LESS);
    assert!(cursor_row_shows(&tracker, generators::WHOLE));
    let settings = settings_of(&tracker, generators::MUSICIAN, generators::MUSICIAN);
    assert!(sections(&settings).items.is_empty(), "nothing is left to write for the verse");
}

/// A value written through a page's door that the generator refuses changes nothing, and the status line says the
/// generator's refusal, as every object's write does.
#[test]
fn a_value_the_generator_refuses_changes_nothing_and_shows_its_refusal() {
    let mut tracker = page_of(generators::MUSICIAN);
    let before = settings_of(&tracker, generators::MUSICIAN, generators::MUSICIAN);
    let too_loud = MAX_LOUDNESS + 1;
    let refusal = before.clone().set(&musician::LOUDNESS, Some(too_loud)).expect_err("too loud");
    let editor = GeneratorEditor { kind: generators::MUSICIAN, name: generators::MUSICIAN.into() };
    let written = Some(Data::whole(too_loud));
    editor.generator_ref().write(&mut tracker.app, musician::LOUDNESS.id(), written);
    assert_eq!(Screen::of(&tracker).status(), refusal.into_message());
    assert_eq!(settings_of(&tracker, generators::MUSICIAN, generators::MUSICIAN), before);
}

#[test]
fn a_musicians_loudness_is_a_bare_gauge_of_a_cell_a_step() {
    let mut tracker = page_of(generators::MUSICIAN);
    go_to(&mut tracker, &[musician::MSG_LOUDNESS_LABEL]);
    for _ in 0..MAX_LOUDNESS {
        press(&mut tracker, &Keys::MORE);
    }
    let screen = Screen::of(&tracker);
    let row = screen.cursor_row().expect("the Loudness row");
    let full = row.matches(synths::MSG_SOUND_GAUGE_FULL).count();
    assert_eq!(
        full, MAX_LOUDNESS as usize,
        "the loudest fills the gauge's upper half, a cell a step: {row}"
    );
}

#[test]
fn a_musicians_notes_open_on_its_players_way_and_step_through_it() {
    let mut tracker = page_of(generators::MUSICIAN);
    go_to(&mut tracker, &[musician::MSG_NOTES_LABEL]);
    let players =
        named(marks::MSG_FROM_INSTRUMENT_SHOWN, &[(fill::VALUE, generators::AS_WRITTEN.into())]);
    assert!(cursor_row_shows(&tracker, &players));
    press(&mut tracker, &Keys::MORE);
    assert!(cursor_row_shows(&tracker, generators::HELD), "the player's way is not offered twice");
    let settings = settings_of(&tracker, generators::MUSICIAN, generators::MUSICIAN);
    assert_eq!(settings.own(&NOTES), Some(NoteLength::Held));
    press(&mut tracker, &Keys::LESS);
    assert!(cursor_row_shows(&tracker, &players));
    let settings = settings_of(&tracker, generators::MUSICIAN, generators::MUSICIAN);
    assert_eq!(settings.own(&NOTES), None);
}

#[test]
fn a_generator_plays_where_it_stands_until_switched_and_bksp_gives_that_back() {
    let tracker = Scenario::GENERATORS_WITH_CELLS.on_generators();
    for kind in GENERATOR_REGISTRY.iter().map(|entry| entry.name) {
        let holder = GeneratorOwner::Track(TrackRef { name: test_names::LEAD.to_string() });
        let built_in = GeneratorRef::BuiltIn { holder, kind, opener_crumbs: Vec::new() };
        let tab = built_in.declared_tab(&tracker.app).expect("the kind's tab");
        assert_eq!(tab.on, Some(false), "{kind}: a built-in generator plays only when switched on");
    }
    let mut tracker = page_of(test_names::CLIMB);
    go_to(&mut tracker, &[labels::MSG_ENABLED_LABEL]);
    assert!(cursor_row_shows(&tracker, marks::MSG_TOGGLE_ON), "a generator of the set plays");
    let written = |tracker: &Tracker| {
        settings_of(tracker, test_names::CLIMB, generators::DRIFT).own(&ENABLED)
    };
    press(&mut tracker, &Keys::TOGGLE);
    assert_eq!(written(&tracker), Some(false));
    press(&mut tracker, &Keys::CLEAR);
    assert_eq!(written(&tracker), None);
    assert!(cursor_row_shows(&tracker, marks::MSG_TOGGLE_ON));
}

#[test]
fn a_drifts_cells_step_and_empty() {
    let mut tracker = page_of(test_names::CLIMB);
    let velocity = DriftedValue::Velocity.shown_name();
    go_to(&mut tracker, &[velocity]);
    press(&mut tracker, &Keys::MORE);
    let written = |tracker: &Tracker| {
        let settings = settings_of(tracker, test_names::CLIMB, generators::DRIFT);
        settings.own(&drift::VELOCITY.a)
    };
    let one_up = 1;
    assert_eq!(written(&tracker), Some(one_up));
    press(&mut tracker, &Keys::CLEAR);
    assert_eq!(written(&tracker), None);
    let scale = DriftedValue::Scale.shown_name();
    go_to(&mut tracker, &[scale]);
    press(&mut tracker, &Keys::MORE);
    assert!(cursor_row_shows(&tracker, test_names::C_MAJOR));
}

/// A new generator's page, made on the Generators page by adding one and choosing its kind by its label.
fn new_generator_page(label: &str) -> Tracker {
    let mut tracker = Scenario::GENERATORS_WITH_CELLS.on_generators();
    press(&mut tracker, &ListKeys::ADD);
    go_to(&mut tracker, &[label]);
    press(&mut tracker, &ChoiceKeys::CHOOSE);
    tracker
}

fn new_accompaniment_page() -> Tracker {
    new_generator_page(accompaniment::MSG_LABEL)
}

/// The columns the value of the Mode field starts at as the Mode steps up from its first choice: one column for
/// the first choice and each of the next two.
fn mode_value_columns(tracker: &mut Tracker, mode_label: &str) -> Vec<Option<usize>> {
    go_to(tracker, &[mode_label]);
    let mut columns = vec![Screen::of(tracker).value_column_at_cursor(mode_label)];
    press(tracker, &Keys::MORE);
    columns.push(Screen::of(tracker).value_column_at_cursor(mode_label));
    press(tracker, &Keys::MORE);
    columns.push(Screen::of(tracker).value_column_at_cursor(mode_label));
    columns
}

/// How many lines of the screen name a mode, in any case, such as the Mode field's own line.
fn lines_naming_a_mode(screen: &Screen) -> usize {
    let mode = accompaniment::MSG_MODE_LABEL.to_lowercase();
    screen.lines().iter().filter(|line| line.to_lowercase().contains(&mode)).count()
}

/// The label of the first setting of the Accompaniment's column under a heading.
fn first_label_under(heading: &str) -> &'static str {
    let layout = accompaniment::layout();
    let tab = layout.tab_placements().into_iter().next().expect("the Accompaniment's tab");
    let (_, ids) =
        tab.columns.into_iter().find(|(each, _)| *each == Some(heading)).expect("the column");
    layout.setting(ids[0]).expect("its first setting").label()
}

#[test]
fn an_accompaniments_mode_value_stays_in_its_column_in_every_mode() {
    let mut tracker = new_accompaniment_page();
    let columns = mode_value_columns(&mut tracker, accompaniment::MSG_MODE_LABEL);
    assert!(columns[0].is_some(), "the Mode shows its value");
    assert!(
        columns.iter().all(|column| *column == columns[0]),
        "guitar, keys/band and strum start in one column: {columns:?}"
    );
}

#[test]
fn enter_on_the_name_at_the_top_of_an_accompaniments_tab_asks_to_rename_it() {
    let mut tracker = new_accompaniment_page();
    go_to(&mut tracker, &[labels::MSG_NAME_LABEL]);
    press(&mut tracker, &Keys::ENTER);
    let name = made_accompaniment(&tracker);
    let title = Screen::of(&tracker).dialog_title();
    assert!(
        title.as_deref().is_some_and(|title| title.contains(&name)),
        "the rename dialog names the Accompaniment: {title:?}"
    );
}

#[test]
fn a_chords_mode_value_stays_in_its_column_on_a_page_of_rows() {
    let mut tracker = new_generator_page(chords::MSG_LABEL);
    let columns = mode_value_columns(&mut tracker, chords::MSG_MODE_LABEL);
    assert!(columns[0].is_some(), "the Mode shows its value");
    assert!(
        columns.iter().all(|column| *column == columns[0]),
        "each mode's value starts in one column: {columns:?}"
    );
}

#[test]
fn in_guitar_mode_an_accompaniments_fingering_and_strokes_stand_side_by_side() {
    let (width, height) = (80, 24);
    let mut tracker = new_accompaniment_page();
    tracker.resize(width, height);
    let fretting = first_label_under(accompaniment::MSG_FINGERING_HEADING);
    let striking = first_label_under(accompaniment::MSG_STROKES_HEADING);
    let screen = Screen::of(&tracker);
    let headings = screen.row_with(accompaniment::MSG_FINGERING_HEADING);
    assert!(headings.is_some_and(|row| row.contains(accompaniment::MSG_STROKES_HEADING)));
    assert!(screen.row_with(fretting).is_some_and(|row| row.contains(striking)));
    assert_eq!(lines_naming_a_mode(&screen), 1, "only the Mode names a mode");
    go_to(&mut tracker, &[accompaniment::MSG_MODE_LABEL]);
    press(&mut tracker, &Keys::MORE);
    press(&mut tracker, &Keys::MORE);
    assert!(cursor_row_shows(&tracker, accompaniment::MSG_STRUM));
    let screen = Screen::of(&tracker);
    assert!(!screen.shows(accompaniment::MSG_FINGERING_HEADING));
    assert!(!screen.shows(accompaniment::MSG_STROKES_HEADING));
    assert!(screen.shows(labels::MSG_RESTART_LABEL));
    assert_eq!(lines_naming_a_mode(&screen), 1, "only the Mode names a mode");
}

/// The labels of the Accompaniment's settings that show in a mode.
fn labels_shown_in(mode: AccompanimentMode) -> Vec<&'static str> {
    let mut accompaniment =
        GeneratorSettings::of_kind(generators::ACCOMPANIMENT).expect("the kind");
    accompaniment.set(&MODE, Some(mode)).expect("the mode");
    let rows = accompaniment.layout().expect("the layout").into_settings();
    let set = Setlist::empty().expect("an empty set");
    let of_the_set = GeneratorSettingsContext::new(&set);
    rows.into_iter()
        .filter(|row| row.is_visible(&accompaniment, &of_the_set))
        .map(|row| row.label())
        .collect()
}

/// The label of the first setting that shows in a mode and in no other mode.
fn first_label_shown_in(mode: AccompanimentMode) -> &'static str {
    let elsewhere: Vec<&str> =
        [AccompanimentMode::Guitar, AccompanimentMode::KeysBand, AccompanimentMode::Strum]
            .into_iter()
            .filter(|other| *other != mode)
            .flat_map(labels_shown_in)
            .collect();
    labels_shown_in(mode)
        .into_iter()
        .find(|label| !elsewhere.contains(label))
        .expect("a setting shows in the mode alone")
}

/// The one Accompaniment the set holds, by its name.
fn made_accompaniment(tracker: &Tracker) -> String {
    let names = tracker.app.session.document.names_of(generators::ACCOMPANIMENTS);
    names.first().cloned().expect("the Accompaniment made")
}

/// The Mode an Accompaniment's set stores.
fn stored_mode(tracker: &Tracker) -> Option<AccompanimentMode> {
    let name = made_accompaniment(tracker);
    let kind = generators::ACCOMPANIMENT;
    settings_of(tracker, &name, kind).own(&MODE)
}

#[test]
fn an_accompaniments_mode_steps_through_guitar_keys_band_and_strum_by_name() {
    let mut tracker = new_accompaniment_page();
    let fretting = first_label_shown_in(AccompanimentMode::Guitar);
    let strumming = first_label_shown_in(AccompanimentMode::Strum);
    let screen = Screen::of(&tracker);
    assert!(screen
        .row_with(accompaniment::MSG_MODE_LABEL)
        .is_some_and(|row| row.contains(accompaniment::MSG_GUITAR)));
    assert!(screen.shows(fretting));
    assert!(!screen.shows(strumming));
    assert!(!screen.shows(accompaniment::MSG_STYLE_LABEL));
    assert_eq!(stored_mode(&tracker), None, "guitar is the default");
    go_to(&mut tracker, &[accompaniment::MSG_MODE_LABEL]);
    press(&mut tracker, &Keys::MORE);
    assert!(cursor_row_shows(&tracker, accompaniment::MSG_KEYS_BAND));
    let screen = Screen::of(&tracker);
    let style_row = screen.row_with(accompaniment::MSG_STYLE_LABEL);
    assert!(style_row.is_some_and(|row| row.contains(accompaniment::MSG_SHORT_BEAT_CHORDS)));
    assert!(screen.shows(chords::MSG_CHORDS_FROM_LABEL));
    assert!(!screen.shows(fretting));
    assert!(!screen.shows(strumming));
    assert_eq!(stored_mode(&tracker), Some(AccompanimentMode::KeysBand));
    press(&mut tracker, &Keys::MORE);
    assert!(cursor_row_shows(&tracker, accompaniment::MSG_STRUM));
    let screen = Screen::of(&tracker);
    assert!(screen.shows(strumming));
    assert!(!screen.shows(fretting));
    assert!(!screen.shows(accompaniment::MSG_STYLE_LABEL));
    assert_eq!(stored_mode(&tracker), Some(AccompanimentMode::Strum));
    press(&mut tracker, &Keys::LESS);
    press(&mut tracker, &Keys::LESS);
    assert!(cursor_row_shows(&tracker, accompaniment::MSG_GUITAR));
    assert_eq!(stored_mode(&tracker), None, "guitar is stored as nothing");
}

#[test]
fn an_accompaniments_fret_at_zero_shows_its_zero_word() {
    let mut tracker = new_accompaniment_page();
    go_to(&mut tracker, &[accompaniment::MSG_POSITION_LABEL]);
    assert!(cursor_row_shows(&tracker, accompaniment::MSG_OPEN_SHOWN), "the open position");
    go_to(&mut tracker, &[accompaniment::MSG_CAPO_LABEL]);
    assert!(cursor_row_shows(&tracker, accompaniment::MSG_NONE_SHOWN), "no capo");
    go_to(&mut tracker, &[accompaniment::MSG_POSITION_LABEL]);
    press(&mut tracker, &Keys::MORE);
    let first_fret = named(accompaniment::MSG_FRET_NUMBER_SHOWN, &[(fill::NUMBER, 1.into())]);
    assert!(cursor_row_shows(&tracker, &first_fret));
    press(&mut tracker, &Keys::LESS);
    assert!(cursor_row_shows(&tracker, accompaniment::MSG_OPEN_SHOWN));
    let name = made_accompaniment(&tracker);
    let position = settings_of(&tracker, &name, generators::ACCOMPANIMENT).own(&POSITION);
    assert_eq!(position, None, "the open position is stored as nothing");
}

#[test]
fn a_keys_band_accompaniments_style_steps_to_the_next_by_name() {
    let mut tracker = new_accompaniment_page();
    go_to(&mut tracker, &[accompaniment::MSG_MODE_LABEL]);
    press(&mut tracker, &Keys::MORE);
    go_to(&mut tracker, &[accompaniment::MSG_STYLE_LABEL]);
    press(&mut tracker, &Keys::MORE);
    assert!(cursor_row_shows(&tracker, accompaniment::MSG_BOOM_CHICK));
    let name = made_accompaniment(&tracker);
    let kind = generators::ACCOMPANIMENT;
    let style = |tracker: &Tracker| settings_of(tracker, &name, kind).own(&STYLE);
    assert_eq!(style(&tracker), Some(AccompanimentStyle::BoomChick));
    press(&mut tracker, &Keys::LESS);
    assert!(cursor_row_shows(&tracker, accompaniment::MSG_SHORT_BEAT_CHORDS));
    assert_eq!(style(&tracker), None);
}

#[test]
fn every_generators_mode_lists_its_choices_by_name() {
    let tracker = Scenario::GENERATORS_WITH_CELLS.on_generators();
    let mode_place = 1;
    let mut checked = Vec::new();
    for kind in GENERATOR_REGISTRY.iter().map(|entry| entry.name) {
        let holder = GeneratorOwner::Track(TrackRef { name: test_names::LEAD.to_string() });
        let generator_ref = GeneratorRef::BuiltIn { holder, kind, opener_crumbs: Vec::new() };
        let tab = generator_ref.declared_tab(&tracker.app);
        let Some(mode) = tab.and_then(|tab| tab.top.get(mode_place).cloned()) else {
            continue;
        };
        let shown = mode.choice_labels();
        let mut by_name = shown.clone();
        by_name.sort_by_key(|name| name.to_lowercase());
        assert_eq!(shown, by_name, "{kind}");
        if kind == generators::CHORDS {
            assert_eq!(shown[0], chords::MSG_AUTOCHORD_NAME);
        }
        checked.push(kind);
    }
    assert!(checked.contains(&generators::CHORDS), "{checked:?}");
}

#[test]
fn every_field_of_a_declared_generators_tab_shows_a_label() {
    let tracker = Scenario::GENERATORS_WITH_CELLS.on_generators();
    for entry in GENERATOR_REGISTRY {
        let holder = GeneratorOwner::Track(TrackRef { name: test_names::LEAD.to_string() });
        let kind = entry.name;
        let generator_ref = GeneratorRef::BuiltIn { holder, kind, opener_crumbs: Vec::new() };
        let tab = generator_ref.declared_tab(&tracker.app).expect("the kind's tab");
        let fields = tab.top.iter().chain(tab.columns.iter().flat_map(|column| &column.fields));
        for field in fields {
            assert!(!field.display_label().is_empty(), "{kind}: a field shows no label");
        }
    }
}

#[test]
fn a_chords_setting_shows_in_its_mode_alone() {
    let mut tracker = new_generator_page(chords::MSG_LABEL);
    let screen = Screen::of(&tracker);
    assert!(!screen.shows(labels::MSG_EVERY_LABEL), "a progression's length hides in Voicing");
    assert!(screen.shows(chords::MSG_VOICE_LEADING_LABEL), "the voicing shows in every mode");
    go_to(&mut tracker, &[chords::MSG_MODE_LABEL]);
    press(&mut tracker, &Keys::LESS);
    assert!(cursor_row_shows(&tracker, chords::MSG_PROGRESSION_NAME));
    let screen = Screen::of(&tracker);
    assert!(screen.shows(labels::MSG_EVERY_LABEL));
    assert!(!screen.shows(chords::MSG_NOTE_ON_TOP_LABEL), "an Auto chord's setting hides");
    press(&mut tracker, &Keys::LESS);
    press(&mut tracker, &Keys::LESS);
    assert!(cursor_row_shows(&tracker, chords::MSG_AUTOCHORD_NAME));
    let screen = Screen::of(&tracker);
    assert!(screen.shows(chords::MSG_NOTE_ON_TOP_LABEL));
    assert!(!screen.shows(labels::MSG_EVERY_LABEL));
}

#[test]
fn a_chords_voice_leading_left_out_is_on_in_voicing_mode_alone() {
    let mut tracker = new_generator_page(chords::MSG_LABEL);
    let voice_leading = |tracker: &Tracker| {
        Screen::of(tracker).row_with(chords::MSG_VOICE_LEADING_LABEL).map(str::to_string)
    };
    let in_voicing = voice_leading(&tracker);
    go_to(&mut tracker, &[chords::MSG_MODE_LABEL]);
    press(&mut tracker, &Keys::LESS);
    let in_progression = voice_leading(&tracker);
    assert!(in_voicing.is_some() && in_progression.is_some());
    assert_ne!(in_voicing, in_progression, "on in Voicing, off in Progression");
}
