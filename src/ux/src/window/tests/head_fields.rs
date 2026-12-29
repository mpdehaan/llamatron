// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The fields above a settings page's labeled columns (a scene's and a track's Name, a Chords' Mode): their values start
//! where the first column's values start, a page's name is in one box with the rows under it, and the arrows go through
//! them to the columns.

use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::registry::GENERATOR_REGISTRY;
use llamatron_model::objects::generators::{accompaniment, chords};
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_strings::labels::{
    MSG_ACTIVE_SONG_LABEL, MSG_DESCRIPTION_LABEL, MSG_ENABLED_LABEL, MSG_EVERY_LABEL,
    MSG_GENRE_LABEL, MSG_NAME_LABEL, MSG_PLAYING_HEADING, MSG_SONG_TAB, MSG_SUBGENRE_LABEL,
    MSG_TEMPO_LABEL, MSG_VELOCITY_PERCENT_LABEL,
};
use llamatron_strings::synths::MSG_PRESET_LABEL;

use crate::description::details::{UiColumnGroupDescription, UiColumnMeasure};
use crate::testing::constants::{TEST_SCENE, TEST_TRACK};
use crate::testing::live_pages::{
    added_generator_name, click_tab, open_page, reader_on_generator, window_with_every_generator,
};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;

/// The kinds of generator that have rows under Enabled over their columns, and each of those rows in order.
const UNDER_ENABLED: [(&str, &str); 3] = [
    (generators::CHORDS, chords::MSG_MODE_LABEL),
    (generators::ACCOMPANIMENT, accompaniment::MSG_MODE_LABEL),
    (generators::ACCOMPANIMENT, MSG_PRESET_LABEL),
];

/// The kinds of generator that have a Mode, and each mode in its list.
const MODES: [(&str, &[&str]); 2] = [
    (
        generators::ACCOMPANIMENT,
        &[accompaniment::MSG_GUITAR, accompaniment::MSG_KEYS_BAND, accompaniment::MSG_STRUM],
    ),
    (
        generators::CHORDS,
        &[
            chords::MSG_AUTOCHORD_NAME,
            chords::MSG_FOLLOW_PROGRESSION_NAME,
            chords::MSG_PROGRESSION_NAME,
            chords::MSG_VOICING_NAME,
        ],
    ),
];

/// The labels of each box of a row of boxes.
fn box_labels(group: &UiColumnGroupDescription) -> Vec<Vec<&str>> {
    let fields = group.columns.iter().map(|column| &column.fields);
    fields.map(|fields| fields.iter().map(|field| field.label.as_str()).collect()).collect()
}

/// The labels of each box of the page shown, by its row of boxes.
fn boxes(reader: &UiDescriptionReader) -> Vec<Vec<Vec<&str>>> {
    let groups = reader.details().map(|page| &page.groups).into_iter().flatten();
    groups.map(box_labels).collect()
}

/// The arrow goes from the cursor's place through the fields of labels, one a press.
fn assert_arrow_goes_through(reader: &mut UiDescriptionReader, arrow: Key, labels: &[&str]) {
    for label in labels {
        reader.press(arrow);
        assert_eq!(reader.cursor_name().as_deref(), Some(*label));
    }
}

/// The measure of the column above the labeled columns holding a field of a label, and the measure of the first
/// labeled column, the page's last group's first, on the page shown.
fn above_and_first(
    reader: &UiDescriptionReader,
    label: &str,
) -> Option<(UiColumnMeasure, UiColumnMeasure)> {
    let groups = &reader.details()?.groups;
    let (columns, above) = groups.split_last()?;
    let columns_above = above.iter().flat_map(|group| &group.columns);
    let mut holding =
        columns_above.filter(|column| column.fields.iter().any(|field| field.label == label));
    Some((holding.next()?.measure, columns.columns.first()?.measure))
}

/// The field of a label above the labeled columns gives its label the room of the first column's labels.
fn assert_value_starts_with_first_columns(reader: &UiDescriptionReader, label: &str) {
    let measures = above_and_first(reader, label);
    assert!(measures.is_some(), "{label} stands above the page's columns");
    if let Some((above, first)) = measures {
        assert_eq!(
            above.label_cells, first.label_cells,
            "{label}'s value starts where the first column's do"
        );
    }
}

/// On a scene's Settings tab, Name's value starts where the first column's values start, under Name's label as wide as
/// the column's labels (Section's).
#[test]
fn a_scenes_name_starts_its_value_where_the_first_columns_values_start() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(TEST_SCENE, UiClickCount::Double), "the scene opens");
    assert_value_starts_with_first_columns(&reader, MSG_NAME_LABEL);
}

/// On a track's page, Name's value starts where the first column's values start.
#[test]
fn a_tracks_name_starts_its_value_where_the_first_columns_values_start() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(TEST_TRACK, UiClickCount::Double), "the track opens");
    assert_value_starts_with_first_columns(&reader, MSG_NAME_LABEL);
}

/// On a clip's and on a track's Chords tab, Down goes from Enabled to Mode and from there to the first setting of
/// the columns, Every in Progression mode and Voice leading in Voicing mode, and Up back the same way.
#[test]
fn a_chords_mode_is_right_below_enabled_over_the_columns() {
    let mut on_clip = UiDescriptionReader::new();
    on_clip.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double);
    let mut on_track = UiDescriptionReader::new();
    assert!(on_track.click(TEST_TRACK, UiClickCount::Double), "the track opens");
    let pages = [(on_clip, MSG_EVERY_LABEL), (on_track, chords::MSG_VOICE_LEADING_LABEL)];
    for (mut reader, first_of_columns) in pages {
        assert!(reader.click(chords::MSG_TAB_LABEL, UiClickCount::Single));
        assert!(reader.move_to(MSG_ENABLED_LABEL), "the cursor reaches Enabled");
        for label in [chords::MSG_MODE_LABEL, first_of_columns] {
            reader.press(Key::Down);
            assert_eq!(reader.cursor_name().as_deref(), Some(label));
        }
        for label in [chords::MSG_MODE_LABEL, MSG_ENABLED_LABEL] {
            reader.press(Key::Up);
            assert_eq!(reader.cursor_name().as_deref(), Some(label));
        }
    }
}

/// Choosing another mode moves nothing in the first box of a generator: its labels and its values start where they did,
/// and the values of the box under it start in line with them.
#[test]
fn a_mode_chosen_leaves_the_first_box_where_it_is() {
    for (kind, modes) in MODES {
        let mut reader = reader_on_generator(kind);
        let before = above_and_first(&reader, chords::MSG_MODE_LABEL).map(|(above, _)| above);
        for mode in modes {
            assert!(reader.click(chords::MSG_MODE_LABEL, UiClickCount::Single));
            assert!(reader.click_subwindow_row(mode), "{mode} is offered");
            let shown = above_and_first(&reader, chords::MSG_MODE_LABEL).map(|(above, _)| above);
            assert_eq!(shown, before, "{kind} in {mode}");
            assert_value_starts_with_first_columns(&reader, chords::MSG_MODE_LABEL);
        }
    }
}

/// Velocity is the last setting of Playing on a scene's and a clip's Settings.
#[test]
fn velocity_is_the_last_of_playing_on_settings() {
    let mut on_scene = UiDescriptionReader::new();
    assert!(on_scene.click(TEST_SCENE, UiClickCount::Double), "the scene opens");
    let mut on_clip = UiDescriptionReader::new();
    on_clip.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double);
    for reader in [on_scene, on_clip] {
        let groups = reader.details().map(|page| &page.groups).into_iter().flatten();
        let mut columns = groups.flat_map(|group| &group.columns);
        let playing = columns.find(|column| column.heading.as_deref() == Some(MSG_PLAYING_HEADING));
        let last = playing.and_then(|column| column.fields.last()).expect("Playing");
        assert_eq!(last.label, MSG_VELOCITY_PERCENT_LABEL);
    }
}

/// On the Song tab the choice of the song, its name, description, genre and subgenre are one box, over one box that
/// starts with Tempo, with nothing beside either; and the arrows go through the box to Tempo and back.
#[test]
fn what_describes_a_song_is_under_its_name_in_the_one_box_over_its_settings() {
    let mut window = window_with_every_generator();
    open_page(&mut window, &PageAddress::SetFile);
    click_tab(&mut window, MSG_SONG_TAB);
    let mut reader = UiDescriptionReader::of(window);
    let shown = boxes(&reader);
    let under_name = [MSG_DESCRIPTION_LABEL, MSG_GENRE_LABEL, MSG_SUBGENRE_LABEL];
    let top = [&[MSG_ACTIVE_SONG_LABEL, MSG_NAME_LABEL], &under_name[..]].concat();
    assert_eq!(shown[0], [&top[..]]);
    assert_eq!(shown[1][0][0], MSG_TEMPO_LABEL);
    let across: Vec<usize> = shown.iter().map(Vec::len).collect();
    assert_eq!(across, [1, 1], "two boxes, one under the other");
    assert!(reader.click(MSG_NAME_LABEL, UiClickCount::Single));
    assert_arrow_goes_through(&mut reader, Key::Down, &under_name);
    assert_arrow_goes_through(&mut reader, Key::Down, &[MSG_TEMPO_LABEL]);
    let back: Vec<&str> = top.into_iter().rev().collect();
    assert_arrow_goes_through(&mut reader, Key::Up, &back);
}

/// On the page of a named generator of every kind, its name, Enabled and the row its kind has over its columns are one
/// box, the first of the page, and Down goes from its name through them.
#[test]
fn a_generators_name_is_in_one_box_with_the_rows_over_its_columns_whatever_its_kind() {
    for entry in GENERATOR_REGISTRY {
        let mut window = window_with_every_generator();
        let name = added_generator_name(entry.name);
        open_page(&mut window, &PageAddress::Item { mode: SidebarMode::Generators, name });
        let mut reader = UiDescriptionReader::of(window);
        let of_kind = UNDER_ENABLED.iter().filter(|(kind, _)| *kind == entry.name);
        let under: Vec<&str> =
            [MSG_ENABLED_LABEL].into_iter().chain(of_kind.map(|(_, label)| *label)).collect();
        let whole = [&[MSG_NAME_LABEL], &under[..]].concat();
        assert_eq!(boxes(&reader)[0], [whole], "{}", entry.name);
        assert!(reader.click(MSG_NAME_LABEL, UiClickCount::Single));
        assert_arrow_goes_through(&mut reader, Key::Down, &under);
    }
}
