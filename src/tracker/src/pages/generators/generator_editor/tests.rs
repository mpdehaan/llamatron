// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests what the keys store on a generator's page.

use llamatron_model::objects::choices::shape::{Shape, ShapePart};
use llamatron_model::objects::generators::accompaniment::{
    AccompanimentMode, AccompanimentSettings,
};
use llamatron_model::objects::generators::drift::DriftSettings;
use llamatron_model::objects::generators::musician::MusicianSettings;
use llamatron_model::objects::generators::shapes::ShapesSettings;
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::named_choice::NamedChoice;
use llamatron_names::file_format::{AccompanimentStyle, SECTION_KINDS};
use llamatron_names::{file_format, generator_names, keys, test_names};
use llamatron_strings::generator_texts::{accompaniment, chords};
use llamatron_strings::{labels, marks, shown};

use super::writing::plain_text;
use super::*;
use crate::document::settings::named_in;
use crate::keybindings::{
    ChoiceDialog as ChoiceKeys, GeneratorsPage as ListKeys, TreeView as TreeKeys,
};
use crate::keys::shown::first_key;
use crate::main::tracker::Tracker;
use crate::tables::generator_views::accompaniment::ACCOMPANIMENT;
use crate::tables::generator_views::chords::CHORDS;
use crate::tables::generator_views::{SettingView, VIEWS};
use crate::testing::scenarios::Scenario;
use crate::testing::screen_reader::{go_to, press, press_until_visible, Screen};

fn page_of(generator: &str) -> Tracker {
    let mut tracker = Scenario::GENERATORS_WITH_CELLS.on_generators();
    go_to(&mut tracker, &[generator]);
    press(&mut tracker, &ListKeys::EDIT);
    tracker
}

fn open_density() -> Tracker {
    let mut tracker = page_of(generator_names::SHAPES);
    let density = Shape::Density.shown_name();
    go_to(&mut tracker, &[density]);
    press(&mut tracker, &TreeKeys::OPEN);
    tracker
}

/// A generator's settings as the set holds them.
fn settings_of(tracker: &Tracker, generator: &str, kind: &'static str) -> GeneratorSettings {
    let editor = GeneratorEditor {
        kind,
        name: generator.to_string(),
    };
    let generator_ref = editor.generator_ref();
    generator_ref
        .settings(&tracker.app.document)
        .expect("the generator")
}

fn cursor_row_shows(tracker: &Tracker, text: &str) -> bool {
    let screen = Screen::of(tracker);
    screen.cursor_row().is_some_and(|row| row.contains(text))
}

#[test]
fn a_shapes_start_can_be_nothing_at_all() {
    let mut tracker = open_density();
    let start = ShapePart::Start.shown_name();
    go_to(&mut tracker, &[start]);
    press_until_visible(&mut tracker, first_key(&Keys::LESS), &shown::percent(1));
    press(&mut tracker, &Keys::LESS);
    assert!(cursor_row_shows(&tracker, &shown::percent(0)));
    let settings = settings_of(&tracker, generator_names::SHAPES, generator_names::SHAPES);
    let nothing = 0;
    assert_eq!(
        settings.own_shape_start(file_format::Shape::DENSITY),
        Some(nothing)
    );
}

#[test]
fn a_shape_over_its_whole_span_writes_no_length() {
    let mut tracker = open_density();
    let over = ShapePart::Over.shown_name();
    go_to(&mut tracker, &[over]);
    press(&mut tracker, &Keys::LESS);
    assert!(cursor_row_shows(&tracker, labels::MSG_WHOLE_SPAN));
    let settings = settings_of(&tracker, generator_names::SHAPES, generator_names::SHAPES);
    assert_eq!(settings.own_shape_over(file_format::Shape::DENSITY), None);
}

#[test]
fn a_musician_sits_out_a_section_and_plays_it_another_way() {
    let mut tracker = page_of(generator_names::MUSICIAN);
    let verse = file_format::SectionKind::VERSE;
    go_to(&mut tracker, &[verse, generator_names::HITS]);
    press(&mut tracker, &Keys::TOGGLE);
    assert!(cursor_row_shows(&tracker, marks::MSG_SITS_OUT_SHOWN));
    press(&mut tracker, &Keys::TOGGLE);
    assert!(cursor_row_shows(&tracker, generator_names::HITS));
    tracker.press(keys::RIGHT);
    press_until_visible(
        &mut tracker,
        first_key(&Keys::LESS),
        generator_names::SOFTER,
    );
    press(&mut tracker, &Keys::LESS);
    assert!(cursor_row_shows(&tracker, generator_names::WHOLE));
    let settings = settings_of(
        &tracker,
        generator_names::MUSICIAN,
        generator_names::MUSICIAN,
    );
    let is_unwritten = |kind: &&str| {
        settings.own_plays_in_section(kind).is_none()
            && settings.own_played_in_section(kind).is_none()
    };
    assert!(
        SECTION_KINDS.iter().all(is_unwritten),
        "nothing is left to write for the verse"
    );
}

#[test]
fn a_drifts_cells_step_and_empty() {
    let mut tracker = page_of(generator_names::CLIMB);
    let velocity = named_in(
        labels::MSG_DRIFT_VALUE_LABELS,
        file_format::TrackSetting::VELOCITY,
    );
    let first_version = file_format::DRIFT_VERSIONS[0];
    let value = file_format::TrackSetting::VELOCITY;
    go_to(&mut tracker, &[&velocity]);
    press(&mut tracker, &Keys::MORE);
    let drift = spec::DRIFT;
    let written = |tracker: &Tracker| {
        let settings = settings_of(tracker, generator_names::CLIMB, drift);
        settings.own_version_number(first_version, value)
    };
    let one_up = 1;
    assert_eq!(written(&tracker), Some(one_up));
    press(&mut tracker, &Keys::CLEAR);
    assert_eq!(written(&tracker), None);
    let scale = named_in(
        labels::MSG_DRIFT_VALUE_LABELS,
        file_format::SongSetting::SCALE,
    );
    go_to(&mut tracker, &[&scale]);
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
    screen
        .lines()
        .iter()
        .filter(|line| line.to_lowercase().contains(&mode))
        .count()
}

/// The label of the first setting of the Accompaniment's column under a heading.
fn first_label_under(heading: &str) -> &'static str {
    ACCOMPANIMENT
        .columns
        .iter()
        .filter(|column| column.heading == Some(heading))
        .find_map(|column| column.settings.first().and_then(label_of))
        .expect("a column under the heading")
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
    let mode_label = CHORDS.mode.and_then(label_of).expect("the Chords' Mode");
    let columns = mode_value_columns(&mut tracker, mode_label);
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
    assert!(screen
        .row_with(fretting)
        .is_some_and(|row| row.contains(striking)));
    assert_eq!(
        lines_naming_a_mode(&screen),
        1,
        "only the Mode names a mode"
    );
    go_to(&mut tracker, &[accompaniment::MSG_MODE_LABEL]);
    press(&mut tracker, &Keys::MORE);
    press(&mut tracker, &Keys::MORE);
    assert!(cursor_row_shows(&tracker, accompaniment::MSG_STRUM));
    let screen = Screen::of(&tracker);
    assert!(!screen.shows(accompaniment::MSG_FINGERING_HEADING));
    assert!(!screen.shows(accompaniment::MSG_STROKES_HEADING));
    assert!(screen.shows(labels::MSG_RESTART_LABEL));
    assert_eq!(
        lines_naming_a_mode(&screen),
        1,
        "only the Mode names a mode"
    );
}

/// The label of a setting a toggle or a choice shows.
fn label_of(setting: &SettingView) -> Option<&'static str> {
    match setting {
        SettingView::Toggle(view) => view.setting.label(),
        SettingView::Choice(view) => view.setting.label(),
        SettingView::Track(view) => view.setting.label(),
        _ => None,
    }
}

/// The labels of the settings of the Accompaniment's columns that show in a mode.
fn labels_shown_in(mode: &str) -> Vec<&'static str> {
    ACCOMPANIMENT
        .columns
        .iter()
        .filter(|column| column.modes.iter().any(|each| plain_text(each) == mode))
        .flat_map(|column| column.settings.iter().filter_map(label_of))
        .collect()
}

/// The label of the first setting that shows in a mode and in no other mode.
fn first_label_shown_in(mode: &str) -> &'static str {
    let elsewhere: Vec<&str> = [
        generator_names::GUITAR,
        generator_names::KEYS_BAND,
        generator_names::STRUM,
    ]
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
    let names = tracker
        .app
        .document
        .names_of(generator_names::ACCOMPANIMENTS);
    names.first().cloned().expect("the Accompaniment made")
}

/// The Mode an Accompaniment's set stores.
fn stored_mode(tracker: &Tracker) -> Option<AccompanimentMode> {
    let name = made_accompaniment(tracker);
    let kind = generator_names::ACCOMPANIMENT;
    settings_of(tracker, &name, kind).own_mode()
}

#[test]
fn an_accompaniments_mode_steps_through_guitar_keys_band_and_strum_by_name() {
    let mut tracker = new_accompaniment_page();
    let fretting = first_label_shown_in(generator_names::GUITAR);
    let strumming = first_label_shown_in(generator_names::STRUM);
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
    assert!(screen.shows(accompaniment::MSG_CHORDS_FROM_LABEL));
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
fn a_keys_band_accompaniments_style_steps_to_the_next_by_name() {
    let mut tracker = new_accompaniment_page();
    go_to(&mut tracker, &[accompaniment::MSG_MODE_LABEL]);
    press(&mut tracker, &Keys::MORE);
    go_to(&mut tracker, &[accompaniment::MSG_STYLE_LABEL]);
    press(&mut tracker, &Keys::MORE);
    assert!(cursor_row_shows(&tracker, accompaniment::MSG_BOOM_CHICK));
    let name = made_accompaniment(&tracker);
    let kind = generator_names::ACCOMPANIMENT;
    let style = |tracker: &Tracker| settings_of(tracker, &name, kind).style_word();
    let boom_chick = AccompanimentStyle::BoomChick.word().to_string();
    assert_eq!(style(&tracker), Some(boom_chick));
    press(&mut tracker, &Keys::LESS);
    assert!(cursor_row_shows(
        &tracker,
        accompaniment::MSG_SHORT_BEAT_CHORDS
    ));
    assert_eq!(style(&tracker), None);
}

#[test]
fn every_generators_mode_lists_its_choices_by_name() {
    let tracker = Scenario::GENERATORS_WITH_CELLS.on_generators();
    let mode_place = 1;
    for (kind, _) in VIEWS.iter().filter(|(_, view)| view.mode.is_some()) {
        let editor = GeneratorEditor {
            kind,
            name: kind.to_string(),
        };
        let generator_ref = editor.generator_ref();
        let mut builder = GeneratorFieldBuilder::of(&tracker.app, kind, &generator_ref)
            .expect("a generator's view");
        let tab = builder.tab(kind);
        let shown = tab.top[mode_place].choice_labels();
        let mut by_name = shown.clone();
        by_name.sort_by_key(|name| name.to_lowercase());
        assert_eq!(shown, by_name, "{kind}");
        if *kind == generator_names::CHORDS {
            assert_eq!(shown[0], chords::MSG_AUTO_CHORD_MODE);
        }
    }
}
