// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a person moves over and opens the pages of the tests' set: Arrange's cursor and what it opens, each page's
//! tabs, columns and pickers, the sidebar's cursor and groups, and the stress table.

use llamatron_model::objects::choices::time_lengths::LONGEST_BARS;
use llamatron_model::objects::generators::{accompaniment, musician, timing};
use llamatron_model::objects::track_type::TrackType;
use llamatron_strings::labels::{
    MSG_NO_DRAWS_CONFIGURED, MSG_OVER_SHAPE_PART, MSG_RESET_DRAWS_TAB, MSG_SHAPES_TAB,
};
use llamatron_strings::marks::MSG_CONFIGURE_STEPS;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::window::{
    MSG_WINDOW_ALL_PATTERNS, MSG_WINDOW_NOT_BUILT, MSG_WINDOW_UNGROUPED_PATTERNS,
};

use crate::description::details::{
    UiColumnDescription, UiColumnGroupDescription, UiDetailsDescription, UiFieldChoices,
    UiFieldControl,
};
use crate::description::list::UiListDescription;
use crate::description::page::UiPageDescription;
use crate::description::sidebar::UiModeId;
use crate::description::subwindow::{UiDropdownAnchor, UiSubwindowDescription};
use crate::keys::constants::{CTRL_Z, DOWN, ENTER, ESCAPE, LEFT, PAGEDOWN, PAGEUP, RIGHT, UP};
use crate::testing::constants::{SET_PAGE, TEST_SCENE, TEST_TRACK};
use crate::testing::live_pages::every_page_window;
use crate::testing::{field_place, UiDescriptionReader};
use crate::window::cursor_place::UiCursorPlace;
use crate::window::input::UiClickCount;
use crate::window::page_address::UiPageAddress;
use crate::window::targets::UiTargetTable;
use crate::window::UiWindow;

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
fn the_arrows_stop_on_each_plus_cell_and_enter_or_a_click_there_adds_a_track_or_a_scene() {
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
    reader.press(ENTER);
    let kinds: Vec<String> =
        TrackType::DRUM_KINDS.iter().map(|kind| kind.label().to_string()).collect();
    assert_eq!(reader.subwindow_rows(), kinds, "the drums' + asks a drum or a kit");
    reader.press(ESCAPE);
    let scenes = |reader: &UiDescriptionReader| match reader.page() {
        Some(UiPageDescription::Arrange(arrange)) => arrange.scenes.len(),
        _ => 0,
    };
    let before = scenes(&reader);
    assert!(reader.click_place(&UiCursorPlace::AddScene, UiClickCount::Single));
    assert_eq!(scenes(&reader), before + 1);
    assert!(matches!(reader.cursor(), Some(UiCursorPlace::SceneHeader(_))));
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
    assert_eq!(caption.as_deref(), Some("EDITING CLIP: (intro, bass)"));
    reader.press(ESCAPE);
    assert!(reader.click_cell(bass, intro, UiClickCount::Double));
    assert!(reader.details().is_some());
}

/// The names a page must show of its object: the set's own page by its caption, an item by the name its mode's list
/// shows it by.
fn names_of(address: &UiPageAddress) -> Vec<&str> {
    match address {
        UiPageAddress::Track { track } => vec![track],
        UiPageAddress::Scene { scene } => vec![scene],
        UiPageAddress::Clip { track, scene } => vec![track, scene],
        UiPageAddress::SetFile => vec![SET_PAGE],
        UiPageAddress::Item { mode, name } => vec![mode.label(name)],
        UiPageAddress::Arrange | UiPageAddress::StressTable => Vec::new(),
    }
}

/// What is wrong with the page a reader shows for an address: it is not that object's, or it does not name it, or its
/// cursor is not on its tab or its first field.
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
    assert!(reader.click(TEST_TRACK, UiClickCount::Double));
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
        let rows = reader.sidebar().map(|sidebar| sidebar.list.rows.clone()).unwrap_or_default();
        // The last row adds an item, which the lists' edits' walk holds.
        let shown: Vec<_> = rows.into_iter().filter(|row| !row.is_new_item).collect();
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
    let (chords, first_of_chords) = ("chords", "pushes");
    assert_eq!(group(&reader).as_deref(), Some(MSG_WINDOW_ALL_PATTERNS), "every pattern first");
    assert!(reader.click_group());
    let picked = reader.subwindow_rows();
    let first_two = [MSG_WINDOW_ALL_PATTERNS, MSG_WINDOW_UNGROUPED_PATTERNS].map(String::from);
    assert_eq!(picked.get(..first_two.len()), Some(first_two.as_slice()), "{picked:?}");
    assert!(picked.iter().any(|name| name == chords), "{picked:?}");
    assert!(reader.click_subwindow_row(chords));
    assert!(reader.subwindow_rows().is_empty());
    assert_eq!(group(&reader).as_deref(), Some(chords));
    let first_row =
        reader.sidebar().and_then(|sidebar| Some(sidebar.list.rows.first()?.name().to_string()));
    assert_eq!(first_row.as_deref(), Some(first_of_chords));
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
    reader.click(TEST_TRACK, UiClickCount::Double);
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
    reader.click(TEST_TRACK, UiClickCount::Double);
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
    reader.click(TEST_TRACK, UiClickCount::Double);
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
    reader.click(TEST_TRACK, UiClickCount::Double);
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

/// Every tab of the page a window shows, on each of its sides, as each side and tab is clicked in turn: the reader on
/// the window, and the page as each tab shows it.
fn every_tab_shown(window: UiWindow) -> (UiDescriptionReader, Vec<UiDetailsDescription>) {
    let mut reader = UiDescriptionReader::of(window);
    let sides = reader.details().map(|page| page.sides.clone()).unwrap_or_default();
    let sides: Vec<Option<String>> = match sides.is_empty() {
        true => vec![None],
        false => sides.into_iter().map(|side| Some(side.title)).collect(),
    };
    let mut shown = Vec::new();
    for side in sides {
        if let Some(side) = side {
            reader.click(&side, UiClickCount::Single);
        }
        let tabs = reader.details().map(|page| page.tabs.clone()).unwrap_or_default();
        if tabs.is_empty() {
            shown.extend(reader.details().cloned());
        }
        for tab in tabs {
            reader.click_place(&UiCursorPlace::Tab(tab.title), UiClickCount::Single);
            shown.extend(reader.details().cloned());
        }
    }
    (reader, shown)
}

/// Show the side and the tab a page shows on a reader, by clicking them.
fn show_side_and_tab(reader: &mut UiDescriptionReader, tab: &UiDetailsDescription) {
    let chosen = tab.sides.iter().filter(|side| side.is_chosen).chain(tab.chosen_tab());
    for label in chosen {
        reader.click_place(&UiCursorPlace::Tab(label.title.clone()), UiClickCount::Single);
    }
}

/// The first move of the arrows the page as shown offers that is not made yet: a field and the arrow pressed there.
fn next_move(
    reader: &UiDescriptionReader,
    made: &[(UiCursorPlace, &'static str)],
) -> Option<(UiCursorPlace, &'static str)> {
    let shown = reader.details().map(|page| page.groups.clone()).unwrap_or_default();
    let mut moves = shown.iter().flat_map(column_moves).map(|(from, key, _)| (from, key));
    moves.find(|(from, key)| !made.iter().any(|(at, by)| at == from && by == key))
}

/// What goes wrong on one tab of a page: a place standing for more than one target, and each move of the arrows that
/// lands anywhere but the field it must.
fn column_move_problems(
    reader: &mut UiDescriptionReader,
    page: &str,
    tab: &UiDetailsDescription,
) -> Vec<String> {
    show_side_and_tab(reader, tab);
    let repeated = repeated_places(tab);
    let mut problems: Vec<String> = repeated
        .iter()
        .map(|place| format!("{page}: {place:?} stands for more than one target"))
        .collect();
    // The moves are read from the page as it shows when each is made, since the cursor on a kit's voice's name shows
    // that voice's settings beside; a move is made once from each field the page shows.
    let mut made = Vec::new();
    while let Some((from, key)) = next_move(reader, &made) {
        made.push((from.clone(), key));
        let is_shown = reader.click_place(&from, UiClickCount::Single);
        // A click on a choice field opens its picker too, which ESC closes, the cursor staying on the field.
        if !reader.subwindow_rows().is_empty() {
            reader.press(ESCAPE);
        }
        let shown = reader.details().map(|page| page.groups.clone()).unwrap_or_default();
        let to = shown.iter().flat_map(column_moves).find(|(at, by, _)| *at == from && *by == key);
        let to = to.map(|(_, _, to)| to).unwrap_or_default();
        // Held, an arrow stays at the page's edge, where pressed fresh it gives the keys to the sidebar.
        reader.step(key);
        let landed = reader.cursor();
        if !is_shown || !landed.as_ref().is_some_and(|landed| to.contains(landed)) {
            problems.push(format!("{page}: {key} from {from:?} lands on {landed:?}, not {to:?}"));
        }
    }
    problems
}

#[test]
fn the_arrows_move_from_every_field_of_every_tab_along_its_column_and_to_the_column_beside() {
    let mut problems = Vec::new();
    for (name, window) in every_page_window() {
        let (mut reader, tabs) = every_tab_shown(window);
        for tab in &tabs {
            problems.extend(column_move_problems(&mut reader, &name, tab));
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

/// Every tab of a track's page is fields, or a list such as its More Generators, that the cursor moves through.
#[test]
fn every_tab_of_a_tracks_page_is_fields_or_a_list_the_cursor_moves_through_never_characters() {
    let mut drawn = Vec::new();
    for (name, window) in every_page_window() {
        if !name.starts_with("Track") {
            continue;
        }
        let (_, tabs) = every_tab_shown(window);
        let characters = tabs.iter().filter(|tab| {
            let has_fields = !tab.groups.is_empty() || tab.table.is_some();
            tab.grid.is_some() || (!has_fields && tab.list.is_none())
        });
        drawn.extend(characters.map(|tab| format!("{name}: {:?}", tab.chosen_tab())));
    }
    assert!(drawn.is_empty(), "{drawn:#?}");
}

/// What goes wrong with the pickers of a tab's choice fields: each opens on a click and on ENTER, titled by the
/// field's label and listing the field's choices, its cursor and its mark on the field's current choice; Down moves its
/// cursor; ESC closes it; ENTER closes it, never saying choosing is not built.
fn picker_problems(
    reader: &mut UiDescriptionReader,
    page: &str,
    tab: &UiDetailsDescription,
) -> Vec<String> {
    show_side_and_tab(reader, tab);
    let fields =
        tab.groups.iter().flat_map(|group| &group.columns).flat_map(|column| {
            column.fields.iter().map(|field| (column.heading.as_deref(), field))
        });
    let problems = fields.filter_map(|(heading, field)| {
        let UiFieldControl::Choice { choices } = &field.control else { return None };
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
    let said = reader.status().map(|bar| bar.text.clone());
    let is_closed = reader.subwindow_rows().is_empty();
    // The choice is stored, which undo takes back for the next field's picker.
    reader.press(CTRL_Z);
    let is_right = on_click == expected && on_enter == expected;
    (!is_right || moved != below || !is_closed || said == Some(not_built)).then(|| {
        format!("on a click {on_click:?}, on ENTER {on_enter:?}; Down to {moved:?}, then {said:?}")
    })
}

#[test]
fn every_choice_field_opens_its_picker_on_the_current_choice_on_a_click_and_on_enter() {
    let mut problems = Vec::new();
    for (name, window) in every_page_window() {
        let (mut reader, tabs) = every_tab_shown(window);
        for tab in &tabs {
            problems.extend(picker_problems(&mut reader, &name, tab));
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

/// A shape's Over, on a scene's Shapes tab, offers the pattern's gate lengths up to 4 bars, then each whole bar after
/// them up to 64 bars, under the row that leaves it out (1503 B).
#[test]
fn a_shapes_over_offers_the_gate_lengths_then_each_bar_up_to_64_bars() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(TEST_SCENE, UiClickCount::Double));
    assert!(
        reader.click_place(&UiCursorPlace::Tab(MSG_SHAPES_TAB.to_string()), UiClickCount::Single)
    );
    let columns = reader.details().map(|page| page.groups.clone()).unwrap_or_default();
    let over = columns.iter().flat_map(|group| &group.columns).find_map(|column| {
        let field = column.fields.iter().find(|field| field.label == MSG_OVER_SHAPE_PART)?;
        Some(field_place(column.heading.as_deref(), &field.label))
    });
    assert!(reader.click_place(&over.expect("a shape's Over"), UiClickCount::Single));
    // The first row leaves the length out, the shape then spanning the whole.
    let rows: Vec<String> = reader.subwindow_rows().into_iter().skip(1).collect();
    let gates = ["1/64", "1/32", "1/16", "1/8", "1/4", "1/2", "1 bar", "2 bars", "4 bars"];
    assert_eq!(rows.get(..gates.len()), Some(gates.map(str::to_string).as_slice()), "{rows:?}");
    // From the last gate length, 4 bars, on.
    let counts: Vec<i64> = rows[gates.len() - 1..]
        .iter()
        .map_while(|row| row.strip_suffix(" bars")?.parse().ok())
        .collect();
    let steps = counts.iter().zip(counts.iter().skip(1)).all(|(count, next)| *next == count + 1);
    assert!(steps, "each bar after 4 bars, one at a time: {counts:?}");
    assert_eq!(counts.last(), Some(&LONGEST_BARS), "{counts:?}");
}

#[test]
fn a_clips_patterns_are_a_tab_of_their_own_beside_settings_and_open_on_enter() {
    let mut reader = UiDescriptionReader::new();
    reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double);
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
        Some("EDITING PATTERN: stabs")
    );
}

#[test]
fn a_click_and_the_arrows_move_the_sidebars_cursor() {
    let mut reader = UiDescriptionReader::new();
    let (first, second) = ("bounce", "bridge tune");
    assert_eq!(reader.sidebar_cursor(), None, "no row is chosen before a click or an arrow");
    assert!(reader.click(second, UiClickCount::Single));
    assert_eq!(reader.sidebar_cursor(), Some(UiCursorPlace::Row(second.to_string())));
    reader.press(UP);
    assert_eq!(reader.sidebar_cursor(), Some(UiCursorPlace::Row(first.to_string())));
}

#[test]
fn any_key_on_the_stress_table_changes_every_cell() {
    let mut reader = UiDescriptionReader::of(UiWindow::on_stress_table().expect("a new set opens"));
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

/// A track's generator settings edited on a page of their own show what the text UI's fields show: an Accompaniment's
/// Bar the name of the ready-made bar it plays, a Timing part's steps "[configure]", whose ENTER says their editor is not
/// built yet, and a Musician's Sections a heading of no value.
#[test]
fn a_generators_settings_edited_on_a_page_of_their_own_show_what_the_text_ui_shows() {
    let mut reader = UiDescriptionReader::new();
    let (bass, folk_strum) = ("bass", "folk strum");
    assert!(reader.click(bass, UiClickCount::Double));
    assert!(reader.click(accompaniment::MSG_TAB_LABEL, UiClickCount::Single));
    assert_eq!(reader.value(accompaniment::MSG_BAR_LABEL), Some(folk_strum));
    assert!(reader.click(timing::MSG_TAB_LABEL, UiClickCount::Single));
    assert_eq!(reader.value(timing::MSG_RUSH_STEPS_LABEL), Some(MSG_CONFIGURE_STEPS));
    assert!(reader.move_to(timing::MSG_RUSH_STEPS_LABEL));
    reader.press(ENTER);
    let not_built =
        named(MSG_WINDOW_NOT_BUILT, &[(fill::ACTION, timing::MSG_RUSH_STEPS_LABEL.into())]);
    assert_eq!(reader.status().map(|status| status.text.clone()), Some(not_built));
    assert!(reader.click(musician::MSG_TAB_LABEL, UiClickCount::Single));
    assert_eq!(reader.value(musician::MSG_SECTIONS_CAPTION), Some(""));
}

/// A scene's Reset Draws tab says there are no draws to start again where no draw of the song holds values, as the
/// tests' set's draws hold none.
#[test]
fn a_scenes_reset_draws_tab_says_no_draws_are_configured_where_no_draw_holds_values() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(TEST_SCENE, UiClickCount::Double));
    assert!(reader.click(MSG_RESET_DRAWS_TAB, UiClickCount::Single));
    assert!(reader.field(MSG_NO_DRAWS_CONFIGURED).is_some(), "{}", reader.details_text());
}
