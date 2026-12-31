// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a person moves over and opens the pages of the tests' set: Arrange's cursor and what it opens, each page's
//! tabs, columns and pickers, the sidebar's cursor and groups, and the stress table.

use std::path::Path;

use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::DRAW_NAMES;
use llamatron_model::objects::choices::time_lengths::LONGEST_BARS;
use llamatron_model::objects::generators::{accompaniment, timing};
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::pages::is_pattern_drawing;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::KeyRegion;
use llamatron_strings::labels::{
    PageName, MSG_DETAILS_TAB, MSG_ENTRY_SIZE_LABEL, MSG_FADES_TAB, MSG_NAME_LABEL,
    MSG_OVER_RAMP_PART, MSG_PATTERN_ORDER_LABEL, MSG_RESET_DRAWS_TAB, MSG_RESET_LABEL,
    MSG_SET_DEFAULTS_TAB, MSG_SONG_SETTINGS_TAB, MSG_STEP_SIZE_LABEL, MSG_TIME_SIGNATURE_LABEL,
    MSG_TRACK_SETTINGS_TAB,
};
use llamatron_strings::marks::MSG_CONFIGURE_STEPS;
use llamatron_strings::messages::MSG_PATTERN_FOR_CLIP_TITLE;
use llamatron_strings::synths::MSG_OSCILLATORS_TAB;
use llamatron_strings::text::labels::MSG_EXISTING_PATTERN_CHOICE;
use llamatron_strings::text::window::{ActionTitle, MSG_WINDOW_ADD_ROW};
use llamatron_strings::{fill, named, shown};

use crate::description::details::UiFieldControl;
use crate::description::list::UiListDescription;
use crate::description::page::UiPageDescription;
use crate::looks::measures::GAUGE_SEGMENTS;
use crate::testing::constants::{JUMP_KEY, TEST_SCENE, TEST_TRACK};
use crate::testing::{window_of, UiDescriptionReader};
use crate::window::input::UiClickCount;
use crate::window::tests::context_bar::test_names::CLIP;
use crate::window::tests::part_tiles::choose_in;
use crate::window::UiWindow;

/// Press a key until the cursor stops moving, and say where it stopped.
fn press_to_edge(reader: &mut UiDescriptionReader, key: Key) -> Option<Focus> {
    loop {
        let before = reader.cursor();
        reader.step(key);
        if reader.cursor() == before {
            return before;
        }
    }
}

#[test]
fn the_arrows_move_over_arranges_headers_and_cells_and_stop_at_every_edge() {
    let mut reader = UiDescriptionReader::new();
    press_to_edge(&mut reader, Key::Left);
    let (first_scene, first_track) = ("intro", "chords");
    let corner = Some(reader.corner());
    let over_the_scenes = press_to_edge(&mut reader, Key::Up);
    assert_eq!(over_the_scenes, corner, "the song's square is over the scenes");
    reader.press(Key::Down);
    assert_eq!(reader.cursor(), Some(reader.scene_header(first_scene)));
    reader.press(Key::Right);
    let first_header = Some(reader.track_header(first_track));
    assert_eq!(press_to_edge(&mut reader, Key::Up), first_header);
    assert_eq!(press_to_edge(&mut reader, Key::Left), corner);
    let drums_plus = Some(reader.add_drum_track_place(None));
    assert_eq!(press_to_edge(&mut reader, Key::Right), drums_plus);
    let (last_track, last_scene) = ("drums", "ending");
    let lowest_plus = Some(reader.add_drum_track_place(Some(last_scene)));
    assert_eq!(press_to_edge(&mut reader, Key::Down), lowest_plus, "the + column runs down");
    reader.press(Key::Left);
    assert_eq!(reader.cursor(), Some(reader.cell(last_track, last_scene)));
    press_to_edge(&mut reader, Key::Left);
    let add_scene = Some(reader.add_scene_place());
    assert_eq!(press_to_edge(&mut reader, Key::Down), add_scene);
    assert_eq!(press_to_edge(&mut reader, Key::Right), add_scene);
}

/// Right pressed until the cursor stops: each place it was on after the one it started on.
fn walk_right(reader: &mut UiDescriptionReader) -> Vec<Focus> {
    let mut reached = Vec::new();
    loop {
        let before = reader.cursor();
        reader.step(Key::Right);
        match reader.cursor() {
            Some(place) if reader.cursor() != before => reached.push(place),
            _ => return reached,
        }
    }
}

/// The places of a row of Arrange's grid after its first, as the window describes them, the row of the headers being the
/// first.
fn row_after_its_first(reader: &UiDescriptionReader, row: usize) -> Vec<Focus> {
    let grid = match reader.page() {
        Some(UiPageDescription::Arrange(arrange)) => arrange.grid(),
        _ => Vec::new(),
    };
    let places = grid.into_iter().nth(row).into_iter().flatten().flatten();
    places.map(|(_, place)| place).skip(1).collect()
}

/// On a set whose file lists its drum tracks first, Right from the first scene's header goes to each track's cell of
/// the scene, the melodic tracks' "+" column, each drum track's cell and the drums' "+" column; from the song's square
/// it goes to each track's header and both "+" (3262).
#[test]
fn right_reaches_each_drum_track_and_both_plus_columns_on_a_scene_and_the_headers_where_the_drums_come_first(
) {
    let set = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/by_genre/video_game/incoming_message.yml"
    );
    let mut reader = UiDescriptionReader::of(window_of(Path::new(set)));
    let (headers, first_scene) = (0, 1);
    let pluses = both_pluses(&reader, reader.cursor_name().as_deref());
    let reached = walk_right(&mut reader);
    assert!(pluses.iter().all(|plus| reached.contains(plus)), "{reached:?}");
    assert_eq!(reached, row_after_its_first(&reader, first_scene));
    press_to_edge(&mut reader, Key::Up);
    press_to_edge(&mut reader, Key::Left);
    assert_eq!(reader.cursor(), Some(reader.corner()));
    assert_eq!(walk_right(&mut reader), row_after_its_first(&reader, headers));
}

/// The melodic tracks' "+" and the drums', on a scene's row or beside the tracks' names.
fn both_pluses(reader: &UiDescriptionReader, scene: Option<&str>) -> Vec<Focus> {
    vec![reader.add_melodic_track_place(scene), reader.add_drum_track_place(scene)]
}

/// On a song with no scenes the cursor starts on the corner, so that the arrows reach the "+" columns and the "+" that
/// adds a scene.
#[test]
fn on_a_song_of_no_scenes_the_cursor_starts_on_the_corner_and_reaches_every_plus() {
    let set =
        concat!(env!("CARGO_MANIFEST_DIR"), "/../tests_sets/data/opening/kit_voices_short.yml");
    let mut reader = UiDescriptionReader::of(window_of(Path::new(set)));
    assert_eq!(reader.cursor(), Some(reader.corner()));
    let headers = 0;
    let reached = walk_right(&mut reader);
    let pluses = both_pluses(&reader, None);
    assert!(pluses.iter().all(|plus| reached.contains(plus)), "{reached:?}");
    assert_eq!(reached, row_after_its_first(&reader, headers));
    press_to_edge(&mut reader, Key::Left);
    let add_scene = reader.add_scene_place();
    assert_eq!(press_to_edge(&mut reader, Key::Down), Some(add_scene));
}

#[test]
fn the_arrows_stop_on_each_plus_cell_and_enter_or_a_click_there_adds_a_track_or_a_scene() {
    let mut reader = UiDescriptionReader::new();
    press_to_edge(&mut reader, Key::Left);
    let both_kinds = both_pluses(&reader, reader.cursor_name().as_deref());
    let mut reached = walk_right(&mut reader);
    reached.retain(|place| both_kinds.contains(place));
    assert_eq!(reached, both_kinds, "a scene's row has both + columns");
    assert_eq!(reader.cursor(), Some(both_kinds[1].clone()), "the last place");
    reader.press(Key::Enter);
    let kinds: Vec<String> =
        TrackType::DRUM_KINDS.iter().map(|kind| kind.label().to_string()).collect();
    assert_eq!(reader.subwindow_rows(), kinds, "the drums' + asks a drum or a kit");
    reader.press(Key::Escape);
    let before = reader.scene_names();
    reader.click_place(&reader.add_scene_place(), UiClickCount::Single);
    assert_eq!(reader.scene_names().len(), before.len() + 1);
    let added = reader.cursor_name().unwrap_or_default();
    assert!(reader.scene_names().contains(&added) && !before.contains(&added), "{added}");
}

/// A double click whose first click acted, as one on a `+` adds a track, does nothing more at its second, so that it
/// adds one track as ENTER does; but a double click later on the track that is then there opens it.
#[test]
fn a_second_click_is_let_be_only_right_after_a_first_that_acted() {
    let mut reader = UiDescriptionReader::new();
    let before = reader.track_names().len();
    reader.click_place(&reader.add_melodic_track_place(None), UiClickCount::Double);
    assert_eq!(reader.track_names().len(), before + 1, "two clicks on a + add one track");
    assert!(reader.is_on_arrange(), "the second does nothing");
    let added = reader.cursor_name().unwrap_or_default();
    reader.click_track(&added, UiClickCount::Double);
    assert!(reader.details().is_some(), "a later double click opens the track");
}

/// ENTER or a double click on a clip opens its page, and on an empty cell asks the pattern of a clip there (1516 A).
#[test]
fn enter_or_a_double_click_on_a_clip_opens_its_page_and_on_an_empty_cell_asks_its_pattern() {
    let (lead, bass, intro) = ("lead", "bass", "intro");
    let mut reader = UiDescriptionReader::new();
    reader.click_cell(lead, intro, UiClickCount::Double);
    assert!(reader.is_on_arrange());
    assert_eq!(reader.subwindow_title(), Some(MSG_PATTERN_FOR_CLIP_TITLE));
    reader.press(Key::Escape);
    reader.click_cell(bass, intro, UiClickCount::Single);
    reader.press(Key::Enter);
    for place in [(PageName::SCENE, intro), (PageName::TRACK, bass)] {
        assert!(reader.context().contains(&place), "{place:?} in {:?}", reader.context());
    }
    reader.press(Key::Escape);
    reader.click_cell(bass, intro, UiClickCount::Double);
    assert!(reader.details().is_some());
}

/// A double click on a clip opens its page, and ESC comes back to Arrange with the cursor on the clip clicked, as a click
/// puts the cursor on what it lands on.
#[test]
fn esc_from_a_page_a_double_click_opened_comes_back_to_arrange_on_the_clip_clicked() {
    let (bass, intro) = ("bass", "intro");
    let mut reader = UiDescriptionReader::new();
    let clicked = reader.cell(bass, intro);
    assert_ne!(reader.cursor(), Some(clicked.clone()), "the cursor starts elsewhere");
    reader.click_cell(bass, intro, UiClickCount::Double);
    assert!(reader.details().is_some(), "the clip's page opens");
    reader.press(Key::Escape);
    assert!(reader.is_on_arrange());
    assert_eq!(reader.cursor(), Some(clicked), "the cursor is on the clip clicked");
}

/// What is wrong with the page a reader shows of a thing, by the names of it that the page must show: it opens none, it
/// does not show a name, or its cursor is not on its tab or its first field, or in the drawing of a pattern's page that
/// opens on a tab it is drawn on.
fn page_problems(reader: &UiDescriptionReader, names: &[&str]) -> Vec<String> {
    let shown = reader.details_text();
    let missing = names.iter().filter(|name| !shown.contains(**name));
    let mut problems: Vec<String> =
        missing.map(|name| format!("{names:?} does not show {name}")).collect();
    let Some(details) = reader.details() else {
        problems.push(format!("{names:?} opens no page"));
        return problems;
    };
    let tab = details.chosen_tab();
    if tab.and_then(|tab| tab.name).is_some_and(is_pattern_drawing) {
        problems.extend((!reader.is_cursor_in_drawing()).then(|| format!("{names:?}: no cursor")));
        return problems;
    }
    let columns = details.groups.first().map(|group| &group.columns);
    let field = columns.and_then(|columns| columns.first()?.fields.first());
    let first = tab.map(|tab| &tab.title).or(field.map(|field| &field.label));
    if first.is_some() && reader.cursor_name().as_ref() != first {
        problems.push(format!("{names:?} opens on {:?}, not {first:?}", reader.cursor_name()));
    }
    problems
}

#[test]
fn a_tracks_page_opens_on_its_first_tab_whose_right_arrow_shows_the_next_and_down_reaches_its_first_field(
) {
    let mut reader = UiDescriptionReader::new();
    reader.click(TEST_TRACK, UiClickCount::Double);
    let second = reader.tab_titles().get(1).cloned().expect("a track has tabs");
    reader.press(Key::Right);
    assert_eq!(reader.cursor(), Some(reader.tab_place(&second)));
    assert_eq!(reader.chosen_tab(), Some(second.as_str()));
    reader.press(Key::Down);
    let labels: Vec<&str> = reader.tab_fields_first().map(|field| field.label.as_str()).collect();
    let on = reader.cursor_name().unwrap_or_default();
    assert!(labels.contains(&on.as_str()), "{on} is one of {labels:?}");
}

/// The clips of Arrange, each by its track's name and its scene's.
fn clips_of(reader: &UiDescriptionReader) -> Vec<(String, String)> {
    let scenes = reader.scene_names();
    let tracks = reader.track_names();
    let cells = scenes.iter().flat_map(|scene| tracks.iter().map(move |track| (track, scene)));
    let clips = cells.filter(|(track, scene)| reader.clip(track, scene).is_some());
    clips.map(|(track, scene)| (track.clone(), scene.clone())).collect()
}

#[test]
fn every_track_scene_and_clip_of_arrange_opens_its_own_page_showing_its_name() {
    let mut reader = UiDescriptionReader::new();
    let mut problems = Vec::new();
    for track in reader.track_names() {
        reader.click_track(&track, UiClickCount::Double);
        problems.extend(page_problems(&reader, &[PageName::TRACK, &track]));
        reader.press(Key::Escape);
    }
    for scene in reader.scene_names() {
        reader.click_scene(&scene, UiClickCount::Double);
        problems.extend(page_problems(&reader, &[PageName::SCENE, &scene]));
        reader.press(Key::Escape);
    }
    for (track, scene) in clips_of(&reader) {
        reader.click_cell(&track, &scene, UiClickCount::Double);
        problems.extend(page_problems(&reader, &[PageName::CLIP, &track, &scene]));
        reader.press(Key::Escape);
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

/// The items of the sidebar's list, each by the name that the reader finds its row by and the words that the row shows,
/// which differ for the groove that plays straight.
fn sidebar_items(reader: &UiDescriptionReader) -> Vec<(String, String)> {
    let rows = reader.sidebar().into_iter().flat_map(|sidebar| &sidebar.list.rows);
    let items = rows.filter(|row| row.is_item());
    items.map(|row| (row.name().to_string(), row.cells.concat())).collect()
}

#[test]
fn every_row_of_every_sidebar_mode_opens_its_page_on_enter_on_its_first_field() {
    let mut reader = UiDescriptionReader::new();
    let mut problems = Vec::new();
    for mode in SidebarMode::ALL {
        reader.click_mode(mode.title());
        let items = sidebar_items(&reader);
        if items.is_empty() {
            problems.push(format!("{mode:?} lists no rows"));
        }
        for (name, words) in &items {
            reader.click(name, UiClickCount::Single);
            reader.press(Key::Enter);
            problems.extend(page_problems(&reader, &[words]));
            reader.press(Key::Escape);
            reader.click_mode(mode.title());
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn opening_a_page_already_open_adds_no_page_to_the_trail() {
    let mut reader = UiDescriptionReader::new();
    let pattern = "bounce";
    reader.click_mode("Patterns");
    reader.click(pattern, UiClickCount::Double);
    reader.click(pattern, UiClickCount::Double);
    reader.press(Key::Escape);
    assert!(reader.is_on_arrange(), "one Escape reaches Arrange");
}

#[test]
fn up_and_down_move_from_the_row_of_tabs_into_the_fields_and_down_a_column_to_its_end() {
    let mut reader = UiDescriptionReader::new();
    reader.click(TEST_TRACK, UiClickCount::Double);
    assert_eq!(reader.cursor(), Some(reader.tab_place("Track Settings")));
    reader.press(Key::Down);
    assert_eq!(reader.cursor(), Some(reader.field_place(None, "Name")));
    reader.press(Key::Down);
    assert_eq!(reader.cursor(), Some(reader.field_place(Some("Routing"), "Kind")));
    let groove = reader.field_place(Some("Routing"), "Groove");
    assert_eq!(press_to_edge(&mut reader, Key::Down), Some(groove));
}

#[test]
fn tab_and_a_click_on_a_tab_show_that_tab() {
    let mut reader = UiDescriptionReader::new();
    reader.click(TEST_TRACK, UiClickCount::Double);
    reader.press(Key::Tab);
    assert_eq!(reader.chosen_tab(), Some("MIDI CCs"));
    reader.press(Key::ShiftTab);
    assert_eq!(reader.chosen_tab(), Some("Track Settings"));
    reader.click("Arp", UiClickCount::Single);
    assert_eq!(reader.chosen_tab(), Some("Arp"));
    reader.click("Track Settings", UiClickCount::Single);
    reader.press(Key::ShiftTab);
    assert_eq!(reader.chosen_tab(), Some("Phrasing"), "round to the last");
}

#[test]
fn the_arrows_move_along_the_tabs_choosing_each_while_the_tabs_have_the_cursor() {
    let mut reader = UiDescriptionReader::new();
    reader.click(TEST_TRACK, UiClickCount::Double);
    reader.press(Key::Right);
    assert_eq!(reader.chosen_tab(), Some("MIDI CCs"));
    assert_eq!(reader.cursor(), Some(reader.tab_place("MIDI CCs")));
    reader.press(Key::Left);
    reader.press(Key::Left);
    assert_eq!(reader.chosen_tab(), Some("Track Settings"));
    let mut reader = UiDescriptionReader::new();
    reader.open_instrument(TEST_TRACK);
    assert_eq!(reader.chosen_tab(), Some(MSG_OSCILLATORS_TAB));
    reader.click("Env 1 (amp)", UiClickCount::Single);
    assert!(reader.is_shown("Attack"));
}

/// The middle of a gauge's segments, where a range as far below zero as above it has its zero.
const MIDDLE_SEGMENT: u32 = GAUGE_SEGMENTS / 2;

/// An oscillator's Tune, which goes as far below zero as above it, is a gauge with a mark at zero whatever it says: no
/// segment lit at 0, those to the right of the mark lit above it and those to its left below it.
#[test]
fn a_gauge_of_values_below_and_above_zero_marks_zero_and_lights_to_either_side_of_it() {
    let mut reader = UiDescriptionReader::new();
    reader.open_instrument(TEST_TRACK);
    reader.move_to("Tune");
    reader.press(Key::Enter);
    reader.type_in_box("0");
    reader.press(Key::Enter);
    let gauge = |reader: &UiDescriptionReader| {
        let control = &reader.field("Tune").control;
        let UiFieldControl::Gauge { lit_from, lit_to, zero_at, .. } = control else {
            panic!("Tune is a gauge, not {control:?}")
        };
        assert_eq!(*zero_at, Some(MIDDLE_SEGMENT), "the mark is at zero");
        (*lit_from, *lit_to)
    };
    assert_eq!(gauge(&reader), (MIDDLE_SEGMENT, MIDDLE_SEGMENT), "nothing is lit at 0");
    let press_all = |reader: &mut UiDescriptionReader, keys: &str| {
        for key in keys.chars() {
            reader.press(Key::Character(key));
        }
    };
    press_all(&mut reader, "]]");
    let (from, to) = gauge(&reader);
    assert!(from == MIDDLE_SEGMENT && to > from, "{from} to {to} lit above zero");
    press_all(&mut reader, "[[[[");
    let (from, to) = gauge(&reader);
    assert!(to == MIDDLE_SEGMENT && from < to, "{from} to {to} lit below zero");
}

/// An envelope's Attack, a gauge that fills from its lowest time, lights no segment at 0 ms and one at least at 1 ms,
/// however long its longest time is.
#[test]
fn a_gauge_of_times_lights_no_segment_at_its_lowest_and_one_at_least_at_a_millisecond() {
    let mut reader = UiDescriptionReader::new();
    reader.open_instrument(TEST_TRACK);
    reader.click("Env 1 (amp)", UiClickCount::Single);
    for milliseconds in [0, 1] {
        reader.move_to("Attack");
        reader.press(Key::Enter);
        reader.type_in_box(&milliseconds.to_string());
        reader.press(Key::Enter);
        let control = &reader.field("Attack").control;
        let UiFieldControl::Gauge { lit_from, lit_to, .. } = control else {
            panic!("Attack is a gauge, not {control:?}")
        };
        let is_any_lit = lit_from < lit_to;
        assert_eq!(is_any_lit, milliseconds > 0, "{lit_from} to {lit_to} at {milliseconds} ms");
    }
}

#[test]
fn up_from_the_top_of_a_column_goes_to_the_field_standing_above_it_across_bands() {
    let mut reader = UiDescriptionReader::new();
    reader.click(TEST_TRACK, UiClickCount::Double);
    let up_from = |reader: &mut UiDescriptionReader, heading: &str, label: &str| {
        let from = reader.field_place(Some(heading), label);
        reader.click_place(&from, UiClickCount::Single);
        reader.press(Key::Up);
        reader.cursor()
    };
    let name = reader.field_place(None, "Name");
    assert_eq!(up_from(&mut reader, "Notes", "Accent"), Some(name));
    reader.press(Key::Up);
    let tab = Some(reader.tab_place(MSG_TRACK_SETTINGS_TAB));
    assert_eq!(reader.cursor(), tab, "Up from the top field reaches the row of tabs");
}

/// A ramp's Over, on a scene's tab Fades, steps from the length left out through the pattern's gate lengths up
/// to 4 bars, then each whole bar after them up to 64 bars (1503 B), and stops there (3312).
#[test]
fn a_ramps_over_steps_through_the_gate_lengths_then_each_bar_up_to_64_bars() {
    let mut reader = UiDescriptionReader::new();
    reader.click(TEST_SCENE, UiClickCount::Double);
    reader.click(MSG_FADES_TAB, UiClickCount::Single);
    reader.move_to(MSG_OVER_RAMP_PART);
    // From the length left out, `]` steps through each length to the longest.
    let offered = 2 * LONGEST_BARS;
    let mut rows: Vec<String> = Vec::new();
    for _ in 0..offered {
        reader.press(Key::Character(']'));
        let shown = reader.value(MSG_OVER_RAMP_PART).to_string();
        if rows.last() == Some(&shown) {
            break;
        }
        rows.push(shown);
    }
    let gates = [(1, 64), (1, 32), (1, 16), (1, 8), (1, 4), (1, 2), (1, 1), (2, 1), (4, 1)];
    let gates =
        gates.map(|(numerator, denominator)| shown::bars(Rational::new(numerator, denominator)));
    assert_eq!(rows.get(..gates.len()), Some(gates.as_slice()), "{rows:?}");
    // From the last gate length, 4 bars, on.
    let counts: Vec<i64> = rows[gates.len() - 1..]
        .iter()
        .map_while(|row| Rational::parse_whole(row.strip_suffix(" bars")?).ok())
        .collect();
    let steps = counts.iter().zip(counts.iter().skip(1)).all(|(count, next)| *next == count + 1);
    assert!(steps, "each bar after 4 bars, one at a time: {counts:?}");
    assert_eq!(counts.last(), Some(&LONGEST_BARS), "{counts:?}");
}

/// A clip's page opens on its Settings, which list its patterns as their first column under its Name: Down from the
/// tab reaches the Name and then the first pattern, Down and Up go along the list, Right reaches Pattern order, from
/// where Up reaches the Name and Left the first pattern, Up from which reaches the Name; ENTER opens the pattern, and ESC
/// from the pattern comes back to the clip on that pattern's row.
#[test]
fn a_clips_patterns_are_the_first_column_of_its_settings_and_open_on_enter() {
    let mut reader = UiDescriptionReader::new();
    reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double);
    let settings = "Settings";
    assert_eq!(reader.tab_titles().first().map(String::as_str), Some(settings));
    assert_eq!(reader.chosen_tab(), Some(settings));
    assert_eq!(reader.cursor(), Some(reader.tab_place(settings)));
    reader.press(Key::Down);
    assert_eq!(reader.cursor_name().as_deref(), Some(MSG_NAME_LABEL), "Down reaches the Name");
    reader.press(Key::Down);
    let first_pattern = Some(CLIP);
    assert_eq!(reader.cursor_name().as_deref(), first_pattern, "then the first pattern");
    reader.press(Key::Down);
    let along = reader.cursor_name();
    assert_eq!(along.as_deref(), Some(MSG_WINDOW_ADD_ROW), "Down goes along the list");
    reader.press(Key::Up);
    reader.press(Key::Right);
    let beside = reader.cursor_name();
    assert_eq!(beside.as_deref(), Some(MSG_PATTERN_ORDER_LABEL), "Right reaches Pattern order");
    reader.press(Key::Up);
    assert_eq!(reader.cursor_name().as_deref(), Some(MSG_NAME_LABEL), "Up from it the Name");
    reader.press(Key::Down);
    reader.press(Key::Right);
    reader.press(Key::Left);
    assert_eq!(reader.cursor_name().as_deref(), first_pattern, "Left the first pattern again");
    reader.press(Key::Up);
    assert_eq!(reader.cursor_name().as_deref(), Some(MSG_NAME_LABEL), "Up from it the Name");
    reader.press(Key::Down);
    reader.press(Key::Enter);
    assert_eq!(reader.shown_place(), Some((PageName::PATTERN, CLIP)));
    reader.press(Key::Escape);
    assert_eq!(reader.chosen_tab(), Some(settings), "ESC comes back to the clip's Settings");
    assert_eq!(reader.cursor_name().as_deref(), first_pattern, "on the pattern's row");
}

/// The kind and the name of the page shown, as the line over the page says them; none on Arrange.
fn page_shown(reader: &UiDescriptionReader) -> Option<(String, String)> {
    reader.shown_place().map(|(kind, name)| (kind.to_string(), name.to_string()))
}

/// The page J opens from a clip on Arrange; ESC from it must go back to Arrange with its cursor on the clip.
fn jump_from_clip(
    reader: &mut UiDescriptionReader,
    track: &str,
    scene: &str,
) -> Option<(String, String)> {
    reader.click_cell(track, scene, UiClickCount::Single);
    reader.press(JUMP_KEY);
    let opened = page_shown(reader);
    reader.press(Key::Escape);
    assert!(reader.is_on_arrange(), "{track} in {scene}");
    assert_eq!(reader.cursor(), Some(reader.cell(track, scene)), "ESC from {opened:?}");
    opened
}

/// J on each clip of Arrange playing one pattern opens that pattern; ESC goes back to Arrange with its cursor on the
/// clip.
#[test]
fn j_on_a_clip_of_one_pattern_opens_the_pattern_and_escape_comes_back_on_the_clip() {
    let mut reader = UiDescriptionReader::new();
    let mut clips = 0;
    for (track, scene) in clips_of(&reader) {
        reader.click_cell(&track, &scene, UiClickCount::Double);
        let patterns = reader.listed_rows();
        reader.press(Key::Escape);
        let [only] = patterns.as_slice() else {
            continue;
        };
        clips += 1;
        let pattern = Some((PageName::PATTERN.to_string(), only.clone()));
        let opened = jump_from_clip(&mut reader, &track, &scene);
        assert_eq!(opened, pattern, "J on {track} in {scene}");
    }
    assert!(clips > 0, "the tests' set has no clip of one pattern");
}

/// J on a clip given a second pattern on its page opens the clip's own page; ESC goes back to Arrange with its cursor on
/// the clip.
#[test]
fn j_on_a_clip_of_several_patterns_opens_the_clip_and_escape_comes_back_on_the_clip() {
    let mut reader = UiDescriptionReader::new();
    reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double);
    let clip = page_shown(&reader);
    assert_eq!(clip.as_ref().map(|(kind, _)| kind.as_str()), Some(PageName::CLIP));
    reader.click(MSG_WINDOW_ADD_ROW, UiClickCount::Single);
    reader.click_subwindow_row(MSG_EXISTING_PATTERN_CHOICE);
    let added = reader.subwindow_rows().into_iter().next().expect("the track's kind has patterns");
    reader.click_subwindow_row(&added);
    assert!(reader.listed_rows().len() > 1, "{added} is added to the clip");
    reader.press(Key::Escape);
    assert_eq!(jump_from_clip(&mut reader, TEST_TRACK, TEST_SCENE), clip);
}

/// From a clip's page, its first pattern's row opened by ENTER: ESC comes back to the clip with its cursor on the
/// pattern's row, where J opens the pattern again.
#[test]
fn escape_from_a_clips_pattern_comes_back_to_the_clip_on_the_patterns_row() {
    let mut reader = UiDescriptionReader::new();
    reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double);
    let clip = page_shown(&reader);
    let pattern = reader.listed_rows().first().cloned().expect("the clip plays a pattern");
    reader.move_to(&pattern);
    let on_row = reader.cursor();
    reader.press(Key::Enter);
    assert_eq!(reader.shown_place(), Some((PageName::PATTERN, pattern.as_str())));
    reader.press(Key::Escape);
    assert_eq!(page_shown(&reader), clip);
    assert_eq!(reader.cursor(), on_row, "ESC from the pattern comes back on its row");
    reader.press(JUMP_KEY);
    let opened = reader.shown_place();
    assert_eq!(opened, Some((PageName::PATTERN, pattern.as_str())), "J on its row");
}

/// J on every row of every sidebar mode opens the row's page; ESC goes back to Arrange.
#[test]
fn j_on_a_sidebar_row_opens_its_page() {
    let mut reader = UiDescriptionReader::new();
    let mut problems = Vec::new();
    for mode in SidebarMode::ALL {
        reader.click_mode(mode.title());
        for (name, words) in &sidebar_items(&reader) {
            reader.click(name, UiClickCount::Single);
            reader.press(JUMP_KEY);
            let shown = reader.shown_place();
            // A list's title is the plural of the word for the kind of page that its rows open.
            if !shown.is_some_and(|(kind, of)| mode.title().starts_with(kind) && of == words) {
                problems.push(format!("J on {words} of {mode:?} opens {shown:?}"));
            }
            reader.press(Key::Escape);
            if !reader.is_on_arrange() {
                problems.push(format!("ESC from {words} of {mode:?} does not go back to Arrange"));
            }
            reader.click_mode(mode.title());
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn a_click_and_the_arrows_move_the_sidebars_cursor() {
    let mut reader = UiDescriptionReader::new();
    let (first, second) = ("bounce-3", "drive");
    let on = UiDescriptionReader::sidebar_cursor_name;
    assert_eq!(on(&reader), None, "no row is chosen before a click or an arrow");
    reader.click(second, UiClickCount::Single);
    assert_eq!(on(&reader).as_deref(), Some(second));
    reader.press(Key::Up);
    assert_eq!(on(&reader).as_deref(), Some(first));
}

#[test]
fn any_key_on_the_stress_table_changes_every_cell() {
    let mut reader = UiDescriptionReader::of(UiWindow::on_stress_table().expect("a new set opens"));
    let cells = |reader: &UiDescriptionReader| -> Vec<String> {
        let Some(UiPageDescription::List(UiListDescription { rows, .. })) = reader.page() else {
            return Vec::new();
        };
        rows.iter().flat_map(|row| row.cells.iter().cloned()).collect()
    };
    let before = cells(&reader);
    let all_cells = 1300;
    assert_eq!(before.len(), all_cells);
    reader.press(Key::Space);
    let after = cells(&reader);
    assert!(before.iter().zip(&after).all(|(was, now)| was != now));
}

/// A track's generator settings edited on a page of their own show what the text UI's fields show: an Accompaniment's
/// Bar the name of the ready-made bar it plays, a Timing part's steps "[configure]", whose ENTER opens their editor over
/// the track's page, which a click on the track's place on the line leaves the editor for.
#[test]
fn a_generators_settings_edited_on_a_page_of_their_own_show_what_the_text_ui_shows() {
    let mut reader = UiDescriptionReader::new();
    let (bass, folk_strum) = ("bass", "folk strum");
    reader.click(bass, UiClickCount::Double);
    let line = reader.context_bar().map(|bar| bar.places.clone());
    reader.click(accompaniment::MSG_TAB_LABEL, UiClickCount::Single);
    assert_eq!(reader.value(accompaniment::MSG_BAR_LABEL), folk_strum);
    reader.click(timing::MSG_TAB_LABEL, UiClickCount::Single);
    assert_eq!(reader.value(timing::MSG_RUSH_STEPS_LABEL), MSG_CONFIGURE_STEPS);
    reader.move_to(timing::MSG_RUSH_STEPS_LABEL);
    reader.press(Key::Enter);
    assert!(!reader.is_shown(timing::MSG_RUSH_STEPS_LABEL), "the editor opens");
    let line_over_editor = reader.context_bar().map(|bar| bar.places.clone());
    assert_eq!(line_over_editor, line, "the line is the track's page's");
    reader.click_context(PageName::TRACK);
    assert_eq!(reader.shown_place(), Some((PageName::TRACK, bass)));
    assert!(reader.is_shown(timing::MSG_RUSH_STEPS_LABEL), "a click there shows the track's page");
}

/// The draws of the tests' set have no numbers.
#[test]
fn a_scenes_reset_draws_tab_has_a_switch_for_each_draw_that_space_turns_on() {
    let mut reader = UiDescriptionReader::new();
    reader.click(TEST_SCENE, UiClickCount::Double);
    reader.click(MSG_RESET_DRAWS_TAB, UiClickCount::Single);
    for name in DRAW_NAMES {
        let label = named(MSG_RESET_LABEL, &[(fill::NAME, (*name).into())]);
        reader.move_to(&label);
        reader.press(Key::Space);
        let control = &reader.field(&label).control;
        assert_eq!(*control, UiFieldControl::Toggle { is_on: true }, "{label}");
    }
}

/// A clip with no name of its own shows its first pattern's name alone, also once the pattern is renamed; a name typed
/// replaces it, and Bksp gives the pattern's back.
#[test]
fn a_clip_with_no_name_of_its_own_shows_only_its_patterns_name() {
    let (pattern, renamed, typed) = ("stabs", "stabs again", "hits");
    let mut reader = UiDescriptionReader::new();
    reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double);
    let shown = |reader: &UiDescriptionReader, label: &str| {
        let field = reader.field(label);
        (field.value_text.clone(), field.source_text.clone())
    };
    let alone = |name: &str| (name.to_string(), None);
    assert_eq!(shown(&reader, MSG_NAME_LABEL), alone(pattern));

    let type_name = |reader: &mut UiDescriptionReader, name: &str| {
        reader.move_to(MSG_NAME_LABEL);
        reader.press(Key::Enter);
        reader.type_in_box(name);
        reader.press(Key::Enter);
    };
    type_name(&mut reader, typed);
    assert_eq!(shown(&reader, MSG_NAME_LABEL), alone(typed));
    reader.move_to(MSG_NAME_LABEL);
    reader.press(Key::Backspace);
    assert_eq!(shown(&reader, MSG_NAME_LABEL), alone(pattern));

    reader.move_to(pattern);
    reader.press(Key::Enter);
    reader.click(MSG_DETAILS_TAB, UiClickCount::Single);
    type_name(&mut reader, renamed);
    reader.press(Key::Escape);
    assert_eq!(shown(&reader, MSG_NAME_LABEL), alone(renamed));
}

/// A pattern's Step size, Entry size and Time signature stay the same while those of the set and the song change, and
/// Bksp on one copies the value that the set or the song has then; the page shows each value alone.
#[test]
fn a_patterns_timing_does_not_change_with_the_set_or_the_song_and_bksp_copies_theirs() {
    let (step_size, signature) = ("1/4", "3/4");
    let mut reader = UiDescriptionReader::new();
    reader.click_mode(PageName::PATTERNS);
    reader.click("verse tune", UiClickCount::Single);
    reader.click(MSG_DETAILS_TAB, UiClickCount::Single);
    let labels = [MSG_STEP_SIZE_LABEL, MSG_ENTRY_SIZE_LABEL, MSG_TIME_SIGNATURE_LABEL];
    let shown = |reader: &UiDescriptionReader| {
        labels.map(|label| {
            let field = reader.field(label);
            (field.value_text.clone(), field.source_text.clone())
        })
    };
    let own = shown(&reader);
    reader.click_titled(KeyRegion::TopBar, ActionTitle::SONG_SETTINGS);
    reader.click(MSG_SET_DEFAULTS_TAB, UiClickCount::Single);
    choose_in(&mut reader, MSG_STEP_SIZE_LABEL, step_size);
    choose_in(&mut reader, MSG_ENTRY_SIZE_LABEL, step_size);
    reader.click(MSG_SONG_SETTINGS_TAB, UiClickCount::Single);
    choose_in(&mut reader, MSG_TIME_SIGNATURE_LABEL, signature);
    reader.press(Key::Escape);
    assert_eq!(shown(&reader), own);
    for label in labels {
        reader.move_to(label);
        reader.press(Key::Backspace);
    }
    let copied = [step_size, step_size, signature];
    assert_eq!(shown(&reader), copied.map(|value| (value.into(), None)));
}
