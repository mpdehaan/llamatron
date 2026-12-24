// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tiles of a track's Instrument page: a tile for each part of its sound, chosen as a tab is; the arrows reaching
//! every setting under them and every field above them; a modulator that no route reads marked unused; and what each
//! Engine shows.

use std::collections::HashSet;

use llamatron_model::commands::command::Command;
use llamatron_model::pages::page_tab::TabTile;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_strings::labels::{
    MSG_FLUIDSYNTH_ENGINE, MSG_MIDI_ENGINE, MSG_OFF_ENGINE, MSG_OTHER_TRACK_ENGINE,
};
use llamatron_strings::synths::{
    MSG_AMP_TAB, MSG_FILTER_TAB, MSG_LFOS_TAB, MSG_MATRIX_TAB, MSG_OSCILLATORS_TAB, MSG_OUTPUT_TAB,
    MSG_PART_TYPE_LABEL, MSG_VOICE_TAB,
};
use llamatron_synthesis::synth::oscillators::kit::text::MSG_LEVEL;

use crate::description::details::{UiColumnDescription, UiColumnFrame, UiFieldDescription};
use crate::testing::constants::{ENGINE_FIELD, KIT_TRACK, MATRIX_TRACK, PRESET_FIELD, TEST_TRACK};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::tests::instrument_page::on_drone;

const ENVELOPES: [&str; 3] = ["Env 1 (amp)", "Env 2 (filter)", "Env 3"];
const EFFECTS: [&str; 4] = ["FX 1", "FX 2", "FX 3", "FX 4"];
/// How many tabs share the Modulators' tile, and a kit's drums' tile.
const MODULATORS: usize = 4;
const DRUMS: usize = 12;
/// Two parts whose types have settings in several boxes, by the title of their tabs, each with the heading and the label
/// of the field that chooses its type; and the most types that a test goes through.
const PARTS_OF_MANY_TYPES: [(&str, Option<&str>, &str); 2] = [
    (MSG_OSCILLATORS_TAB, None, MSG_PART_TYPE_LABEL),
    (EFFECTS[0], Some(EFFECTS[0]), MSG_PART_TYPE_LABEL),
];
const MOST_TYPES: usize = 100;
/// The headings of Drone's boxes, those one under another together.
const DRONE_STACKS: [&[&str]; 3] =
    [&["Oscillators", "PULSES"], &["SWARM", "TONE"], &["DIRT", "SWEEP"]];
const ARROWS: [Key; 4] = [Key::Down, Key::Up, Key::Right, Key::Left];

/// A track's Instrument page, opened by clicks.
fn on_instrument(track: &str) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.open_instrument(track), "the track's Instrument page opens");
    reader
}

/// The tile of each tab of the page, in order.
fn tiles(reader: &UiDescriptionReader) -> Vec<TabTile> {
    let labels = reader.details().map(|page| page.tabs.labels.clone()).unwrap_or_default();
    labels.into_iter().filter_map(|label| label.tile).collect()
}

/// Some names as the tiles show them, in capitals.
fn in_capitals(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_uppercase()).collect()
}

/// The titles of the page's tiles in order, a tile that several tabs share named once.
fn tile_titles(reader: &UiDescriptionReader) -> Vec<String> {
    let mut titles: Vec<String> = tiles(reader).into_iter().map(|tile| tile.title).collect();
    titles.dedup();
    titles
}

/// A choice made in a field's dropdown.
fn choose_in(reader: &mut UiDescriptionReader, field: &str, choice: &str) {
    assert!(reader.click(field, UiClickCount::Single), "{field}'s dropdown opens");
    assert!(reader.click_subwindow_row(choice), "{choice} is offered");
}

/// The tiles' parts that are modulators.
fn modulators(reader: &UiDescriptionReader) -> impl Iterator<Item = TabTile> {
    let title = MSG_LFOS_TAB.to_uppercase();
    tiles(reader).into_iter().filter(move |tile| tile.title == title)
}

#[test]
fn every_part_of_a_synths_sound_has_a_tile() {
    let after_the_drums = [vec![MSG_FILTER_TAB, MSG_AMP_TAB]];
    let last = [vec![MSG_LFOS_TAB, MSG_MATRIX_TAB], EFFECTS.to_vec(), vec![MSG_OUTPUT_TAB]];
    let of_a_kit = [vec![MSG_OSCILLATORS_TAB], after_the_drums.concat(), last.concat()].concat();
    let kit = on_instrument(KIT_TRACK);
    assert_eq!(
        tile_titles(&kit),
        in_capitals(&of_a_kit),
        "a kit's drums take the envelopes' place"
    );
    let of_drums = tiles(&kit).into_iter().filter(|tile| tile.place == tiles(&kit)[0].place);
    assert_eq!(of_drums.count(), DRUMS);

    let synth = on_instrument(TEST_TRACK);
    let of_a_synth =
        [vec![MSG_OSCILLATORS_TAB], after_the_drums.concat(), ENVELOPES.to_vec(), last.concat()];
    assert_eq!(tile_titles(&synth), in_capitals(&of_a_synth.concat()));
    assert_eq!(modulators(&synth).count(), MODULATORS);
}

/// Tab and Shift+Tab, Right and Left, and a click choose a tile as they choose a tab.
#[test]
fn the_keys_of_tabs_and_a_click_choose_a_tile() {
    let mut reader = on_instrument(TEST_TRACK);
    assert_eq!(reader.chosen_tab(), Some(MSG_OSCILLATORS_TAB), "the first as the page opens");
    for (key, chosen) in [
        (Key::Tab, MSG_FILTER_TAB),
        (Key::Tab, MSG_AMP_TAB),
        (Key::ShiftTab, MSG_FILTER_TAB),
        (Key::Right, MSG_AMP_TAB),
        (Key::Left, MSG_FILTER_TAB),
    ] {
        reader.press(key);
        assert_eq!(reader.chosen_tab(), Some(chosen), "{key:?}");
    }
    assert!(reader.click(MSG_MATRIX_TAB, UiClickCount::Single));
    assert_eq!(reader.chosen_tab(), Some(MSG_MATRIX_TAB));
}

/// The places of some fields.
fn places<'a>(fields: impl Iterator<Item = &'a UiFieldDescription>) -> Vec<Focus> {
    fields.filter_map(|field| Some(Focus::Field(field.id()?.clone()))).collect()
}

/// Every place the arrows reach from the tab shown without another tab being shown.
fn reached_by_arrows(reader: &mut UiDescriptionReader) -> Vec<Focus> {
    let tab = reader.chosen_tab().map(str::to_string).expect("a tab is shown");
    let start = reader.tab_place(&tab);
    let mut reached = vec![start];
    let mut gone_from = 0;
    while let Some(place) = reached.get(gone_from).cloned() {
        gone_from += 1;
        for arrow in ARROWS {
            assert!(reader.click_place(&place, UiClickCount::Single), "{place:?} is shown");
            if reader.is_subwindow_open() {
                reader.press(Key::Escape);
            }
            reader.press(arrow);
            let is_on_tab = reader.chosen_tab() == Some(tab.as_str());
            let cursor = reader.cursor().filter(|_| is_on_tab);
            if !is_on_tab {
                assert!(reader.click(&tab, UiClickCount::Single));
            }
            let is_new = cursor.as_ref().is_some_and(|cursor| !reached.contains(cursor));
            reached.extend(cursor.filter(|_| is_new));
        }
    }
    reached
}

/// The arrows reach every setting of the part shown, in every box, and every field above the tiles.
fn assert_arrows_reach_every_field(reader: &mut UiDescriptionReader, shown: &str) {
    let reached = reached_by_arrows(reader);
    let page = reader.details().expect("the Instrument page");
    let missed: Vec<String> = page
        .fields()
        .filter(|field| !places(std::iter::once(*field)).iter().all(|at| reached.contains(at)))
        .map(|field| field.label.clone())
        .collect();
    assert!(missed.is_empty(), "{shown}: no arrow reaches {missed:?}");
}

/// The boxes of the part shown, by the names of their settings, a column after another.
fn shown_boxes(reader: &UiDescriptionReader) -> Vec<Vec<String>> {
    let groups = reader.details().into_iter().flat_map(|page| &page.groups);
    let labels = |column: &UiColumnDescription| {
        column.fields.iter().map(|field| field.label.clone()).collect()
    };
    groups.flat_map(|group| &group.columns).map(labels).collect()
}

/// Parts with the same boxes, such as a synth's envelopes, are gone over once.
#[test]
fn the_arrows_reach_every_setting_of_every_part() {
    let mut seen = HashSet::new();
    for track in [TEST_TRACK, KIT_TRACK] {
        let mut reader = on_instrument(track);
        for title in reader.tab_titles() {
            assert!(reader.click(&title, UiClickCount::Single));
            if seen.insert(shown_boxes(&reader)) {
                assert_arrows_reach_every_field(&mut reader, &title);
            }
        }
    }
}

/// Every type of oscillators and every effect, whose settings are in more boxes than any other part's.
#[test]
fn the_arrows_reach_every_setting_of_every_type() {
    for (part, heading, label) in PARTS_OF_MANY_TYPES {
        let mut reader = on_instrument(MATRIX_TRACK);
        assert!(reader.click(part, UiClickCount::Single));
        let mut seen = HashSet::new();
        for _ in 0..MOST_TYPES {
            let kind = reader.value(label).unwrap_or_default().to_string();
            if !seen.insert(kind.clone()) {
                break;
            }
            assert_arrows_reach_every_field(&mut reader, &kind);
            let type_field = reader.field_place(heading, label);
            assert!(reader.click_place(&type_field, UiClickCount::Single));
            reader.press(Key::Escape);
            reader.press(Key::Character(']'));
        }
        assert!(seen.len() > 1, "{part} has several types: {seen:?}");
    }
}

/// Drone has the most settings of any type: its boxes are in four stacks beside each other, the short ones one under
/// another, so that only down is there more to scroll to.
#[test]
fn drones_short_boxes_are_one_under_another() {
    let reader = on_drone();
    let page = reader.details().expect("the Instrument page");
    let headings: Vec<Vec<String>> = page.groups[0]
        .stacks()
        .iter()
        .map(|stack| stack.iter().filter_map(|columns| columns[0].heading.clone()).collect())
        .collect();
    assert_eq!(headings, DRONE_STACKS);
}

/// Down and then Up comes back to where it began, also from the foot of a box to the box under it and in a box's second
/// column.
#[test]
fn down_and_then_up_comes_back_in_boxes_one_under_another() {
    let mut reader = on_instrument(TEST_TRACK);
    let page = reader.details().expect("the Instrument page");
    let is_stacked = |column: &UiColumnDescription| column.frame == UiColumnFrame::Stacked;
    let mut columns = page.groups.iter().flat_map(|group| &group.columns);
    assert!(columns.any(is_stacked), "the synth's oscillators have a box under another");
    for place in places(page.column_fields()) {
        assert!(reader.click_place(&place, UiClickCount::Single));
        if reader.is_subwindow_open() {
            reader.press(Key::Escape);
        }
        reader.press(Key::Down);
        if reader.cursor().as_ref() != Some(&place) {
            reader.press(Key::Up);
            assert_eq!(reader.cursor(), Some(place), "Down and then Up");
        }
    }
}

/// Up from the tiles reaches the fields above them, and Down from those the tile shown.
#[test]
fn up_from_the_tiles_reaches_the_line_above_and_down_comes_back() {
    let mut reader = on_instrument(TEST_TRACK);
    assert!(reader.click(MSG_FILTER_TAB, UiClickCount::Single));
    reader.press(Key::Up);
    assert_eq!(reader.cursor_name().as_deref(), Some(ENGINE_FIELD));
    reader.press(Key::Right);
    assert_eq!(reader.cursor_name().as_deref(), Some(MSG_PART_TYPE_LABEL));
    reader.press(Key::Down);
    assert_eq!(reader.cursor(), Some(reader.tab_place(MSG_FILTER_TAB)));
}

/// The action of the button above the tiles that the cursor is on.
fn button_cursor(reader: &UiDescriptionReader) -> Option<Command> {
    reader.details().and_then(|page| page.button_cursor)
}

/// The buttons follow Preset on the line above the tiles: Right from Preset goes along them to the last, ENTER presses
/// the one under the cursor, Left comes back to Preset, Down goes to the tile shown, and Down from the last setting stays.
#[test]
fn right_from_preset_goes_along_the_buttons_and_left_comes_back() {
    let mut reader = on_instrument(TEST_TRACK);
    let buttons = reader.page_buttons();
    assert!(reader.click(MSG_AMP_TAB, UiClickCount::Single));
    for key in [Key::Up, Key::Right, Key::Right] {
        reader.press(key);
    }
    assert_eq!(reader.cursor_name().as_deref(), Some(PRESET_FIELD));
    for button in &buttons {
        reader.press(Key::Right);
        assert_eq!(button_cursor(&reader), Some(*button));
    }
    reader.press(Key::Right);
    assert_eq!(button_cursor(&reader), buttons.last().copied(), "Right stops at the last");
    while button_cursor(&reader).is_some_and(|button| button != Command::Listen) {
        reader.press(Key::Left);
    }
    reader.press(Key::Enter);
    assert!(reader.window().is_playing(), "ENTER on Listen listens");
    reader.press(Key::Enter);
    while button_cursor(&reader).is_some() {
        reader.press(Key::Left);
    }
    assert_eq!(reader.cursor_name().as_deref(), Some(PRESET_FIELD), "Left from the first");
    reader.press(Key::Right);
    reader.press(Key::Down);
    assert_eq!(reader.cursor(), Some(reader.tab_place(MSG_AMP_TAB)));

    let settings = reader.details().map(|page| page.column_fields().count()).unwrap_or_default();
    for _ in 0..=settings {
        reader.press(Key::Down);
    }
    assert_eq!(button_cursor(&reader), None, "Down from the last setting");
    assert!(matches!(reader.cursor(), Some(Focus::Field(_))));
}

/// Opening the page, choosing every tile and leaving it changes nothing: no unsaved change and no undo step.
#[test]
fn looking_at_every_part_changes_nothing() {
    for track in [TEST_TRACK, KIT_TRACK, MATRIX_TRACK] {
        let mut reader = UiDescriptionReader::new();
        let changes = |reader: &UiDescriptionReader| {
            let document = &reader.window().session.document;
            (document.is_dirty(), document.undo_step_count(), document.setlist().clone())
        };
        let before = changes(&reader);
        assert!(reader.open_instrument(track), "the track's Instrument page opens");
        for title in reader.tab_titles() {
            assert!(reader.click(&title, UiClickCount::Single));
            assert!(reader.wait_for_pictures());
        }
        reader.press(Key::Escape);
        assert!(changes(&reader) == before, "{track}");
    }
}

/// A drum's pictures on its tile are as high as its Level: a step of the Level down lowers them at once, those of no
/// other drum.
#[test]
fn a_drums_pictures_are_as_high_as_its_level() {
    let mut reader = on_instrument(KIT_TRACK);
    let levels = |reader: &UiDescriptionReader| -> Vec<u32> {
        tiles(reader).iter().map(|tile| tile.level_percent).collect()
    };
    let shown = |reader: &UiDescriptionReader| {
        reader.value(MSG_LEVEL).and_then(|text| text.trim_end_matches('%').trim().parse().ok())
    };
    let before = levels(&reader);
    assert_eq!(shown(&reader), Some(before[0]));
    assert!(reader.click(MSG_LEVEL, UiClickCount::Single), "the drum has a Level");
    reader.press(Key::Character('['));
    let after = levels(&reader);
    assert_eq!(shown(&reader), Some(after[0]));
    assert!(after[0] < before[0]);
    assert_eq!(after[1..], before[1..], "no other drum");
}

/// Each part's settings are in boxes, the first headed by the part's own name, no two boxes by one name.
#[test]
fn every_parts_settings_are_in_boxes_under_headings() {
    let mut reader = on_instrument(TEST_TRACK);
    for label in reader.details().map(|page| page.tabs.labels.clone()).unwrap_or_default() {
        assert!(reader.click(&label.title, UiClickCount::Single));
        let page = reader.details().expect("the Instrument page");
        let columns: Vec<_> = page.groups.iter().flat_map(|group| &group.columns).collect();
        if label.title == MSG_MATRIX_TAB {
            assert!(columns.is_empty() && page.table.is_some(), "the table alone");
            continue;
        }
        let heading = columns.first().and_then(|column| column.heading.clone());
        assert_eq!(heading, Some(label.title.clone()));
        let headings: Vec<String> = columns
            .iter()
            .filter_map(|column| column.heading.as_ref().map(|heading| heading.to_uppercase()))
            .collect();
        let distinct: HashSet<&String> = headings.iter().collect();
        assert_eq!(distinct.len(), headings.len(), "{}: {headings:?}", label.title);
    }
}

/// The modulators that no route of the Mod Matrix reads are marked so, and one is marked no more once a route reads it.
#[test]
fn a_modulator_that_no_route_reads_is_marked_unused() {
    let reader = on_instrument(MATRIX_TRACK);
    let of_modulators: Vec<bool> = modulators(&reader).map(|tile| tile.is_unused).collect();
    assert_eq!(of_modulators, [false, true, true, true], "the track's one route reads Mod 1");
}

/// Sampled sounds show their Voice, the effects and Output; every other Engine shows its settings with no tile.
#[test]
fn each_engine_shows_the_parts_it_has() {
    let mut reader = on_instrument(TEST_TRACK);
    choose_in(&mut reader, ENGINE_FIELD, MSG_FLUIDSYNTH_ENGINE);
    let of_sampled = [vec![MSG_VOICE_TAB], EFFECTS.to_vec(), vec![MSG_OUTPUT_TAB]].concat();
    assert_eq!(tile_titles(&reader), in_capitals(&of_sampled));
    for engine in [MSG_MIDI_ENGINE, MSG_OTHER_TRACK_ENGINE, MSG_OFF_ENGINE] {
        choose_in(&mut reader, ENGINE_FIELD, engine);
        assert_eq!(tile_titles(&reader), Vec::<String>::new(), "{engine}");
        assert_eq!(reader.value(ENGINE_FIELD), Some(engine));
    }
}
