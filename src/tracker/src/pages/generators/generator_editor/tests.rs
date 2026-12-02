// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests of a generator's page: what the keys on its shapes and the cells of its tables write.

use llamatron_names::{file_format, generator_names, keys, test_names};
use llamatron_strings::{labels, marks, shown};

use super::*;
use crate::document::settings::named_in;
use crate::keybindings::{GeneratorsPage as ListKeys, TreeView as TreeKeys};
use crate::keys::shown::first_key;
use crate::main::tracker::Tracker;
use crate::testing::scenarios::Scenario;
use crate::testing::screen_reader::{go_to, press, press_until_visible, Screen};

/// A generator's page, opened from the Generators page.
fn page_of(generator: &str) -> Tracker {
    let mut tracker = Scenario::GENERATORS_WITH_CELLS.on_generators();
    go_to(&mut tracker, &[generator]);
    press(&mut tracker, &ListKeys::EDIT);
    tracker
}

/// The shapes' page with the Density section open.
fn open_density() -> Tracker {
    let mut tracker = page_of(generator_names::SHAPES);
    let density = named_in(labels::MSG_SHAPE_NAMES, file_format::Shape::DENSITY);
    go_to(&mut tracker, &[&density]);
    press(&mut tracker, &TreeKeys::OPEN);
    tracker
}

/// A generator's setting in the set.
fn stored(tracker: &Tracker, generator: &str, kind: &'static str, setting: &str) -> Option<Data> {
    let editor = GeneratorEditor {
        kind,
        name: generator.to_string(),
    };
    let document = &tracker.app.document;
    let generator_ref = editor.generator_ref();
    generator_ref.stored_value(document, setting).cloned()
}

/// Where the cursor's row shows a text.
fn cursor_row_shows(tracker: &Tracker, text: &str) -> bool {
    let screen = Screen::of(tracker);
    screen.cursor_row().is_some_and(|row| row.contains(text))
}

/// A shape's start stepped down to 0% stays there, a start of its own, rather than going back to none.
#[test]
fn a_shapes_start_can_be_nothing_at_all() {
    let mut tracker = open_density();
    let start = named_in(labels::MSG_SHAPE_PART_LABELS, file_format::RampPart::START);
    go_to(&mut tracker, &[&start]);
    press_until_visible(&mut tracker, first_key(&Keys::LESS), &shown::percent(1));
    press(&mut tracker, &Keys::LESS);
    assert!(cursor_row_shows(&tracker, &shown::percent(0)));
    let setting = format!(
        "{}_{}",
        file_format::Shape::DENSITY,
        file_format::RampPart::START
    );
    let written = stored(
        &tracker,
        generator_names::SHAPES,
        generator_names::SHAPES,
        &setting,
    );
    assert_eq!(written, Some(Data::whole(0)));
}

/// A shape's Over stepped back to the whole span leaves the setting out of the file.
#[test]
fn a_shape_over_its_whole_span_writes_no_length() {
    let mut tracker = open_density();
    let over = named_in(labels::MSG_SHAPE_PART_LABELS, file_format::RampPart::OVER);
    go_to(&mut tracker, &[&over]);
    press(&mut tracker, &Keys::LESS);
    assert!(cursor_row_shows(&tracker, labels::MSG_WHOLE_SPAN));
    let setting = format!(
        "{}_{}",
        file_format::Shape::DENSITY,
        file_format::RampPart::OVER
    );
    let written = stored(
        &tracker,
        generator_names::SHAPES,
        generator_names::SHAPES,
        &setting,
    );
    assert_eq!(written, None);
}

/// A musician's cells of a kind of section: Plays turned over sits the musician out and back in, and Played steps among
/// its choices, each written for that kind of section alone, and left out where it is what the musician does unwritten.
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
    let written = stored(
        &tracker,
        generator_names::MUSICIAN,
        generator_names::MUSICIAN,
        generator_names::BY_SECTION,
    );
    assert_eq!(written, None, "nothing is left to write for the verse");
}

/// A drift's cells: a number steps and Bksp empties it, and a scale steps from none to the set's first.
#[test]
fn a_drifts_cells_step_and_empty() {
    let mut tracker = page_of(generator_names::CLIMB);
    let velocity = named_in(
        labels::MSG_DRIFT_VALUE_LABELS,
        file_format::TrackSetting::VELOCITY,
    );
    let first_version = file_format::DRIFT_VERSIONS[0];
    let setting = format!("{first_version}_{}", file_format::TrackSetting::VELOCITY);
    go_to(&mut tracker, &[&velocity]);
    press(&mut tracker, &Keys::MORE);
    let drift = spec::DRIFT;
    let one_up = Some(Data::whole(1));
    assert_eq!(
        stored(&tracker, generator_names::CLIMB, drift, &setting),
        one_up
    );
    press(&mut tracker, &Keys::CLEAR);
    assert_eq!(
        stored(&tracker, generator_names::CLIMB, drift, &setting),
        None
    );
    let scale = named_in(
        labels::MSG_DRIFT_VALUE_LABELS,
        file_format::SongSetting::SCALE,
    );
    go_to(&mut tracker, &[&scale]);
    press(&mut tracker, &Keys::MORE);
    assert!(cursor_row_shows(&tracker, test_names::C_MAJOR));
}
