// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a person moves over and opens the pages of the tests' set: Arrange's cursor and what it opens, each page's
//! tabs, columns and pickers, the sidebar's cursor and groups, and the stress table.

use std::path::Path;

use llamatron_core::editing::inherited::InheritedFrom;
use llamatron_core::editing::tab_name::TabName;
use llamatron_model::constants::tabs;
use llamatron_model::objects::choices::time_lengths::LONGEST_BARS;
use llamatron_model::objects::generators::chords::MSG_CHORDS_FROM_LABEL;
use llamatron_model::objects::generators::musician::{
    MSG_LOUDNESS_LABEL, MSG_RANGE_LABEL, MSG_TAB_LABEL, MSG_TUNE_FROM_LABEL,
};
use llamatron_model::objects::generators::{accompaniment, timing};
use llamatron_model::objects::ids::{SceneId, TrackId};
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::pages::is_pattern_drawing;
use llamatron_model::pages::lists::ListRowId;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_model::pages::sound_tabs::part_tabs;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_strings::labels::{
    MSG_DETAILS_TAB, MSG_DIRECTION_LABEL, MSG_ENTRY_SIZE_LABEL, MSG_MIDI_ENGINE, MSG_NAME_LABEL,
    MSG_NO_DRAWS_CONFIGURED, MSG_OFF_ENGINE, MSG_OVER_SHAPE_PART, MSG_PATTERN_ORDER_LABEL,
    MSG_RESET_DRAWS_TAB, MSG_SHAPES_TAB, MSG_STEP_SIZE_LABEL, MSG_TIME_SIGNATURE_LABEL,
};
use llamatron_strings::marks::MSG_CONFIGURE_STEPS;
use llamatron_strings::messages::MSG_PATTERN_FOR_CLIP_TITLE;
use llamatron_strings::text::labels::MSG_EXISTING_PATTERN_CHOICE;
use llamatron_strings::text::window::MSG_WINDOW_ADD_ROW;

use crate::description::arrange::UiArrangeDescription;
use crate::description::details::UiFieldControl;
use crate::description::list::UiListDescription;
use crate::description::page::UiPageDescription;
use crate::description::subwindow::UiSubwindowDescription;
use crate::looks::measures::GAUGE_SEGMENTS;
use crate::testing::constants::{ENGINE_FIELD, KIT_TRACK, SET_PAGE, TEST_SCENE, TEST_TRACK};
use crate::testing::live_pages::{every_page_window, every_tab};
use crate::testing::{item_names, press_on, test_window, window_of, UiDescriptionReader};
use crate::window::input::UiClickCount;
use crate::window::targets::UiTargetTable;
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
    assert_eq!(
        press_to_edge(&mut reader, Key::Up),
        Some(Focus::Corner),
        "the gear tops the scenes"
    );
    reader.press(Key::Down);
    assert_eq!(reader.cursor(), reader.scene_header(first_scene));
    reader.press(Key::Right);
    let first_header = reader.track_header(first_track);
    assert_eq!(press_to_edge(&mut reader, Key::Up), first_header);
    assert_eq!(press_to_edge(&mut reader, Key::Left), Some(Focus::Corner));
    let drums_plus = Some(Focus::AddTrack { is_drums: true, scene: None });
    assert_eq!(press_to_edge(&mut reader, Key::Right), drums_plus);
    let (last_track, last_scene) = ("drums", "ending");
    let ending = match reader.scene_header(last_scene) {
        Some(Focus::SceneHeader(scene)) => Some(scene),
        _ => None,
    };
    let lowest_plus = Some(Focus::AddTrack { is_drums: true, scene: ending });
    assert_eq!(press_to_edge(&mut reader, Key::Down), lowest_plus, "the + column runs down");
    reader.press(Key::Left);
    assert_eq!(reader.cursor(), reader.cell(last_track, last_scene));
    press_to_edge(&mut reader, Key::Left);
    assert_eq!(press_to_edge(&mut reader, Key::Down), Some(Focus::AddScene));
    assert_eq!(press_to_edge(&mut reader, Key::Right), Some(Focus::AddScene));
}

/// Right pressed until the cursor stops: each place it stood on after the one it started on.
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

/// The places of a row of Arrange's grid after its first, as the window describes them, the rows of the headers'
/// upper and lower halves being the first two.
fn row_after_its_first(reader: &UiDescriptionReader, row: usize) -> Vec<Focus> {
    let grid = match reader.page() {
        Some(UiPageDescription::Arrange(arrange)) => arrange.grid(),
        _ => Vec::new(),
    };
    let places = grid.into_iter().nth(row).into_iter().flatten().flatten();
    places.map(|(_, place)| place).skip(1).collect()
}

/// On a set whose file lists its drum tracks first, Right from the first scene's header stands on each track's cell
/// of the scene, the melodic tracks' "+" column, each drum track's cell and the drums' "+" column, as the text UI's
/// cursor did on every row; from the corner it stands on the upper half of each track's header and both "+" (3262).
#[test]
fn right_reaches_each_drum_track_and_both_plus_columns_on_a_scene_and_the_headers_where_the_drums_come_first(
) {
    let set = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/by_genre/video_game/incoming_message.yml"
    );
    let mut reader = UiDescriptionReader::of(window_of(Path::new(set)));
    let (headers, first_scene) = (0, TrackHalf::ALL.len());
    let scene = match reader.cursor() {
        Some(Focus::SceneHeader(scene)) => Some(scene),
        _ => None,
    };
    let reached = walk_right(&mut reader);
    let pluses = [false, true].map(|is_drums| Focus::AddTrack { is_drums, scene });
    assert!(pluses.iter().all(|plus| reached.contains(plus)), "{reached:?}");
    assert_eq!(reached, row_after_its_first(&reader, first_scene));
    press_to_edge(&mut reader, Key::Up);
    press_to_edge(&mut reader, Key::Left);
    assert_eq!(reader.cursor(), Some(Focus::Corner));
    assert_eq!(walk_right(&mut reader), row_after_its_first(&reader, headers));
}

/// On a song with no scenes the cursor starts on the corner, as the text UI's did, so that the arrows reach the "+"
/// columns and the "+" that adds a scene.
#[test]
fn on_a_song_of_no_scenes_the_cursor_starts_on_the_corner_and_reaches_every_plus() {
    let set = concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/data/opening/kit_voices_short.yml");
    let mut reader = UiDescriptionReader::of(window_of(Path::new(set)));
    assert_eq!(reader.cursor(), Some(Focus::Corner));
    let headers = 0;
    let reached = walk_right(&mut reader);
    let pluses = [false, true].map(|is_drums| Focus::AddTrack { is_drums, scene: None });
    assert!(pluses.iter().all(|plus| reached.contains(plus)), "{reached:?}");
    assert_eq!(reached, row_after_its_first(&reader, headers));
    press_to_edge(&mut reader, Key::Left);
    assert_eq!(press_to_edge(&mut reader, Key::Down), Some(Focus::AddScene));
}

#[test]
fn the_arrows_stop_on_each_plus_cell_and_enter_or_a_click_there_adds_a_track_or_a_scene() {
    let mut reader = UiDescriptionReader::new();
    let scene = match press_to_edge(&mut reader, Key::Left) {
        Some(Focus::SceneHeader(scene)) => Some(scene),
        _ => None,
    };
    let pluses: Vec<Focus> = walk_right(&mut reader)
        .into_iter()
        .filter(|place| matches!(place, Focus::AddTrack { .. }))
        .collect();
    let both_kinds = [false, true].map(|is_drums| Focus::AddTrack { is_drums, scene });
    assert_eq!(pluses, both_kinds, "a scene's row has both + columns");
    assert_eq!(reader.cursor(), Some(both_kinds[1].clone()), "the last place");
    reader.press(Key::Enter);
    let kinds: Vec<String> =
        TrackType::DRUM_KINDS.iter().map(|kind| kind.label().to_string()).collect();
    assert_eq!(reader.subwindow_rows(), kinds, "the drums' + asks a drum or a kit");
    reader.press(Key::Escape);
    let scenes = |reader: &UiDescriptionReader| match reader.page() {
        Some(UiPageDescription::Arrange(arrange)) => arrange.scenes.len(),
        _ => 0,
    };
    let before = scenes(&reader);
    assert!(reader.click_place(&Focus::AddScene, UiClickCount::Single));
    assert_eq!(scenes(&reader), before + 1);
    assert!(matches!(reader.cursor(), Some(Focus::SceneHeader(_))));
}

/// A double click whose first click acted, as one on a `+` adds a track, is let be at its second, so that it adds one
/// track as ENTER does; but a double click later on what then stands there, with a key between, opens it.
#[test]
fn a_second_click_is_let_be_only_right_after_a_first_that_acted() {
    let mut reader = UiDescriptionReader::new();
    let tracks = |reader: &UiDescriptionReader| match reader.page() {
        Some(UiPageDescription::Arrange(arrange)) => arrange.tracks().count(),
        _ => 0,
    };
    let before = tracks(&reader);
    let plus = Focus::AddTrack { is_drums: false, scene: None };
    let places = reader.page().map(UiPageDescription::places).unwrap_or_default();
    let target = UiTargetTable::of(places).target(&plus).expect("the + of the tracks");
    let double =
        |reader: &mut UiDescriptionReader| reader.send(press_on(target, UiClickCount::Double));
    assert!(reader.click_place(&plus, UiClickCount::Single));
    double(&mut reader);
    assert_eq!(tracks(&reader), before + 1, "two clicks on a + add one track");
    assert!(matches!(reader.page(), Some(UiPageDescription::Arrange(_))), "the second is let be");
    let added = reader.cursor();
    reader.press(Key::Down);
    reader.press(Key::Up);
    assert_eq!(reader.cursor(), added);
    double(&mut reader);
    assert!(reader.details().is_some(), "a later double click opens what stands there");
}

/// ENTER or a double click on a clip opens its page, and on an empty cell asks the pattern of a clip there (1516 A).
#[test]
fn enter_or_a_double_click_on_a_clip_opens_its_page_and_on_an_empty_cell_asks_its_pattern() {
    let (lead, bass, intro) = ("lead", "bass", "intro");
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_cell(lead, intro, UiClickCount::Double));
    assert!(matches!(reader.page(), Some(UiPageDescription::Arrange(_))));
    let asked = matches!(reader.subwindow(), Some(UiSubwindowDescription::Open { title, .. }) if title == MSG_PATTERN_FOR_CLIP_TITLE);
    assert!(asked, "{:?}", reader.subwindow());
    reader.press(Key::Escape);
    assert!(reader.click_cell(bass, intro, UiClickCount::Single));
    reader.press(Key::Enter);
    assert_eq!(reader.caption().as_deref(), Some("Clip for (Track: bass, Scene: intro)"));
    reader.press(Key::Escape);
    assert!(reader.click_cell(bass, intro, UiClickCount::Double));
    assert!(reader.details().is_some());
}

/// A double click on a clip opens its page, and ESC comes back to Arrange with the cursor on the clip clicked, as a click
/// puts the cursor on what it lands on.
#[test]
fn esc_from_a_page_a_double_click_opened_comes_back_to_arrange_on_the_clip_clicked() {
    let (bass, intro) = ("bass", "intro");
    let mut reader = UiDescriptionReader::new();
    let clicked = reader.cell(bass, intro).expect("the bass clip of the intro");
    assert_ne!(reader.cursor(), Some(clicked.clone()), "the cursor starts elsewhere");
    assert!(reader.click_cell(bass, intro, UiClickCount::Double));
    assert!(reader.details().is_some(), "the clip's page opens");
    reader.press(Key::Escape);
    assert!(matches!(reader.page(), Some(UiPageDescription::Arrange(_))));
    assert_eq!(reader.cursor(), Some(clicked), "the cursor stands on the clip clicked");
}

/// The names a page must show of its object: a track or a scene by the name Arrange shows it by, the set's own page by
/// its caption, an item by the name its mode's list shows it by.
fn names_of(address: &PageAddress, arrange: &UiArrangeDescription) -> Vec<String> {
    let track = |id: TrackId| {
        arrange.tracks().find(|header| header.id == id).map(|header| header.name.clone())
    };
    let scene = |id: SceneId| {
        arrange.scenes.iter().find(|row| row.header.id == id).map(|row| row.header.name.clone())
    };
    let names = match address {
        PageAddress::Track { track: id, .. } => vec![track(*id)],
        PageAddress::Scene { scene: id } => vec![scene(*id)],
        PageAddress::Clip { track: on, scene: at } => vec![track(*on), scene(*at)],
        PageAddress::SetFile => vec![Some(SET_PAGE.to_string())],
        PageAddress::Item { mode, name } => vec![Some((mode.list().label)(name).to_string())],
        PageAddress::Arrange
        | PageAddress::OwnEditor(_)
        | PageAddress::Pending(_)
        | PageAddress::StressTable => Vec::new(),
    };
    names.into_iter().map(|name| name.unwrap_or_else(|| format!("{address:?}"))).collect()
}

/// What is wrong with the page a reader shows for an address: it is not that object's, or it does not name it as
/// Arrange shows it, or its cursor is not on its tab or its first field.
fn page_problems(
    reader: &UiDescriptionReader,
    address: &PageAddress,
    arrange: &UiArrangeDescription,
) -> Vec<String> {
    let shown = reader.details_text();
    let names = names_of(address, arrange);
    let missing = names.iter().filter(|name| !shown.contains(name.as_str()));
    let mut problems: Vec<String> =
        missing.map(|name| format!("{address:?} does not show {name}")).collect();
    let Some(details) = reader.details() else {
        problems.push(format!("{address:?} opens no page"));
        return problems;
    };
    let first_field = || {
        let column = details.groups.first()?.columns.first()?;
        Some(Focus::Field(column.fields.first()?.id()?.clone()))
    };
    let chosen = details.chosen_tab().and_then(|tab| tab.name);
    // A pattern's page that opens on a tab it is drawn on puts the cursor in the drawing.
    let drawing = chosen.filter(|tab| is_pattern_drawing(*tab)).map(|_| Focus::GridCell);
    let first = drawing.or(chosen.map(Focus::Tab)).or_else(first_field);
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
        reader.details().map(|details| details.tabs.labels.clone()).unwrap_or_default()
    };
    let second = tabs(&reader).get(1).map(|tab| tab.title.clone()).expect("a track has tabs");
    reader.press(Key::Right);
    assert_eq!(reader.cursor(), Some(reader.tab_place(&second)));
    let chosen = reader.details().and_then(|details| details.chosen_tab().cloned());
    assert_eq!(chosen.map(|tab| tab.title), Some(second));
    reader.press(Key::Down);
    assert!(matches!(reader.cursor(), Some(Focus::Field(_))), "{:?}", reader.cursor());
}

#[test]
fn every_track_scene_and_clip_of_arrange_opens_its_own_page_showing_its_name() {
    let mut reader = UiDescriptionReader::new();
    let Some(UiPageDescription::Arrange(arrange)) = reader.page().cloned() else {
        panic!("the window starts on Arrange");
    };
    let mut problems = Vec::new();
    for (_, place) in arrange.places() {
        let address = match place {
            Focus::TrackHeader { track, half: TrackHalf::Track } => {
                PageAddress::Track { track, half: TrackHalf::Track }
            }
            Focus::SceneHeader(scene) => PageAddress::Scene { scene },
            Focus::Clip { track, scene } if arrange.clip_at(track, scene).is_some() => {
                PageAddress::Clip { track, scene }
            }
            _ => continue,
        };
        let is_clicked = reader.click_place(&place, UiClickCount::Double);
        assert!(is_clicked, "{address:?}");
        problems.extend(page_problems(&reader, &address, &arrange));
        reader.press(Key::Escape);
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn every_row_of_every_sidebar_mode_opens_its_page_on_enter_on_its_first_field() {
    let mut reader = UiDescriptionReader::new();
    let Some(UiPageDescription::Arrange(arrange)) = reader.page().cloned() else {
        panic!("the window starts on Arrange");
    };
    let modes: Vec<(SidebarMode, String)> = reader
        .sidebar()
        .map(|sidebar| sidebar.modes.iter().map(|mode| (mode.id, mode.title.clone())).collect())
        .unwrap_or_default();
    let mut problems = Vec::new();
    for (mode, title) in modes {
        assert!(reader.click_mode(&title));
        // The groups' headings open no page.
        let shown = reader.sidebar().map(|sidebar| item_names(&sidebar.list)).unwrap_or_default();
        if shown.is_empty() != (mode == SidebarMode::Generators) {
            problems.push(format!("{mode:?} lists {} rows", shown.len()));
        }
        for name in &shown {
            let address = PageAddress::Item { mode, name: name.clone() };
            reader.click(name, UiClickCount::Single);
            reader.press(Key::Enter);
            problems.extend(page_problems(&reader, &address, &arrange));
            reader.press(Key::Escape);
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
    reader.press(Key::Escape);
    assert!(
        matches!(reader.page(), Some(UiPageDescription::Arrange(_))),
        "one Escape reaches Arrange"
    );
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
    reader.click("Musician", UiClickCount::Single);
    assert_eq!(reader.chosen_tab(), Some("Musician"));
    reader.click("Track Settings", UiClickCount::Single);
    reader.press(Key::ShiftTab);
    assert_eq!(reader.chosen_tab(), Some("More Generators"), "round to the last");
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
    assert!(reader.open_instrument(TEST_TRACK), "the track's Instrument page opens");
    assert_eq!(reader.chosen_tab(), Some("Instrument Settings"));
    reader.click("Envelopes", UiClickCount::Single);
    assert!(reader.field("Attack").is_some());
}

/// The titles of tabs, each by its name.
fn titled(tabs: &[TabName]) -> Vec<String> {
    tabs.iter().map(TabName::label).collect()
}

/// A melodic track's Track page draws its tabs in five groups, a small gap before each but the first: Track Settings,
/// MIDI CCs, then Chords, Arp and Accompaniment, then Musician, Timing and Phrasing, then More Generators.
#[test]
fn a_melodic_tracks_page_draws_its_tabs_in_five_groups() {
    let mut reader = UiDescriptionReader::new();
    reader.click(TEST_TRACK, UiClickCount::Double);
    let groups = [
        titled(&[tabs::TRACK_SETTINGS]),
        titled(&[tabs::CC_LANES]),
        titled(&[tabs::CHORDS, tabs::ARP, tabs::ACCOMPANIMENT]),
        titled(&[tabs::MUSICIAN, tabs::TIMING, tabs::PHRASING]),
        titled(&[tabs::MORE_GENERATORS]),
    ];
    assert_eq!(reader.tab_groups(), groups);
}

/// A kit's Track page, which shows none of Chords, Arp, Accompaniment and Phrasing, draws Musician and Timing as a group
/// of their own between MIDI CCs and More Generators.
#[test]
fn a_kit_tracks_page_draws_the_generators_it_shows_in_their_groups() {
    let mut reader = UiDescriptionReader::new();
    reader.click(KIT_TRACK, UiClickCount::Double);
    let groups = [
        titled(&[tabs::TRACK_SETTINGS]),
        titled(&[tabs::CC_LANES]),
        titled(&[tabs::MUSICIAN, tabs::TIMING]),
        titled(&[tabs::MORE_GENERATORS]),
    ];
    assert_eq!(reader.tab_groups(), groups);
}

/// A Musician's tab shows Chords from and Range on a melodic track, and neither on a drum kit's, whose notes are not
/// pitches.
#[test]
fn a_musicians_tab_shows_chords_from_and_range_only_where_the_track_plays_pitches() {
    for (track, plays_pitches) in [(TEST_TRACK, true), (KIT_TRACK, false)] {
        let mut reader = UiDescriptionReader::new();
        reader.click(track, UiClickCount::Double);
        reader.click(MSG_TAB_LABEL, UiClickCount::Single);
        for label in [MSG_CHORDS_FROM_LABEL, MSG_RANGE_LABEL] {
            assert_eq!(reader.field(label).is_some(), plays_pitches, "{label} on {track}");
        }
        assert!(reader.field(MSG_TUNE_FROM_LABEL).is_some(), "Tune from on {track}");
    }
}

/// The middle of a gauge's segments, where a range as far below zero as above it has its zero.
const MIDDLE_SEGMENT: u32 = GAUGE_SEGMENTS / 2;

/// A Musician's Loudness, which goes as far below zero as above it, is a gauge with a mark at zero whatever it says: no
/// segment lit at 0, those to the right of the mark lit above it and those to its left below it.
#[test]
fn a_gauge_of_values_below_and_above_zero_marks_zero_and_lights_to_either_side_of_it() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(TEST_TRACK, UiClickCount::Double));
    assert!(reader.click(MSG_TAB_LABEL, UiClickCount::Single));
    assert!(reader.move_to(MSG_LOUDNESS_LABEL));
    let gauge = |reader: &UiDescriptionReader| {
        let control = reader.field(MSG_LOUDNESS_LABEL).map(|field| field.control.clone());
        let Some(UiFieldControl::Gauge { lit_from, lit_to, zero_at, .. }) = control else {
            panic!("Loudness is a gauge, not {control:?}")
        };
        assert_eq!(zero_at, Some(MIDDLE_SEGMENT), "the mark is at zero");
        (lit_from, lit_to)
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

/// A built-in synth's Instrument page draws its tabs in four groups: Instrument Settings; Presets; Oscillators,
/// Envelopes, Filter, Amp and FX; and Modulators and Mod Matrix.
#[test]
fn a_synths_instrument_page_draws_its_tabs_in_groups() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.open_instrument(TEST_TRACK), "the track's Instrument page opens");
    let parts = [
        part_tabs::OSCILLATORS,
        part_tabs::ENVELOPES,
        part_tabs::FILTER,
        part_tabs::AMP,
        part_tabs::FX,
    ];
    let groups = [
        titled(&[tabs::INSTRUMENT_SETTINGS]),
        titled(&[tabs::PRESETS]),
        titled(&parts),
        titled(&[part_tabs::MODULATORS, part_tabs::MATRIX]),
    ];
    assert_eq!(reader.tab_groups(), groups);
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
    assert_eq!(up_from(&mut reader, "Notes", "Transpose"), Some(name));
    let mut reader = UiDescriptionReader::new();
    assert!(reader.open_instrument(TEST_TRACK), "the track's Instrument page opens");
    let engine = reader.field_place(None, "Engine");
    assert_eq!(up_from(&mut reader, "SYNTH", "Mixer No."), Some(engine));
    reader.press(Key::Up);
    let tab = Some(reader.tab_place("Instrument Settings"));
    assert_eq!(reader.cursor(), tab, "Up from the top field reaches the row of tabs");
}

/// An instrument's Settings tab takes the same lines whether its Engine adds nothing (Off) or the most (MIDI), so that
/// the buttons under the tab box stand still as the Engine changes.
#[test]
fn the_settings_tab_takes_the_same_lines_whatever_the_engine_adds() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.open_instrument(TEST_TRACK), "the track's Instrument page opens");
    let mut lines = |engine: &str| {
        assert!(reader.click(ENGINE_FIELD, UiClickCount::Single), "the Engine's picker opens");
        assert!(reader.click_subwindow_row(engine), "{engine} is offered");
        assert_eq!(reader.value(ENGINE_FIELD), Some(engine));
        reader.details().map(|page| page.tab_box.rows)
    };
    let off = lines(MSG_OFF_ENGINE);
    let midi = lines(MSG_MIDI_ENGINE);
    assert!(off.is_some() && off == midi, "Off {off:?}, MIDI {midi:?}");
}

/// A shape's Over, on a scene's Shapes tab, steps from the length left out through the pattern's gate lengths up to 4
/// bars, then each whole bar after them up to 64 bars (1503 B), and stops there (3312).
#[test]
fn a_shapes_over_steps_through_the_gate_lengths_then_each_bar_up_to_64_bars() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(TEST_SCENE, UiClickCount::Double));
    let shapes = reader.tab_place(MSG_SHAPES_TAB);
    assert!(reader.click_place(&shapes, UiClickCount::Single));
    let columns = reader.details().map(|page| page.groups.clone()).unwrap_or_default();
    let over = columns.iter().flat_map(|group| &group.columns).find_map(|column| {
        let field = column.fields.iter().find(|field| field.label == MSG_OVER_SHAPE_PART)?;
        field.id().cloned().map(Focus::Field)
    });
    assert!(reader.click_place(&over.expect("a shape's Over"), UiClickCount::Single));
    // From the length left out, the shape then spanning the whole, `]` steps through each length to the longest.
    let offered = 2 * LONGEST_BARS;
    let mut rows: Vec<String> = Vec::new();
    for _ in 0..offered {
        reader.press(Key::Character(']'));
        let shown = reader.value(MSG_OVER_SHAPE_PART).unwrap_or_default().to_string();
        if rows.last() == Some(&shown) {
            break;
        }
        rows.push(shown);
    }
    let gates = [
        "1/64 bar", "1/32 bar", "1/16 bar", "1/8 bar", "1/4 bar", "1/2 bar", "1 bar", "2 bars",
        "4 bars",
    ];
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

/// The label of the field the page's cursor is on; none where it is on no field.
fn field_label(reader: &UiDescriptionReader) -> Option<String> {
    let Some(Focus::Field(id)) = reader.cursor() else { return None };
    reader.details().and_then(|page| page.field(&id).map(|field| field.label.clone()))
}

/// A clip's page opens on its Settings, which list its patterns as their first column under its Name: Down from the
/// tab reaches the Name and then the first pattern, Down and Up go along the list, Right reaches Pattern order, from
/// where Up reaches the Name and Left the first pattern, Up from which reaches the Name; ENTER opens the pattern, and ESC
/// from the pattern comes back to the clip on that pattern's row.
#[test]
fn a_clips_patterns_are_the_first_column_of_its_settings_and_open_on_enter() {
    let mut reader = UiDescriptionReader::new();
    reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double);
    let tabs: Vec<String> = reader
        .details()
        .map(|details| details.tabs.labels.iter().map(|tab| tab.title.clone()).collect())
        .unwrap_or_default();
    let settings = "Settings";
    assert_eq!(tabs.first().map(String::as_str), Some(settings));
    assert!(!tabs.iter().any(|tab| tab == "Patterns"), "no Patterns tab: {tabs:?}");
    assert_eq!(reader.chosen_tab(), Some(settings));
    assert_eq!(reader.cursor(), Some(reader.tab_place(settings)));
    reader.press(Key::Down);
    assert_eq!(field_label(&reader).as_deref(), Some(MSG_NAME_LABEL), "Down reaches the Name");
    reader.press(Key::Down);
    let stabs = "stabs";
    let first_pattern = Focus::Row(ListRowId::new(stabs));
    assert_eq!(reader.cursor(), Some(first_pattern.clone()), "then the first pattern");
    reader.press(Key::Down);
    assert_eq!(reader.cursor(), Some(Focus::NewItem), "Down goes along the list");
    reader.press(Key::Up);
    reader.press(Key::Right);
    let beside = field_label(&reader);
    assert_eq!(beside.as_deref(), Some(MSG_PATTERN_ORDER_LABEL), "Right reaches Pattern order");
    reader.press(Key::Up);
    assert_eq!(field_label(&reader).as_deref(), Some(MSG_NAME_LABEL), "Up from it the Name");
    reader.press(Key::Down);
    reader.press(Key::Right);
    reader.press(Key::Left);
    assert_eq!(reader.cursor(), Some(first_pattern.clone()), "Left the first pattern again");
    reader.press(Key::Up);
    assert_eq!(field_label(&reader).as_deref(), Some(MSG_NAME_LABEL), "Up from it the Name");
    reader.press(Key::Down);
    reader.press(Key::Enter);
    assert_eq!(reader.caption().as_deref(), Some("PATTERN: stabs"));
    reader.press(Key::Escape);
    assert_eq!(reader.chosen_tab(), Some(settings), "ESC comes back to the clip's Settings");
    assert_eq!(reader.cursor(), Some(first_pattern), "on the pattern's row");
}

/// The key that opens what the cursor stands on, J.
const JUMP: Key = Key::Character('j');

/// The patterns a clip's page lists, by their names.
fn listed_patterns(reader: &UiDescriptionReader) -> Vec<String> {
    let rows = reader.details().and_then(|page| page.list().cloned()).map(|list| list.rows);
    let rows = rows.unwrap_or_default().into_iter().filter(|row| !row.is_new_item);
    rows.map(|row| row.name().to_string()).collect()
}

/// The page J opens from a clip on Arrange, by its place; ESC from it must go back to Arrange with its cursor on the
/// clip.
fn jump_from_clip(reader: &mut UiDescriptionReader, place: &Focus) -> PageAddress {
    assert!(reader.click_place(place, UiClickCount::Single), "{place:?}");
    reader.press(JUMP);
    let opened = reader.window().page_address().clone();
    reader.press(Key::Escape);
    assert!(matches!(reader.page(), Some(UiPageDescription::Arrange(_))), "{place:?}");
    assert_eq!(reader.cursor(), Some(place.clone()), "ESC from {opened:?}");
    opened
}

/// J on each clip of Arrange playing one pattern opens that pattern; ESC goes back to Arrange with its cursor on the
/// clip.
#[test]
fn j_on_a_clip_of_one_pattern_opens_the_pattern_and_escape_comes_back_on_the_clip() {
    let mut reader = UiDescriptionReader::new();
    let Some(UiPageDescription::Arrange(arrange)) = reader.page().cloned() else {
        panic!("the window starts on Arrange");
    };
    let mut clips = 0;
    for (_, place) in arrange.places() {
        let Focus::Clip { track, scene } = place else {
            continue;
        };
        if arrange.clip_at(track, scene).is_none() {
            continue;
        }
        assert!(reader.click_place(&place, UiClickCount::Double), "{place:?}");
        let patterns = listed_patterns(&reader);
        reader.press(Key::Escape);
        let [only] = patterns.as_slice() else {
            continue;
        };
        clips += 1;
        assert_eq!(
            jump_from_clip(&mut reader, &place),
            PageAddress::pattern(only),
            "J on {place:?}"
        );
    }
    assert!(clips > 0, "the tests' set has no clip of one pattern");
}

/// J on a clip given a second pattern on its page opens the clip's own page; ESC goes back to Arrange with its cursor on
/// the clip.
#[test]
fn j_on_a_clip_of_several_patterns_opens_the_clip_and_escape_comes_back_on_the_clip() {
    let mut reader = UiDescriptionReader::new();
    reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double);
    let clip = reader.window().page_address().clone();
    assert!(reader.click(MSG_WINDOW_ADD_ROW, UiClickCount::Single));
    assert!(reader.click_subwindow_row(MSG_EXISTING_PATTERN_CHOICE));
    let added = reader.subwindow_rows().into_iter().next().expect("the track's kind has patterns");
    assert!(reader.click_subwindow_row(&added));
    assert!(listed_patterns(&reader).len() > 1, "{added} is added to the clip");
    reader.press(Key::Escape);
    let place = reader.cell(TEST_TRACK, TEST_SCENE).expect("the clip stands on Arrange");
    assert_eq!(jump_from_clip(&mut reader, &place), clip);
}

/// From a clip's page, its first pattern's row opened by ENTER: ESC comes back to the clip with its cursor on the
/// pattern's row, where J opens the pattern again.
#[test]
fn escape_from_a_clips_pattern_comes_back_to_the_clip_on_the_patterns_row() {
    let mut reader = UiDescriptionReader::new();
    reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double);
    let clip = reader.window().page_address().clone();
    // Down from the Settings tab reaches the clip's Name, and Down again its first pattern.
    reader.press(Key::Down);
    reader.press(Key::Down);
    let on_row = reader.cursor();
    let pattern = listed_patterns(&reader).first().cloned().expect("the clip plays a pattern");
    assert_eq!(on_row, Some(Focus::Row(ListRowId::new(&pattern))));
    reader.press(Key::Enter);
    assert_eq!(*reader.window().page_address(), PageAddress::pattern(&pattern));
    reader.press(Key::Escape);
    assert_eq!(*reader.window().page_address(), clip);
    assert_eq!(reader.cursor(), on_row, "ESC from the pattern comes back on its row");
    reader.press(JUMP);
    assert_eq!(*reader.window().page_address(), PageAddress::pattern(&pattern), "J on its row");
}

/// J on every row of every sidebar mode opens the row's page; ESC goes back to Arrange.
#[test]
fn j_on_a_sidebar_row_opens_its_page() {
    let mut reader = UiDescriptionReader::new();
    let modes: Vec<(SidebarMode, String)> = reader
        .sidebar()
        .map(|sidebar| sidebar.modes.iter().map(|mode| (mode.id, mode.title.clone())).collect())
        .unwrap_or_default();
    let mut problems = Vec::new();
    for (mode, title) in modes {
        assert!(reader.click_mode(&title));
        let names = reader.sidebar().map(|sidebar| item_names(&sidebar.list)).unwrap_or_default();
        for name in &names {
            let address = PageAddress::Item { mode, name: name.clone() };
            reader.click(name, UiClickCount::Single);
            reader.press(JUMP);
            if *reader.window().page_address() != address {
                problems
                    .push(format!("J on {address:?} opens {:?}", reader.window().page_address()));
            }
            reader.press(Key::Escape);
            if !matches!(reader.page(), Some(UiPageDescription::Arrange(_))) {
                problems.push(format!("ESC from {address:?} does not go back to Arrange"));
            }
            reader.click_mode(&title);
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn a_click_and_the_arrows_move_the_sidebars_cursor() {
    let mut reader = UiDescriptionReader::new();
    // Two patterns of one group, the second under the first.
    let (first, second) = ("bounce", "drive");
    assert_eq!(reader.sidebar_cursor(), None, "no row is chosen before a click or an arrow");
    assert!(reader.click(second, UiClickCount::Single));
    assert_eq!(reader.sidebar_cursor(), Some(Focus::Row(ListRowId::new(second))));
    reader.press(Key::Up);
    assert_eq!(reader.sidebar_cursor(), Some(Focus::Row(ListRowId::new(first))));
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
    reader.press(Key::Down);
    let after = cells(&reader);
    assert!(before.iter().zip(&after).all(|(was, now)| was != now));
}

/// A track's generator settings edited on a page of their own show what the text UI's fields show: an Accompaniment's
/// Bar the name of the ready-made bar it plays, a Timing part's steps "[configure]", whose ENTER opens their editor
/// after the track's part of the path, which a click on the track's name leaves the editor by (3389 B).
#[test]
fn a_generators_settings_edited_on_a_page_of_their_own_show_what_the_text_ui_shows() {
    let mut reader = UiDescriptionReader::new();
    let (bass, folk_strum) = ("bass", "folk strum");
    assert!(reader.click(bass, UiClickCount::Double));
    let track_path = reader.path();
    assert!(reader.click(accompaniment::MSG_TAB_LABEL, UiClickCount::Single));
    assert_eq!(reader.value(accompaniment::MSG_BAR_LABEL), Some(folk_strum));
    assert!(reader.click(timing::MSG_TAB_LABEL, UiClickCount::Single));
    assert_eq!(reader.value(timing::MSG_RUSH_STEPS_LABEL), Some(MSG_CONFIGURE_STEPS));
    assert!(reader.move_to(timing::MSG_RUSH_STEPS_LABEL));
    reader.press(Key::Enter);
    assert!(
        matches!(reader.window().page_address(), PageAddress::OwnEditor(_)),
        "the editor opens"
    );
    let expected = [track_path.clone(), vec![timing::MSG_RUSH_STEPS_LABEL.to_string()]].concat();
    assert_eq!(reader.path(), expected, "the editor's part after the track's");
    assert!(reader.click_path_part(bass), "the track's name is a part of the path");
    assert_eq!(reader.path(), track_path, "a click on the track's name shows the track's page");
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

/// Every setting's field on every tab of every page drawn from the tests' set shows a value, a toggle by its mark
/// alone: a setting its object leaves out shows what it plays, from the level above with where it comes from (3397, as
/// a pattern's Time signature and Entry size once showed nothing).
#[test]
fn every_settings_field_of_every_page_shows_a_value() {
    let mut blank = Vec::new();
    for (address, mut window) in every_page_window() {
        for tab in every_tab(&mut window) {
            window.session.navigation.trail_mut().top_mut().show_tab(tab);
            let UiPageDescription::Details(details) = &*window.describe_page() else { continue };
            let fields = details.fields().filter(|field| {
                let is_setting = field
                    .subject
                    .as_ref()
                    .is_some_and(|subject| matches!(subject.id, FieldId::Setting { .. }));
                let is_toggle = matches!(field.control, UiFieldControl::Toggle { .. });
                is_setting && !is_toggle && field.value_text.is_empty()
            });
            blank.extend(fields.map(|field| format!("{address} {tab:?} {}", field.label)));
        }
    }
    assert!(blank.is_empty(), "shown blank: {blank:#?}");
}

/// A clip with no name of its own shows its first pattern's name alone, also once the pattern is renamed; a name typed
/// replaces it, and Bksp gives the pattern's back. A step direction left out still says where it comes from.
#[test]
fn a_clip_with_no_name_of_its_own_shows_only_its_patterns_name() {
    let (pattern, renamed, typed) = ("stabs", "stabs again", "hits");
    let mut reader = UiDescriptionReader::new();
    reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double);
    let shown = |reader: &UiDescriptionReader, label: &str| {
        let field = reader.field(label).expect("the clip's Settings show it");
        (field.value_text.clone(), field.source_text.clone())
    };
    let alone = |name: &str| (name.to_string(), None);
    assert_eq!(shown(&reader, MSG_NAME_LABEL), alone(pattern));
    let (_, source) = shown(&reader, MSG_DIRECTION_LABEL);
    assert_eq!(source, InheritedFrom::Pattern.source_text());

    let type_name = |reader: &mut UiDescriptionReader, name: &str| {
        assert!(reader.move_to(MSG_NAME_LABEL));
        reader.press(Key::Enter);
        assert!(reader.type_in_box(name), "ENTER opens the name's box");
        reader.press(Key::Enter);
    };
    type_name(&mut reader, typed);
    assert_eq!(shown(&reader, MSG_NAME_LABEL), alone(typed));
    assert!(reader.move_to(MSG_NAME_LABEL));
    reader.press(Key::Backspace);
    assert_eq!(shown(&reader, MSG_NAME_LABEL), alone(pattern));

    reader.press(Key::Down);
    reader.press(Key::Enter);
    assert!(reader.click(MSG_DETAILS_TAB, UiClickCount::Single));
    type_name(&mut reader, renamed);
    reader.press(Key::Escape);
    assert_eq!(shown(&reader, MSG_NAME_LABEL), alone(renamed));
}

/// A pattern's Details tab shows the Step size, Time signature and Entry size it leaves out as the set's and the
/// song's, each with where it comes from: its own Step size cleared by Bksp shows the tests' set's 1/16, its song's
/// 4/4, its entry size one step.
#[test]
fn a_patterns_details_show_what_it_leaves_out_from_the_set_and_the_song() {
    let (pattern, step_size, signature) = ("verse tune", "1/16", "4/4");
    let mut window = test_window();
    assert!(window.open(PageAddress::pattern(pattern)));
    let mut reader = UiDescriptionReader::of(window);
    assert!(reader.click(MSG_DETAILS_TAB, UiClickCount::Single));
    assert_eq!(reader.field(MSG_STEP_SIZE_LABEL).and_then(|field| field.source_text.clone()), None);
    assert!(reader.move_to(MSG_STEP_SIZE_LABEL));
    reader.press(Key::Backspace);
    let shown = |label: &str| {
        let field = reader.field(label);
        field.map(|field| (field.value_text.clone(), field.source_text.clone()))
    };
    let from = |value: &str, source: InheritedFrom| Some((value.into(), source.source_text()));
    assert_eq!(shown(MSG_STEP_SIZE_LABEL), from(step_size, InheritedFrom::Set));
    assert_eq!(shown(MSG_TIME_SIGNATURE_LABEL), from(signature, InheritedFrom::Song));
    assert_eq!(shown(MSG_ENTRY_SIZE_LABEL), from(step_size, InheritedFrom::Song));
}
