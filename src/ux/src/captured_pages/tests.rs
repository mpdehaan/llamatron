// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The captured pages' own tests, which go with the fixtures.

use llamatron_strings::characters::TAB;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::window::{
    ActionTitle, MSG_WINDOW_ALL_PATTERNS, MSG_WINDOW_NOT_BUILT, MSG_WINDOW_UNGROUPED_PATTERNS,
};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

use crate::actions::{action_for, UiActionId};
use crate::captured_pages::capture_file::UiCaptureFile;
use crate::captured_pages::capture_start::{UiCaptureStart, UiStartRequest};
use crate::captured_pages::constants::{CAPTURE_OPTION, LIST_CAPTURES_OPTION, STRESS_TABLE};
use crate::captured_pages::page_capture::UiPageFile;
use crate::captured_pages::sidebar_capture::UiSidebarCapture;
use crate::captured_pages::top_bar_capture::UiTopBarCapture;
use crate::description::details::{
    UiColumnDescription, UiColumnGroupDescription, UiDetailsDescription, UiFieldChoices,
    UiFieldControl,
};
use crate::description::info_bar::UiInfoBarDescription;
use crate::description::list::UiListDescription;
use crate::description::page::UiPageDescription;
use crate::description::sidebar::UiModeId;
use crate::description::subwindow::{UiDropdownAnchor, UiSubwindowDescription};
use crate::keys::constants::{
    DOWN, ENTER, ESCAPE, LEFT, LEFT_BRACKET, PAGEDOWN, PAGEUP, RIGHT, RIGHT_BRACKET, SPACE, UP,
};
use crate::testing::constants::{
    AMOUNT, CAPTURE_LISTS, CAPTURE_SCENE, CAPTURE_TRACK, DRAWS_PAGE, MIXER_PAGE, SET_PAGE,
};
use crate::testing::live_gaps::is_field_not_live;
use crate::testing::{field_place, UiDescriptionReader};
use crate::window::cursor_place::UiCursorPlace;
use crate::window::input::UiClickCount;
use crate::window::page_address::UiPageAddress;
use crate::window::targets::UiTargetTable;
use crate::window::UiWindow;

/// A text read into a type and written back, beside the text as it stands.
fn read_and_written<T: DeserializeOwned + Serialize>(name: &str, text: &str) -> (Value, Value) {
    let read: T = serde_json::from_str(text).unwrap_or_else(|problem| panic!("{name}: {problem}"));
    let written = serde_json::to_value(read).expect("a description is written");
    (serde_json::from_str(text).expect("the file is JSON"), written)
}

/// Every number a description holds under one of the keys that name a target.
fn targets(value: &Value, keys: &[&str], found: &mut Vec<u64>) {
    match value {
        Value::Object(fields) => {
            for (key, inner) in fields {
                let is_target = keys.contains(&key.as_str());
                found.extend(inner.as_u64().filter(|_| is_target));
                targets(inner, keys, found);
            }
        }
        Value::Array(items) => items.iter().for_each(|item| targets(item, keys, found)),
        _ => {}
    }
}

/// Every page file's text, by its name.
fn page_texts() -> Vec<(String, String)> {
    let text = |name: String| {
        let text = UiPageFile::text(&name).expect("the page file is in its folder");
        (name, text)
    };
    UiPageFile::names().into_iter().map(text).collect()
}

#[test]
fn every_capture_file_reads_into_its_type_and_writes_back_the_same() {
    for file in UiCaptureFile::ALL {
        let text = file.text().expect("the capture file is in the fixtures folder");
        let name = file.file_name();
        let (text, again) = match file {
            UiCaptureFile::TopBar => read_and_written::<UiTopBarCapture>(name, &text),
            UiCaptureFile::InfoBarRefusal => read_and_written::<UiInfoBarDescription>(name, &text),
            UiCaptureFile::Sidebar => read_and_written::<UiSidebarCapture>(name, &text),
        };
        assert_eq!(text, again, "{name}");
    }
    let pages = page_texts();
    assert!(!pages.is_empty());
    for (name, text) in pages {
        let (text, again) = read_and_written::<UiPageFile>(&name, &text);
        assert_eq!(text, again, "{name}");
    }
}

#[test]
fn no_two_targets_of_one_description_share_a_number() {
    // The keys of a description that name a target of its own; the cursor names one of them.
    let target_keys = ["target", "play", "add_track", "add_scene", "filter"];
    let files = UiCaptureFile::ALL.map(|file| {
        (
            file.file_name().to_string(),
            file.text().expect("the capture file is in the fixtures folder"),
        )
    });
    let pages = page_texts().into_iter().flat_map(|(name, text)| {
        let file: Value = serde_json::from_str(&text).expect("the file is JSON");
        let captures = CAPTURE_LISTS.map(|key| file[key].as_array().cloned().unwrap_or_default());
        captures.into_iter().flatten().map(move |capture| (name.clone(), capture.to_string()))
    });
    for (name, text) in files.into_iter().chain(pages) {
        let mut found = Vec::new();
        targets(&serde_json::from_str(&text).expect("the file is JSON"), &target_keys, &mut found);
        let count = found.len();
        found.sort_unstable();
        found.dedup();
        assert_eq!(found.len(), count, "{name}");
    }
}

#[test]
fn every_tab_of_a_page_keeps_the_tab_boxs_size() {
    for name in UiPageFile::names() {
        let file = UiPageFile::read(&name).expect("every page file reads");
        let first = file.tabs.first().map(|tab| tab.tab_box);
        assert!(file.tabs.iter().all(|tab| Some(tab.tab_box) == first), "{name}");
    }
}

/// Press a key until the cursor stops moving, and say where it stopped.
fn press_to_edge(reader: &mut UiDescriptionReader, key: &str) -> Option<UiCursorPlace> {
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
    press_to_edge(&mut reader, LEFT);
    let (first_scene, first_track) = ("intro", "chords");
    assert_eq!(
        press_to_edge(&mut reader, UP),
        Some(UiCursorPlace::Corner),
        "the gear tops the scenes"
    );
    reader.press(DOWN);
    assert_eq!(reader.cursor(), Some(UiCursorPlace::SceneHeader(first_scene.to_string())));
    reader.press(RIGHT);
    let first_header = Some(UiCursorPlace::TrackHeader(first_track.to_string()));
    assert_eq!(press_to_edge(&mut reader, UP), first_header);
    assert_eq!(press_to_edge(&mut reader, LEFT), Some(UiCursorPlace::Corner));
    let drums_plus = Some(UiCursorPlace::AddTrack { is_drums: true });
    assert_eq!(press_to_edge(&mut reader, RIGHT), drums_plus);
    assert_eq!(press_to_edge(&mut reader, DOWN), drums_plus);
    let last_track = "drums";
    reader.press(LEFT);
    assert_eq!(reader.cursor(), Some(UiCursorPlace::TrackHeader(last_track.to_string())));
    let last_scene = "ending";
    let corner_cell =
        UiCursorPlace::Clip { track: last_track.to_string(), scene: last_scene.to_string() };
    assert_eq!(press_to_edge(&mut reader, DOWN), Some(corner_cell));
    press_to_edge(&mut reader, LEFT);
    assert_eq!(press_to_edge(&mut reader, DOWN), Some(UiCursorPlace::AddScene));
    assert_eq!(press_to_edge(&mut reader, RIGHT), Some(UiCursorPlace::AddScene));
}

#[test]
fn the_arrows_stop_on_each_plus_cell_and_enter_or_a_click_there_says_adding_is_not_built_yet() {
    let mut reader = UiDescriptionReader::new();
    press_to_edge(&mut reader, LEFT);
    reader.press(RIGHT);
    press_to_edge(&mut reader, UP);
    let mut pluses = Vec::new();
    loop {
        let before = reader.cursor();
        reader.press(RIGHT);
        if reader.cursor() == before {
            break;
        }
        pluses.extend(
            reader.cursor().filter(|place| matches!(place, UiCursorPlace::AddTrack { .. })),
        );
    }
    let both_kinds =
        [UiCursorPlace::AddTrack { is_drums: false }, UiCursorPlace::AddTrack { is_drums: true }];
    assert_eq!(pluses, both_kinds);
    assert_eq!(reader.cursor(), Some(UiCursorPlace::AddTrack { is_drums: true }), "the last place");
    let said = |reader: &UiDescriptionReader| reader.info_bar().map(|bar| bar.text.clone());
    let insert_track =
        named(MSG_WINDOW_NOT_BUILT, &[(fill::ACTION, ActionTitle::INSERT_TRACK.into())]);
    reader.press(ENTER);
    assert_eq!(said(&reader), Some(insert_track));
    assert!(matches!(reader.page(), Some(UiPageDescription::Arrange(_))));
    let insert_scene =
        named(MSG_WINDOW_NOT_BUILT, &[(fill::ACTION, ActionTitle::INSERT_SCENE.into())]);
    assert!(reader.click_place(&UiCursorPlace::AddScene, UiClickCount::Single));
    assert_eq!(reader.cursor(), Some(UiCursorPlace::AddScene));
    assert_eq!(said(&reader), Some(insert_scene));
}

#[test]
fn enter_or_a_double_click_on_a_clip_opens_its_page_and_on_an_empty_cell_nothing() {
    let (lead, bass, intro) = ("lead", "bass", "intro");
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_cell(lead, intro, UiClickCount::Double));
    assert!(matches!(reader.page(), Some(UiPageDescription::Arrange(_))));
    assert!(reader.click_cell(bass, intro, UiClickCount::Single));
    reader.press(ENTER);
    let caption = reader.details().map(|details| details.stripe.caption.clone());
    assert_eq!(caption.as_deref(), Some("Editing Clip: (intro, bass)"));
    reader.press(ESCAPE);
    assert!(reader.click_cell(bass, intro, UiClickCount::Double));
    assert!(reader.details().is_some());
}

/// The names a page must show of its object: the set's own page by its caption.
fn names_of(address: &UiPageAddress) -> Vec<&str> {
    match address {
        UiPageAddress::Track { track } => vec![track],
        UiPageAddress::Scene { scene } => vec![scene],
        UiPageAddress::Clip { track, scene } => vec![track, scene],
        UiPageAddress::SetFile => vec![SET_PAGE],
        UiPageAddress::Song { name } | UiPageAddress::Item { name, .. } => vec![name],
        UiPageAddress::Arrange | UiPageAddress::StressTable => Vec::new(),
    }
}

/// What is wrong with the page a reader shows for an address: it is not that object's, or it does not name it.
fn page_problems(reader: &UiDescriptionReader, address: &UiPageAddress) -> Vec<String> {
    let shown = reader.details_text();
    let missing = names_of(address).into_iter().filter(|name| !shown.contains(name));
    let mut problems: Vec<String> =
        missing.map(|name| format!("{address:?} does not show {name}")).collect();
    let Some(details) = reader.details() else {
        problems.push(format!("{address:?} opens no page"));
        return problems;
    };
    let first_field = || {
        let column = details.groups.first()?.columns.first()?;
        Some(UiCursorPlace::Field(column.name_of(column.fields.first()?)))
    };
    let chosen = details.chosen_tab().map(|tab| UiCursorPlace::Tab(tab.title.clone()));
    let first = chosen.or_else(first_field);
    if first.is_some() && reader.cursor() != first {
        problems.push(format!("{address:?} opens on {:?}, not {first:?}", reader.cursor()));
    }
    problems
}

#[test]
fn a_tracks_page_opens_on_its_first_tab_whose_right_arrow_shows_the_next_and_down_reaches_its_first_field(
) {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(CAPTURE_TRACK, UiClickCount::Double));
    let tabs = |reader: &UiDescriptionReader| {
        reader.details().map(|details| details.tabs.clone()).unwrap_or_default()
    };
    let second = tabs(&reader).get(1).map(|tab| tab.title.clone()).expect("a track has tabs");
    reader.press(RIGHT);
    assert_eq!(reader.cursor(), Some(UiCursorPlace::Tab(second.clone())));
    let chosen = reader.details().and_then(|details| details.chosen_tab().cloned());
    assert_eq!(chosen.map(|tab| tab.title), Some(second));
    reader.press(DOWN);
    assert!(matches!(reader.cursor(), Some(UiCursorPlace::Field(_))), "{:?}", reader.cursor());
}

#[test]
fn every_track_scene_and_clip_of_arrange_opens_its_own_page_showing_its_name() {
    let mut reader = UiDescriptionReader::new();
    let Some(UiPageDescription::Arrange(arrange)) = reader.page().cloned() else {
        panic!("the window starts on Arrange");
    };
    let mut problems = Vec::new();
    for (_, place) in arrange.places() {
        let (address, is_clicked) = match &place {
            UiCursorPlace::TrackHeader(track) => (
                UiPageAddress::Track { track: track.clone() },
                reader.click(track, UiClickCount::Double),
            ),
            UiCursorPlace::SceneHeader(scene) => (
                UiPageAddress::Scene { scene: scene.clone() },
                reader.click(scene, UiClickCount::Double),
            ),
            UiCursorPlace::Clip { track, scene } if arrange.clip_at(track, scene).is_some() => {
                let address = UiPageAddress::Clip { track: track.clone(), scene: scene.clone() };
                (address, reader.click_cell(track, scene, UiClickCount::Double))
            }
            _ => continue,
        };
        assert!(is_clicked, "{address:?}");
        problems.extend(page_problems(&reader, &address));
        reader.press(ESCAPE);
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn every_row_of_every_sidebar_mode_opens_its_page_on_enter_on_its_first_field() {
    let mut reader = UiDescriptionReader::new();
    let modes: Vec<(UiModeId, String)> = reader
        .sidebar()
        .map(|sidebar| sidebar.modes.iter().map(|mode| (mode.id, mode.title.clone())).collect())
        .unwrap_or_default();
    let mut problems = Vec::new();
    for (mode, title) in modes {
        assert!(reader.click_mode(&title));
        let shown = reader.sidebar().map(|sidebar| sidebar.list.rows.clone()).unwrap_or_default();
        if shown.is_empty() != (mode == UiModeId::Generators) {
            problems.push(format!("{mode:?} lists {} rows", shown.len()));
        }
        for row in &shown {
            let address = UiPageAddress::Item { mode, name: row.name().to_string() };
            reader.click(row.name(), UiClickCount::Single);
            reader.press(ENTER);
            problems.extend(page_problems(&reader, &address));
            reader.press(ESCAPE);
            reader.click_mode(&title);
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn space_and_enter_open_and_close_the_draw_section_under_the_cursor_and_space_plays_nothing_there()
{
    let mut reader = UiDescriptionReader::opened_on(Some(UiCaptureStart::Page(DRAWS_PAGE.into())));
    let is_open = |reader: &UiDescriptionReader| {
        let details = reader.details().expect("the Draws page shows");
        let Some(UiCursorPlace::Section(title)) = reader.cursor() else {
            panic!("the cursor is on a section: {:?}", reader.cursor());
        };
        details.sections.iter().any(|section| section.title == title && section.is_open)
    };
    assert!(is_open(&reader), "the row's section opens with the page");
    reader.press(SPACE);
    assert!(!is_open(&reader), "Space closes it");
    let window = UiWindow::on_capture(Some(UiCaptureStart::Page(DRAWS_PAGE.into())));
    let spaced = action_for(&window, SPACE).map(|action| action.id);
    assert_eq!(spaced, Some(UiActionId::OpenOrCloseSection), "Space is the page's there, not Play");
    reader.press(DOWN);
    reader.press(ENTER);
    assert!(is_open(&reader), "ENTER opens the next");
}

#[test]
fn opening_a_page_already_open_adds_no_page_to_the_trail() {
    let mut reader = UiDescriptionReader::new();
    let pattern = "bounce";
    assert!(reader.click_mode("Patterns"));
    assert!(reader.click(pattern, UiClickCount::Double));
    assert!(reader.click(pattern, UiClickCount::Double), "the same pattern, opened again");
    reader.press(ESCAPE);
    assert!(
        matches!(reader.page(), Some(UiPageDescription::Arrange(_))),
        "one Escape reaches Arrange"
    );
}

#[test]
fn the_pattern_group_starts_on_all_and_its_picker_lists_all_and_ungrouped_then_the_groups() {
    let mut reader = UiDescriptionReader::new();
    let group = |reader: &UiDescriptionReader| {
        reader.sidebar().and_then(|sidebar| sidebar.group.clone()).map(|group| group.title)
    };
    let (chords, first_of_chords) = ("chords", "stabs");
    assert_eq!(group(&reader).as_deref(), Some(MSG_WINDOW_ALL_PATTERNS), "every pattern first");
    assert!(reader.click_group());
    let picked = reader.subwindow_rows();
    let first_two = [MSG_WINDOW_ALL_PATTERNS, MSG_WINDOW_UNGROUPED_PATTERNS].map(String::from);
    assert_eq!(picked.get(..first_two.len()), Some(first_two.as_slice()), "{picked:?}");
    assert!(picked.iter().any(|name| name == chords), "{picked:?}");
    assert!(reader.click_subwindow_row(chords));
    assert!(reader.subwindow_rows().is_empty());
    assert_eq!(group(&reader).as_deref(), Some(chords));
    assert_eq!(reader.sidebar_cursor(), Some(UiCursorPlace::Row(first_of_chords.to_string())));
    assert!(reader.click_group());
    reader.press(DOWN);
    reader.press(ENTER);
    let chords_at = picked.iter().position(|name| name == chords);
    let after_chords = chords_at.and_then(|at| picked.get(at + 1));
    assert_eq!(group(&reader).as_ref(), after_chords);
    assert!(reader.click_group());
    assert!(reader.click_group());
    assert!(reader.subwindow_rows().is_empty(), "a click outside the picker closes it");
    assert_eq!(group(&reader).as_ref(), after_chords, "and chooses nothing");
}

#[test]
fn up_and_down_move_from_the_row_of_tabs_into_the_fields_and_down_a_column_to_its_end() {
    let mut reader = UiDescriptionReader::new();
    let track = "chords";
    reader.click(track, UiClickCount::Double);
    assert_eq!(reader.cursor(), Some(UiCursorPlace::Tab("Track Settings".to_string())));
    reader.press(DOWN);
    assert_eq!(reader.cursor(), Some(field_place(None, "Name")));
    reader.press(DOWN);
    assert_eq!(reader.cursor(), Some(field_place(Some("Routing"), "Kind")));
    assert_eq!(press_to_edge(&mut reader, DOWN), Some(field_place(Some("Routing"), "Groove")));
}

#[test]
fn page_down_and_a_click_on_a_tab_show_that_tab() {
    let mut reader = UiDescriptionReader::new();
    let track = "chords";
    reader.click(track, UiClickCount::Double);
    reader.press(PAGEDOWN);
    assert_eq!(reader.chosen_tab(), Some("MIDI CCs"));
    reader.press(PAGEUP);
    reader.press(PAGEUP);
    assert_eq!(reader.chosen_tab(), Some("Track Settings"));
    reader.click("Musician", UiClickCount::Single);
    assert_eq!(reader.chosen_tab(), Some("Musician"));
    press_to_edge(&mut reader, PAGEDOWN);
    assert_eq!(reader.chosen_tab(), Some("More Generators"));
}

#[test]
fn the_arrows_move_along_the_tabs_choosing_each_while_the_tabs_have_the_cursor() {
    let mut reader = UiDescriptionReader::new();
    reader.click(CAPTURE_TRACK, UiClickCount::Double);
    reader.press(RIGHT);
    assert_eq!(reader.chosen_tab(), Some("MIDI CCs"));
    assert_eq!(reader.cursor(), Some(UiCursorPlace::Tab("MIDI CCs".to_string())));
    reader.press(LEFT);
    reader.press(LEFT);
    assert_eq!(reader.chosen_tab(), Some("Track Settings"));
    reader.click("Instrument", UiClickCount::Single);
    assert_eq!(reader.chosen_tab(), Some("Instrument Settings"));
    reader.click("Envelopes", UiClickCount::Single);
    assert!(reader.field("Attack").is_some());
}

#[test]
fn up_from_the_top_of_a_column_goes_to_the_field_standing_above_it_across_bands() {
    let mut reader = UiDescriptionReader::new();
    reader.click(CAPTURE_TRACK, UiClickCount::Double);
    let up_from = |reader: &mut UiDescriptionReader, heading: &str, label: &str| {
        reader.click_place(&field_place(Some(heading), label), UiClickCount::Single);
        reader.press(UP);
        reader.cursor()
    };
    assert_eq!(up_from(&mut reader, "Notes", "Transpose"), Some(field_place(None, "Name")));
    reader.click("Instrument", UiClickCount::Single);
    assert_eq!(up_from(&mut reader, "SYNTH", "Mixer No."), Some(field_place(None, "Engine")));
    reader.press(UP);
    let tab = UiCursorPlace::Tab("Instrument Settings".to_string());
    assert_eq!(reader.cursor(), Some(tab), "Up from the top field reaches the row of tabs");
}

/// Every move an arrow makes from a field of a column group, with the fields it may land on: Up and Down the next
/// field of its own column where there is one; Left and Right the nearest field on its own line that way, where a
/// column that way has one there (an effect's choice standing above its settings' heading reaches the next effect's
/// choice), else a field of the column beside in its band, or the field itself past the band's first or last column.
fn column_moves(
    group: &UiColumnGroupDescription,
) -> Vec<(UiCursorPlace, &'static str, Vec<UiCursorPlace>)> {
    let columns = &group.columns;
    let places = |column: &UiColumnDescription| -> Vec<UiCursorPlace> {
        column.fields.iter().map(|field| UiCursorPlace::Field(column.name_of(field))).collect()
    };
    let on_line = |column: &UiColumnDescription, line: u32| {
        let rows = 0..column.fields.len();
        let row = rows.into_iter().find(|row| column.line_of(*row) == line)?;
        Some(vec![UiCursorPlace::Field(column.name_of(&column.fields[row]))])
    };
    let mut moves = Vec::new();
    for (at, column) in columns.iter().enumerate() {
        let own = places(column);
        for (row, from) in own.iter().enumerate() {
            let line = column.line_of(row);
            let beside = |by: Option<usize>| {
                by.and_then(|by| columns.get(by)).map_or_else(|| vec![from.clone()], places)
            };
            let left = columns[..at].iter().rev().find_map(|each| on_line(each, line));
            let right = columns[at + 1..].iter().find_map(|each| on_line(each, line));
            moves.push((from.clone(), LEFT, left.unwrap_or_else(|| beside(at.checked_sub(1)))));
            moves.push((from.clone(), RIGHT, right.unwrap_or_else(|| beside(Some(at + 1)))));
            let below = own.get(row + 1).cloned();
            moves.extend(below.map(|below| (from.clone(), DOWN, vec![below])));
            let above = row.checked_sub(1).and_then(|above| own.get(above)).cloned();
            moves.extend(above.map(|above| (from.clone(), UP, vec![above])));
        }
    }
    moves
}

/// The places a tab stands for more than once, which no cursor can tell apart.
fn repeated_places(tab: &UiDetailsDescription) -> Vec<UiCursorPlace> {
    let places: Vec<UiCursorPlace> = tab.places().into_iter().map(|(_, place)| place).collect();
    let repeated = places.iter().enumerate().filter(|(at, place)| places[..*at].contains(place));
    repeated.map(|(_, place)| place.clone()).collect()
}

/// What goes wrong on one tab of a page: a place standing for more than one target, and each move of Left or Right
/// that lands anywhere but the field it must.
fn column_move_problems(
    reader: &mut UiDescriptionReader,
    page: &str,
    tab: &UiDetailsDescription,
) -> Vec<String> {
    let chosen = tab.sides.iter().filter(|side| side.is_chosen).chain(tab.chosen_tab());
    for label in chosen {
        reader.click_place(&UiCursorPlace::Tab(label.title.clone()), UiClickCount::Single);
    }
    let repeated = repeated_places(tab);
    let mut problems: Vec<String> = repeated
        .iter()
        .map(|place| format!("{page}: {place:?} stands for more than one target"))
        .collect();
    for (from, key, to) in tab.groups.iter().flat_map(column_moves) {
        let is_shown = reader.click_place(&from, UiClickCount::Single);
        // A click on a choice field opens its picker too, which ESC closes, the cursor staying on the field.
        if !reader.subwindow_rows().is_empty() {
            reader.press(ESCAPE);
        }
        reader.press(key);
        let landed = reader.cursor();
        // A field a live page shows where the text UI draws something of its own is listed apart, and the arrows reach it.
        let shown = tab.chosen_tab().map(|label| label.title.as_str());
        let is_listed = matches!(&landed, Some(UiCursorPlace::Field(name)) if is_field_not_live(shown, &name.label));
        if !is_shown || !(is_listed || landed.as_ref().is_some_and(|landed| to.contains(landed))) {
            problems.push(format!("{page}: {key} from {from:?} lands on {landed:?}, not {to:?}"));
        }
    }
    problems
}

#[test]
fn the_arrows_move_from_every_field_of_every_tab_along_its_column_and_to_the_column_beside() {
    let mut problems = Vec::new();
    for name in UiPageFile::names() {
        let file = UiPageFile::read(&name).expect("every page file reads");
        let mut reader = UiDescriptionReader::opened_on(Some(UiCaptureStart::Page(name.clone())));
        for tab in &file.tabs {
            problems.extend(column_move_problems(&mut reader, &name, tab));
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn every_tab_of_a_tracks_page_is_fields_the_cursor_moves_through_never_characters() {
    let tracks =
        UiPageFile::all().iter().filter(|file| matches!(file.address, UiPageAddress::Track { .. }));
    let drawn: Vec<String> = tracks
        .flat_map(|file| file.tabs.iter().map(move |tab| (file, tab)))
        .filter(|(_, tab)| tab.grid.is_some() || tab.groups.is_empty())
        .map(|(file, tab)| {
            format!("{:?}: {:?}", file.address, tab.tabs.iter().find(|label| label.is_chosen))
        })
        .collect();
    assert!(drawn.is_empty(), "{drawn:#?}");
}

/// What goes wrong with the pickers of a tab's choice fields: each opens on a click and on ENTER, titled by the
/// field's label and listing the choices the tracker's own picker lists, its cursor and its mark on the field's
/// current choice; Down moves its cursor; ESC closes it; ENTER closes it and says choosing is not built yet.
fn picker_problems(
    reader: &mut UiDescriptionReader,
    page: &str,
    tab: &UiDetailsDescription,
) -> Vec<String> {
    let chosen = tab.sides.iter().filter(|side| side.is_chosen).chain(tab.chosen_tab());
    for label in chosen {
        reader.click_place(&UiCursorPlace::Tab(label.title.clone()), UiClickCount::Single);
    }
    let fields =
        tab.groups.iter().flat_map(|group| &group.columns).flat_map(|column| {
            column.fields.iter().map(|field| (column.heading.as_deref(), field))
        });
    let shown = tab.chosen_tab().map(|label| label.title.as_str());
    let problems = fields.filter_map(|(heading, field)| {
        let UiFieldControl::Choice { choices } = &field.control else { return None };
        if is_field_not_live(shown, &field.label) {
            return None;
        }
        let Some(choices) = choices else {
            return Some(format!("{page}: {}'s choices were not read", field.label));
        };
        let place = field_place(heading, &field.label);
        field_picker_problem(reader, &place, &field.label, choices)
            .map(|problem| format!("{page}: {}: {problem}", field.label))
    });
    problems.collect()
}

/// What goes wrong with one choice field's picker, as `picker_problems` says.
fn field_picker_problem(
    reader: &mut UiDescriptionReader,
    place: &UiCursorPlace,
    label: &str,
    choices: &UiFieldChoices,
) -> Option<String> {
    let names: Vec<String> = choices.choices.iter().map(|choice| choice.name.clone()).collect();
    let at = usize::try_from(choices.current).unwrap_or_default();
    let current = names.get(at).cloned();
    let below = names.get((at + 1).min(names.len().saturating_sub(1))).cloned();
    let opened = |reader: &UiDescriptionReader| {
        let anchor = match reader.subwindow() {
            Some(UiSubwindowDescription::Dropdown {
                anchor: UiDropdownAnchor::Target(anchor),
                ..
            }) => Some(*anchor),
            _ => None,
        };
        (anchor, reader.subwindow_rows(), reader.subwindow_marks())
    };
    let places = reader.page().map(UiPageDescription::places).unwrap_or_default();
    let field = UiTargetTable::of(places).target(place);
    let expected = (field, names, (current.clone(), current));
    reader.click_place(place, UiClickCount::Single);
    let on_click = opened(reader);
    reader.press(ESCAPE);
    reader.press(ENTER);
    let on_enter = opened(reader);
    reader.press(DOWN);
    let moved = reader.subwindow_marks().0;
    reader.press(ENTER);
    let not_built = named(MSG_WINDOW_NOT_BUILT, &[(fill::ACTION, label.into())]);
    let said = reader.info_bar().map(|bar| bar.text.clone());
    let is_closed = reader.subwindow_rows().is_empty();
    let is_right = on_click == expected && on_enter == expected;
    (!is_right || moved != below || !is_closed || said != Some(not_built)).then(|| {
        format!("on a click {on_click:?}, on ENTER {on_enter:?}; Down to {moved:?}, then {said:?}")
    })
}

#[test]
fn every_choice_field_opens_its_picker_of_the_trackers_choices_on_the_current_one_on_a_click_and_on_enter(
) {
    let mut problems = Vec::new();
    for name in UiPageFile::names() {
        let file = UiPageFile::read(&name).expect("every page file reads");
        let mut reader = UiDescriptionReader::opened_on(Some(UiCaptureStart::Page(name.clone())));
        for tab in &file.tabs {
            problems.extend(picker_problems(&mut reader, &name, tab));
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn a_clips_patterns_are_a_tab_of_their_own_beside_settings_and_open_on_enter() {
    let mut reader = UiDescriptionReader::new();
    reader.click_cell(CAPTURE_TRACK, CAPTURE_SCENE, UiClickCount::Double);
    let tabs: Vec<String> = reader
        .details()
        .map(|details| details.tabs.iter().map(|tab| tab.title.clone()).collect())
        .unwrap_or_default();
    assert_eq!(tabs.first().map(String::as_str), Some("Patterns"));
    assert_eq!(tabs.get(1).map(String::as_str), Some("Settings"));
    assert_eq!(reader.chosen_tab(), Some("Patterns"));
    assert_eq!(reader.cursor(), Some(UiCursorPlace::Tab("Patterns".to_string())));
    reader.press(DOWN);
    let first_pattern = "stabs";
    assert_eq!(reader.cursor(), Some(UiCursorPlace::Row(first_pattern.to_string())));
    reader.press(ENTER);
    assert_eq!(
        reader.details().map(|details| details.stripe.caption.as_str()),
        Some("Editing Pattern: stabs")
    );
}

/// The reader on a submixer's page, still drawn from its capture, its cursor on a gauge that starts at none.
fn on_amount() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::opened_on(Some(UiCaptureStart::Page(MIXER_PAGE.into())));
    assert!(reader.click(AMOUNT, UiClickCount::Single));
    reader
}

fn gauge_fraction(reader: &UiDescriptionReader, label: &str) -> Option<f64> {
    match reader.field(label)?.control {
        UiFieldControl::Gauge { fraction, .. } => Some(fraction),
        _ => None,
    }
}

#[test]
fn the_brackets_step_a_gauge_by_a_twentieth_and_a_step_past_its_end_is_refused() {
    let mut reader = on_amount();
    let (none, a_twentieth) = (0.0, 0.05);
    reader.press(LEFT_BRACKET);
    assert_eq!(gauge_fraction(&reader, AMOUNT), Some(none));
    let refusal = reader.info_bar().expect("the info bar is described");
    assert!(refusal.is_refusal);
    assert_eq!(refusal.text, "the name (lead) is already in use");
    reader.press(RIGHT_BRACKET);
    assert_eq!(gauge_fraction(&reader, AMOUNT), Some(a_twentieth));
    assert_eq!(reader.value(AMOUNT), Some("5%"));
    assert!(!reader.info_bar().expect("the info bar is described").is_refusal);
}

#[test]
fn a_drag_sets_a_gauge_to_the_place_dragged_to() {
    let mut reader = on_amount();
    let place = 0.42;
    assert!(reader.drag(AMOUNT, place));
    assert_eq!(gauge_fraction(&reader, AMOUNT), Some(place));
    assert_eq!(reader.value(AMOUNT), Some("42%"));
    assert_eq!(reader.cursor(), Some(field_place(None, AMOUNT)));
}

#[test]
fn enter_flips_a_toggle() {
    let mut reader = UiDescriptionReader::opened_on(Some(UiCaptureStart::Page(MIXER_PAGE.into())));
    assert!(reader.move_to("Mute"));
    reader.press(ENTER);
    assert_eq!(
        reader.field("Mute").map(|field| field.control.clone()),
        Some(UiFieldControl::Toggle { is_on: true })
    );
}

#[test]
fn a_click_and_the_arrows_move_the_sidebars_cursor() {
    let mut reader = UiDescriptionReader::new();
    let (first, second) = ("bounce", "drive");
    assert_eq!(reader.sidebar_cursor(), Some(UiCursorPlace::Row(first.to_string())));
    assert!(reader.click(second, UiClickCount::Single));
    assert_eq!(reader.sidebar_cursor(), Some(UiCursorPlace::Row(second.to_string())));
    reader.press(UP);
    assert_eq!(reader.sidebar_cursor(), Some(UiCursorPlace::Row(first.to_string())));
    let first_scene = "intro";
    assert_eq!(reader.cursor(), Some(UiCursorPlace::SceneHeader(first_scene.to_string())));
}

#[test]
fn any_key_on_the_stress_table_changes_every_cell() {
    let mut reader = UiDescriptionReader::opened_on(Some(UiCaptureStart::StressTable));
    let cells = |reader: &UiDescriptionReader| -> Vec<String> {
        let Some(UiPageDescription::List(UiListDescription { rows, .. })) = reader.page() else {
            return Vec::new();
        };
        rows.iter().flat_map(|row| row.cells.iter().map(|cell| cell.text.clone())).collect()
    };
    let before = cells(&reader);
    let all_cells = 1300;
    assert_eq!(before.len(), all_cells);
    reader.press(DOWN);
    let after = cells(&reader);
    assert!(before.iter().zip(&after).all(|(was, now)| was != now));
}

#[test]
fn the_window_opens_on_every_capture_by_its_name_where_a_person_reaches_it() {
    let mut problems = Vec::new();
    for capture in UiCaptureStart::all() {
        let found =
            UiCaptureStart::named(capture.name()).expect("every capture is found by its name");
        let reader = UiDescriptionReader::opened_on(Some(found));
        let is_refusal = reader.info_bar().is_some_and(|bar| bar.is_refusal);
        match (&capture, capture.address(), reader.page()) {
            (UiCaptureStart::File(UiCaptureFile::InfoBarRefusal), ..) if is_refusal => {}
            (UiCaptureStart::File(_), _, Some(UiPageDescription::Arrange(_))) => {}
            (UiCaptureStart::StressTable, _, Some(UiPageDescription::List(_))) => {}
            (UiCaptureStart::Page(_), Some(address), Some(UiPageDescription::Details(_))) => {
                problems.extend(page_problems(&reader, &address));
            }
            _ => problems.push(format!("{} opens no page of its own", capture.name())),
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn the_listing_has_a_line_for_each_capture_and_a_wrong_name_or_option_is_refused_with_it() {
    let listing = UiCaptureStart::listing();
    let names: Vec<&str> = listing.lines().filter_map(|line| line.split(TAB).next()).collect();
    let all: Vec<UiCaptureStart> = UiCaptureStart::all().collect();
    assert_eq!(names, all.iter().map(UiCaptureStart::name).collect::<Vec<_>>());
    assert!(listing.contains("the page of track_chords"), "{listing}");
    let words = |words: &[&str]| words.iter().map(|word| (*word).to_string()).collect::<Vec<_>>();
    let wrong = "no such capture";
    let refused = UiStartRequest::read(&words(&[CAPTURE_OPTION, wrong]));
    assert!(refused.is_err_and(|text| text.contains(wrong) && text.contains(&listing)));
    assert!(UiStartRequest::read(&words(&[CAPTURE_OPTION])).is_err());
    let unknown = "--no-such-option";
    let refused = UiStartRequest::read(&words(&[unknown]));
    assert!(refused.is_err_and(|text| text.contains(unknown)));
    assert_eq!(UiStartRequest::read(&words(&[LIST_CAPTURES_OPTION])), Ok(UiStartRequest::List));
    assert_eq!(UiStartRequest::read(&[]), Ok(UiStartRequest::Set(None)));
    let set = "songs/a set.yml";
    assert_eq!(UiStartRequest::read(&words(&[set])), Ok(UiStartRequest::Set(Some(set.into()))));
    let stress = UiStartRequest::read(&words(&[CAPTURE_OPTION, STRESS_TABLE]));
    assert_eq!(stress, Ok(UiStartRequest::Capture(UiCaptureStart::StressTable)));
}
