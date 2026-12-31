// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tour of every part the built-in synth offers, each chosen on a track's Instrument page as a person chooses it,
//! with a stop showing its settings; and pictures of the windows Songs and Global, Help's keys list, the
//! Export dialog and an export's progress, and stops on Arrange while the song plays. The parts are every kind's
//! registry walked (the oscillator types, envelopes, filters, amps, effects, modulators and drum machines), each chosen
//! in the first picker that offers it on a track of a kind: the tests' melodic track, and a track of each kind the
//! drums' `+` offers, added.

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use llamatron_core::editing::word::ClosedSet as _;
use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::global::glass_color::{GlassColor, GLASS_COLOR};
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_session::input::key::Key;
use llamatron_strings::text::labels::{PageName, MSG_AUDIO_TAB, MSG_MIDI_TAB};
use llamatron_synthesis::drums::machines;
use llamatron_synthesis::effects;
use llamatron_synthesis::synth::sound::NOT_A_NAME;
use llamatron_synthesis::synth::{amp, envelopes, filters, modulators, oscillators};
use llamatron_ux::actions::hint;
use llamatron_ux::description::details::{UiFieldControl, UiFieldDescription};
use llamatron_ux::testing::constants::{
    ENGINE_FIELD, KIND_FIELD, PRESET_FIELD, TEST_TRACK, WINDOW_TESTS_FOLDER,
};
use llamatron_ux::testing::{choose_path, UiDescriptionReader};
use llamatron_ux::window::input::{UiChosenAction, UiClickCount, UiUserInput};
use serde_json::Value;

use crate::constants::{DOWN, ENTER, NEXT_GLASS, RIGHT, UNDO, UP};
use crate::dialog_tabs::hold_the_cursors_row_whole;
use crate::tour::UiTour;
use crate::{from_crate, UiDoorStep, UiSubwindowShown};

/// The keys that open Help on its keys list, close what is open and move right, by the web engine's names.
const HELP_KEY: &str = "F1";
const ESCAPE: &str = "Escape";
/// More presses of Right than Arrange has places along its tracks' names.
const PAST_THE_LAST: usize = 40;
/// The pictures' names of the window of the songs, Help's keys list, the Export dialog and a drum voice's presets
/// dropped down, and the stops' names of Arrange while the song plays, the cursor on the scene that plays and off it.
const SONGS_PICTURE: &str = "Songs window";
const KEYS_LIST_PICTURE: &str = "Help keys list";
const EXPORT_PICTURE: &str = "Export dialog";
/// The title of an export's progress, the file exported, and the longest the page may take to follow it to its end.
const PROGRESS: &str = "Export WAV";
const PROGRESS_FILE: &str = "tour_progress.wav";
const LONGEST_EXPORT: Duration = Duration::from_secs(120);
const PRESETS_PICTURE: &str = "Drum voice presets dropdown";
const PLAYING_STOP: &str = "Arrange playing";
const CURSOR_OFF_PLAYING_STOP: &str = "Arrange playing, the cursor on the next scene";
/// The part with more groups of settings than its panel shows at the window's least size, and the end of its stop's name
/// at that size.
const MANY_GROUPS: &str = "Drone";
const LEAST_SIZE_STOP: &str = "least size";

/// One part's stop: the track it is chosen on, by its kind and name, the tab, the label of the field that chooses it and
/// whether that is on the tab's tile, its choice, the choice's place in the field's picker, and whether the field already
/// has it.
#[derive(Clone, Debug)]
struct UiPartStop {
    track: UiKindTrack,
    tab: String,
    field: String,
    is_on_tile: bool,
    choice: String,
    place: usize,
    is_current: bool,
}

/// A track a kind of track's parts are chosen on: the kind's label, the track's name, and whether the drums' `+` adds
/// it.
#[derive(Clone, Debug, PartialEq)]
struct UiKindTrack {
    kind: String,
    name: String,
    is_added: bool,
}

/// A choice field of a tab, which may choose a part: its label, whether it is on the tab's tile, its choices' names and
/// the place of the one it holds.
struct UiPartPicker {
    label: String,
    is_on_tile: bool,
    choices: Vec<String>,
    current: usize,
}

/// The page's choice fields, the first of each label, the tab's before those above the tabs, as a door's click finds it,
/// but the Engine, which the tour of the track's pages walks.
fn choice_fields(reader: &UiDescriptionReader) -> Vec<UiPartPicker> {
    let mut seen = BTreeSet::new();
    let chosen_tab = reader.chosen_tab().and_then(|tab| reader.type_on_tile(tab));
    let type_on_tile = chosen_tab.map(|field| field.target);
    let choice = |field: &UiFieldDescription| {
        let UiFieldControl::Choice { choices: Some(picker) } = &field.control else {
            return None;
        };
        let choices = picker.choices.iter().map(|choice| choice.name.clone()).collect();
        Some(UiPartPicker {
            label: field.label.clone(),
            is_on_tile: type_on_tile == Some(field.target),
            choices,
            current: picker.current,
        })
    };
    reader
        .tab_fields_first()
        .filter(|field| field.label != ENGINE_FIELD && seen.insert(&field.label))
        .filter_map(choice)
        .collect()
}

/// In the window's reader, from the tests' track's name, Right pressed until the cursor stops: on the drums' `+`.
fn reach_the_drums_plus(reader: &mut UiDescriptionReader) {
    assert!(reader.click(TEST_TRACK, UiClickCount::Single), "the tests' track is on Arrange");
    for _ in 0..PAST_THE_LAST {
        let before = reader.cursor();
        reader.press(Key::Right);
        if reader.cursor() == before {
            return;
        }
    }
}

/// The track of each kind the parts are walked on: the tests' melodic track, then a track of each kind the drums' `+`
/// asks for, added, each by the name the window gives it.
fn kind_tracks() -> Vec<UiKindTrack> {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(TEST_TRACK, UiClickCount::Double), "the track's name opens its page");
    let kind = reader.value(KIND_FIELD).unwrap_or_default().to_string();
    let mut tracks = vec![UiKindTrack { kind, name: TEST_TRACK.to_string(), is_added: false }];
    let mut reader = UiDescriptionReader::new();
    reach_the_drums_plus(&mut reader);
    reader.press(Key::Enter);
    let kinds = reader.subwindow_rows();
    reader.press(Key::Escape);
    for kind in kinds {
        reach_the_drums_plus(&mut reader);
        reader.press(Key::Enter);
        assert!(reader.click_subwindow_row(&kind), "the drums' + offers {kind}");
        let name = reader.cursor_name().unwrap_or_default();
        tracks.push(UiKindTrack { kind, name, is_added: true });
    }
    tracks
}

/// The window's reader on a track's Instrument page, the tracks the drums' `+` adds before it added.
fn instrument_of(tracks: &[UiKindTrack], track: &UiKindTrack) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    for added in tracks.iter().filter(|each| each.is_added) {
        reach_the_drums_plus(&mut reader);
        reader.press(Key::Enter);
        reader.click_subwindow_row(&added.kind);
        if added == track {
            break;
        }
    }
    assert!(reader.open_instrument(&track.name), "{}'s Instrument page opens", track.name);
    reader
}

/// Every kind of part's registry, each by the names its picker shows its parts by, the choice that is no part, such
/// as (none), left out.
fn registries() -> Vec<Vec<&'static str>> {
    let offers = [
        oscillators::offered(),
        envelopes::offered(),
        filters::offered(),
        amp::offered(),
        effects::offered(),
        modulators::offered(),
        machines::offered().to_vec(),
    ];
    let parts = |offered: Vec<(&'static str, &'static str)>| {
        let shown = offered.into_iter().map(|(_, shown)| shown);
        shown.filter(|shown| !shown.starts_with(NOT_A_NAME)).collect()
    };
    offers.into_iter().map(parts).collect()
}

/// The registry a field chooses from, by its place among them: the one holding the most of its choices, none where
/// none holds any.
fn registry_of(registries: &[Vec<&'static str>], field: &UiPartPicker) -> Option<usize> {
    let held = |parts: &Vec<&str>| {
        field.choices.iter().filter(|choice| parts.contains(&choice.as_str())).count()
    };
    let counts = registries.iter().map(held).enumerate().filter(|(_, count)| *count > 0);
    counts.max_by_key(|(_, count)| *count).map(|(registry, _)| registry)
}

/// Every kind of part's registry, and the parts already given a stop, by registry and name, so that each is pictured
/// once.
struct UiPartsSeen {
    registries: Vec<Vec<&'static str>>,
    seen: BTreeSet<(usize, String)>,
}

impl UiPartsSeen {
    /// A field's choices that a registry holds and no stop has yet, each a stop on the track's tab.
    fn stops_of(
        &mut self,
        track: &UiKindTrack,
        tab: &str,
        field: &UiPartPicker,
    ) -> Vec<UiPartStop> {
        let Some(registry) = registry_of(&self.registries, field) else {
            return Vec::new();
        };
        let mut stops = Vec::new();
        for (place, choice) in field.choices.iter().enumerate() {
            let is_part = self.registries[registry].contains(&choice.as_str());
            if is_part && self.seen.insert((registry, choice.clone())) {
                stops.push(UiPartStop {
                    track: track.clone(),
                    tab: tab.to_string(),
                    field: field.label.clone(),
                    is_on_tile: field.is_on_tile,
                    choice: choice.clone(),
                    place,
                    is_current: place == field.current,
                });
            }
        }
        stops
    }
}

/// Every part a track of each kind offers on its Instrument page, each once: on each tab, each choice field's choices
/// that a registry holds, each registry's part pictured on the first field that offers it.
fn part_stops() -> Vec<UiPartStop> {
    let tracks = kind_tracks();
    let mut parts = UiPartsSeen { registries: registries(), seen: BTreeSet::new() };
    let mut stops = Vec::new();
    for track in &tracks {
        let mut reader = instrument_of(&tracks, track);
        let tabs: Vec<String> = reader
            .details()
            .iter()
            .flat_map(|page| &page.tabs.labels)
            .map(|tab| tab.title.clone())
            .collect();
        for tab in tabs {
            assert!(reader.click(&tab, UiClickCount::Single), "{tab} shows");
            for field in choice_fields(&reader) {
                stops.extend(parts.stops_of(track, &tab, &field));
            }
        }
    }
    stops
}

/// What no stop pictured: each registry's parts no track's Instrument page offered.
fn parts_not_offered(stops: &[UiPartStop]) -> Vec<&'static str> {
    let pictured: BTreeSet<&str> = stops.iter().map(|stop| stop.choice.as_str()).collect();
    let parts = registries().into_iter().flatten();
    parts.filter(|part| !pictured.contains(part)).collect()
}

/// On the headless page, from the tests' track's name, Right pressed until the cursor stops: on the drums' `+`.
fn reach_the_drums_plus_on_the_page(tour: &mut UiTour) {
    tour.click(TEST_TRACK);
    crate::arrange::press_until_the_cursor_stops(tour, RIGHT);
}

/// A track's page opened on its Instrument page, from Arrange, the track added first where the drums' `+` adds it.
fn open_instrument(tour: &mut UiTour, track: &UiKindTrack) {
    if track.is_added {
        reach_the_drums_plus_on_the_page(tour);
        tour.press(&[ENTER]);
        tour.click(&track.kind);
    }
    tour.open_track_page(&track.name, TrackHalf::Instrument);
}

/// The picker of a stop's field opened by a click on the field, on its tab's tile or on its tab.
fn open_picker(tour: &mut UiTour, stop: &UiPartStop) {
    if stop.is_on_tile {
        tour.click_type_on_tile(&stop.tab);
    } else {
        tour.click(&stop.tab);
        tour.click(&stop.field);
    }
}

/// Each part chosen on its track's Instrument page, a stop named by the part showing its settings, one for each of its
/// tabs where it has several, the choice undone after.
fn every_part_shows_its_settings(tour: &mut UiTour) {
    let stops = part_stops();
    let missing = parts_not_offered(&stops);
    tour.expect(missing.is_empty(), format!("no Instrument page offers {missing:?}"));
    let mut on: Option<&UiKindTrack> = None;
    let furthest = stops.iter().max_by_key(|stop| stop.place).map(|stop| &stop.choice);
    for stop in &stops {
        if on != Some(&stop.track) {
            if on.is_some() {
                let _: Value = tour.ask(&UiDoorStep::Back);
            }
            open_instrument(tour, &stop.track);
            on = Some(&stop.track);
        }
        // The field's click puts the cursor on it and opens its picker; a choice it already has closes the picker
        // by ESC, so that every stop shows the cursor on the field that chose its part.
        open_picker(tour, stop);
        if stop.is_current {
            tour.press(&[ESCAPE]);
        } else {
            tour.click(&stop.choice);
        }
        let name = format!("{} {} {}", stop.track.kind, stop.field, stop.choice);
        let report = tour.stop_named(&name);
        let shown = report.shown;
        tour.expect(shown.text.contains(&stop.choice), format!("{stop:?} shows {shown:?}"));
        every_later_tab_of_a_part_shows_its_settings(tour, &name, &report.part_tabs);
        if furthest == Some(&stop.choice) {
            a_picker_opened_far_down_its_choices_shows_the_cursors_row_whole(tour, stop, &name);
        }
        if stop.choice == MANY_GROUPS {
            every_group_of_a_part_is_reached_in_the_least_window(tour, &name);
        }
        if !stop.is_current {
            tour.press(&[UNDO]);
        }
    }
    let _: Value = tour.ask(&UiDoorStep::Back);
}

/// Each tab of a part after its first, by a click on its name: a stop named by the part.
fn every_later_tab_of_a_part_shows_its_settings(tour: &mut UiTour, part: &str, tabs: &[String]) {
    for tab in tabs.iter().skip(1) {
        tour.click(tab);
        tour.stop_named(part);
    }
}

/// The field's picker opened again, on a choice further down than the rows a picker shows at once: the choice's row
/// shows whole; closed by ESC.
fn a_picker_opened_far_down_its_choices_shows_the_cursors_row_whole(
    tour: &mut UiTour,
    stop: &UiPartStop,
    name: &str,
) {
    open_picker(tour, stop);
    hold_the_cursors_row_whole(tour, &format!("{name}'s picker"));
    tour.press(&[ESCAPE]);
}

/// At the window's least size, where a part has more groups of settings than its panel shows, the arrows and the pickers
/// reach each of its settings; pictured there.
fn every_group_of_a_part_is_reached_in_the_least_window(tour: &mut UiTour, name: &str) {
    tour.at_least_size(|tour| {
        tour.check_fields();
        tour.picture_named(&format!("{name} {LEAST_SIZE_STOP}"));
    });
}

/// From Arrange: pictures of the window of the songs, the Export dialog, each tab of the window Global and Help's keys
/// list, each closed by ESC; and on each glass color, stops on Arrange while the song plays, the cursor on the scene
/// that plays and then on the next, stopped after.
fn the_top_bars_dropdown_and_dialogs_and_arrange_playing_show(tour: &mut UiTour) {
    for (command, name) in [(Command::Songs, SONGS_PICTURE), (Command::Export, EXPORT_PICTURE)] {
        let _: Value = tour.ask(&UiDoorStep::Button { hint: hint(command) });
        tour.picture_named(name);
        tour.press(&[ESCAPE]);
    }
    let _: Value = tour.ask(&UiDoorStep::Button { hint: hint(Command::GlobalSettings) });
    for tab in [MSG_AUDIO_TAB, MSG_MIDI_TAB] {
        tour.click(tab);
        tour.picture_named(&format!("{} {tab}", PageName::GLOBAL));
    }
    tour.press(&[ESCAPE]);
    tour.press(&[HELP_KEY]);
    tour.picture_named(KEYS_LIST_PICTURE);
    tour.press(&[ESCAPE]);
    let _: Value = tour.ask(&UiDoorStep::Button { hint: hint(Command::Play) });
    for glass in GlassColor::ALL {
        let is_first = *glass == GLASS_COLOR.default_value();
        let on_glass = if is_first { String::new() } else { format!(" on {glass:?}") };
        tour.stop_named(&format!("{PLAYING_STOP}{on_glass}"));
        tour.press(&[DOWN]);
        tour.stop_named(&format!("{CURSOR_OFF_PLAYING_STOP}{on_glass}"));
        tour.press(&[UP, NEXT_GLASS]);
    }
    let _: Value = tour.ask(&UiDoorStep::Button { hint: hint(Command::Stop) });
}

/// An export under way shows its progress in a dialog, whole in its place and pictured, which the page follows with no
/// key pressed until the export ends and the dialog closes.
fn an_exports_progress_is_followed_to_its_end(tour: &mut UiTour) {
    let folder = from_crate("..").join(WINDOW_TESTS_FOLDER);
    std::fs::create_dir_all(&folder).expect("the export's folder is made");
    let file = folder.join(PROGRESS_FILE);
    // An earlier run of the tour may have left it.
    let _ = std::fs::remove_file(&file);
    tour.door_window(move |window| {
        window.perform(UiUserInput::Action(UiChosenAction { action: ExportKind::Wav.command() }));
        choose_path(window, &file);
    });
    // The page describes the window again after a key, as it does after a file is chosen.
    tour.press(&[DOWN]);
    let shown: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
    let is_whole = shown
        .as_ref()
        .is_some_and(|shown| shown.title == PROGRESS && shown.is_in_place && shown.cut.is_empty());
    tour.expect(is_whole, format!("an export's progress is not whole in its place: {shown:?}"));
    tour.picture_named(PROGRESS);
    let began = Instant::now();
    let mut is_open = true;
    while is_open && began.elapsed() < LONGEST_EXPORT {
        is_open = tour.ask::<Option<UiSubwindowShown>>(&UiDoorStep::Subwindow).is_some();
    }
    tour.expect(!is_open, "an export's progress does not close as it ends");
}

/// On a drum voice's track, added: its presets dropped down under their headings, pictured, and closed by ESC;
/// the track taken away again.
fn a_drum_voices_presets_drop_down_under_headings(tour: &mut UiTour) {
    let kinds = kind_tracks();
    let track = kinds.iter().find(|track| track.kind == TrackType::Drum.label());
    open_instrument(tour, track.expect("the drums' + offers a drum voice"));
    tour.click(PRESET_FIELD);
    tour.picture_named(PRESETS_PICTURE);
    tour.press(&[ESCAPE]);
    let _: Value = tour.ask(&UiDoorStep::Back);
    tour.press(&[UNDO]);
}

/// The whole tour of parts, dropdowns and dialogs.
pub(crate) fn every_part_and_dialog_shows_at_a_stop_of_its_own(tour: &mut UiTour) {
    the_top_bars_dropdown_and_dialogs_and_arrange_playing_show(tour);
    an_exports_progress_is_followed_to_its_end(tour);
    a_drum_voices_presets_drop_down_under_headings(tour);
    every_part_shows_its_settings(tour);
}
