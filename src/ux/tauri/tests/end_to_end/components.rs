// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tour of every part the built-in synth offers, each chosen on a track's Instrument page as a person chooses it,
//! with a stop showing its settings; and pictures of the songs dropped down, Help's keys list and the Export dialog,
//! and a stop on Arrange while the song plays. The parts are every kind's registry walked (the oscillator types,
//! envelopes, filters, amps, effects, modulators and drum machines), each chosen in the first picker that offers it on
//! a track of a kind: the tests' melodic track, and a track of each kind the drums' `+` offers, added.

use std::collections::BTreeSet;

use llamatron_model::commands::command::Command;
use llamatron_model::constants::tabs;
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_session::input::key::Key;
use llamatron_synthesis::drums::machines;
use llamatron_synthesis::effects;
use llamatron_synthesis::synth::sound::NOT_A_NAME;
use llamatron_synthesis::synth::{amp, envelopes, filters, modulators, oscillators};
use llamatron_ux::actions::hint;
use llamatron_ux::description::details::{
    UiDetailsDescription, UiFieldControl, UiFieldDescription,
};
use llamatron_ux::testing::constants::{ENGINE_FIELD, KIND_FIELD, PRESET_FIELD, TEST_TRACK};
use llamatron_ux::testing::UiDescriptionReader;
use llamatron_ux::window::input::UiClickCount;
use serde_json::Value;

use crate::constants::{DOWN, ENTER, RIGHT, UNDO};
use crate::dialog_tabs::hold_the_cursors_row_whole;
use crate::lists::UiCursorWords;
use crate::tour::UiTour;
use crate::{UiDoorStep, UiMarkScroll, UiScrolledPlace};

/// The keys that open Help on its keys list, close what is open and move right, by the web engine's names.
const HELP_KEY: &str = "F1";
const ESCAPE: &str = "Escape";
/// More presses of Right than Arrange has places along its tracks' names.
const PAST_THE_LAST: usize = 40;
/// The pictures' names of the songs dropped down, Help's keys list, the Export dialog and a drum voice's presets
/// dropped down, and the stop's name of Arrange while the song plays.
const SONGS_PICTURE: &str = "Songs dropdown";
const KEYS_LIST_PICTURE: &str = "Help keys list";
const EXPORT_PICTURE: &str = "Export dialog";
const PRESETS_PICTURE: &str = "Drum voice presets dropdown";
const PLAYING_STOP: &str = "Arrange playing";
/// The part whose tab stands its columns in two rows, taller than the glass at the window's least size; the last field
/// of its first row's first column and of its second row's; more presses of Down than its tab has fields; and the end
/// of its stop's name at that size.
const TWO_ROWS_PART: &str = "Drone";
const FIRST_ROWS_FOOT: &str = "Rasp";
const SECOND_ROWS_FOOT: &str = "Sub octave";
const MOST_DOWNS: usize = 30;
const LEAST_SIZE_STOP: &str = "least size";

/// One part's stop: the track it is chosen on, by its kind and name, the tab, the label of the field that chooses it,
/// its choice, and whether the field already holds it and whether it is the last its picker offers.
#[derive(Clone, Debug)]
struct UiPartStop {
    track: UiKindTrack,
    tab: String,
    field: String,
    choice: String,
    is_current: bool,
    is_last: bool,
}

/// A track a kind of track's parts are chosen on: the kind's label, the track's name, and whether the drums' `+` adds
/// it.
#[derive(Clone, Debug, PartialEq)]
struct UiKindTrack {
    kind: String,
    name: String,
    is_added: bool,
}

/// A choice field of a tab, which may choose a part: its label, its choices' names and the place of the one it holds.
struct UiPartPicker {
    label: String,
    choices: Vec<String>,
    current: usize,
}

/// The tab's choice fields, the first of each label, as a door's click finds it, but the Engine, which the tour of the
/// track's pages walks.
fn choice_fields(reader: &UiDescriptionReader) -> Vec<UiPartPicker> {
    let mut seen = BTreeSet::new();
    let fields = reader.details().into_iter().flat_map(UiDetailsDescription::fields);
    let fields = fields.filter(|field| field.label != ENGINE_FIELD && seen.insert(&field.label));
    let choice = |field: &UiFieldDescription| {
        let UiFieldControl::Choice { choices: Some(picker) } = &field.control else {
            return None;
        };
        let choices = picker.choices.iter().map(|choice| choice.name.clone()).collect();
        Some(UiPartPicker { label: field.label.clone(), choices, current: picker.current })
    };
    fields.filter_map(choice).collect()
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
                    choice: choice.clone(),
                    is_current: place == field.current,
                    is_last: place + 1 == field.choices.len(),
                });
            }
        }
        stops
    }
}

/// Every part a track of each kind offers on its Instrument page, each once: on each tab, each choice field's choices
/// that a registry holds, each registry's part pictured on the first field that offers it. The Presets tab's
/// choices choose no part until Apply, so it is passed over.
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
            .filter(|title| *title != tabs::PRESETS.label())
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

/// Each part chosen on its track's Instrument page, a stop named by the part showing its settings, the choice undone
/// after.
fn every_part_shows_its_settings(tour: &mut UiTour) {
    let stops = part_stops();
    let missing = parts_not_offered(&stops);
    tour.expect(missing.is_empty(), format!("no Instrument page offers {missing:?}"));
    let mut on: Option<&UiKindTrack> = None;
    for stop in &stops {
        if on != Some(&stop.track) {
            if on.is_some() {
                let _: Value = tour.ask(&UiDoorStep::Back);
            }
            open_instrument(tour, &stop.track);
            on = Some(&stop.track);
        }
        tour.click(&stop.tab);
        // The field's click puts the cursor on it and opens its picker; a choice it already holds closes the picker
        // by ESC, so that every stop shows the cursor on the field that chose its part.
        tour.click(&stop.field);
        if stop.is_current {
            tour.press(&[ESCAPE]);
        } else {
            tour.click(&stop.choice);
        }
        let name = format!("{} {} {}", stop.track.kind, stop.field, stop.choice);
        let shown = tour.stop_named(&name).shown;
        tour.expect(shown.text.contains(&stop.choice), format!("{stop:?} shows {shown:?}"));
        if stop.is_last {
            a_picker_opened_on_its_last_choice_shows_its_row_whole(tour, &stop.field, &name);
        }
        if stop.choice == TWO_ROWS_PART {
            a_tab_taller_than_its_glass_scrolls_by_its_mark_the_cursor_in_view(tour, &name);
        }
        if !stop.is_current {
            tour.press(&[UNDO]);
        }
    }
    let _: Value = tour.ask(&UiDoorStep::Back);
}

/// The field's picker opened again, on the last of its choices: the choice's row shows whole, past the rows a picker
/// shows at once too; closed by ESC.
fn a_picker_opened_on_its_last_choice_shows_its_row_whole(
    tour: &mut UiTour,
    field: &str,
    name: &str,
) {
    tour.click(field);
    hold_the_cursors_row_whole(tour, &format!("{name}'s picker"));
    tour.press(&[ESCAPE]);
}

/// At the window's least size, a tab taller than its glass shows the tab box's scroll mark, whose block dragged scrolls
/// it; Down to the tab's foot keeps the cursor in view, pictured there.
fn a_tab_taller_than_its_glass_scrolls_by_its_mark_the_cursor_in_view(
    tour: &mut UiTour,
    name: &str,
) {
    tour.at_least_size(|tour| {
        tour.click(FIRST_ROWS_FOOT);
        let down = UiDoorStep::ScrollMark { place: UiScrolledPlace::TabBox, across: false };
        let scrolled: UiMarkScroll = tour.ask(&down);
        let is_shown = scrolled.overflows && scrolled.is_right();
        tour.expect(is_shown, format!("{name}'s tab box's scroll mark: {scrolled:?}"));
        for _ in 0..MOST_DOWNS {
            tour.press(&[DOWN]);
            let cursor: UiCursorWords = tour.ask(&UiDoorStep::Cursor);
            tour.expect(cursor.is_in_view, format!("{name}'s cursor out of view: {cursor:?}"));
            if cursor.text.as_deref().is_some_and(|text| text.contains(SECOND_ROWS_FOOT)) {
                return tour.picture_named(&format!("{name} {LEAST_SIZE_STOP}"));
            }
        }
        tour.fault(format!("Down from {FIRST_ROWS_FOOT} never reaches {SECOND_ROWS_FOOT}"));
    });
}

/// From Arrange: pictures of the songs dropped down, Help's keys list and the Export dialog, each closed by ESC; and
/// a stop on Arrange while the song plays, stopped after.
fn the_top_bars_dropdown_and_dialogs_and_arrange_playing_show(tour: &mut UiTour) {
    for (command, name) in [(Command::Songs, SONGS_PICTURE), (Command::Export, EXPORT_PICTURE)] {
        let _: Value = tour.ask(&UiDoorStep::Button { hint: hint(command) });
        tour.picture_named(name);
        tour.press(&[ESCAPE]);
    }
    tour.press(&[HELP_KEY]);
    tour.picture_named(KEYS_LIST_PICTURE);
    tour.press(&[ESCAPE]);
    let _: Value = tour.ask(&UiDoorStep::Button { hint: hint(Command::Play) });
    tour.stop_named(PLAYING_STOP);
    let _: Value = tour.ask(&UiDoorStep::Button { hint: hint(Command::Stop) });
}

/// On a drum voice's track, added: its presets dropped down under their headings, pictured, and closed by ESC;
/// the track taken away again.
fn a_drum_voices_presets_drop_down_under_headings(tour: &mut UiTour) {
    let kinds = kind_tracks();
    let track = kinds.iter().find(|track| track.kind == TrackType::Drum.label());
    open_instrument(tour, track.expect("the drums' + offers a drum voice"));
    tour.click(&tabs::PRESETS.label());
    tour.click(PRESET_FIELD);
    tour.picture_named(PRESETS_PICTURE);
    tour.press(&[ESCAPE]);
    let _: Value = tour.ask(&UiDoorStep::Back);
    tour.press(&[UNDO]);
}

/// The whole tour of parts, dropdowns and dialogs.
pub(crate) fn every_part_and_dialog_shows_at_a_stop_of_its_own(tour: &mut UiTour) {
    the_top_bars_dropdown_and_dialogs_and_arrange_playing_show(tour);
    a_drum_voices_presets_drop_down_under_headings(tour);
    every_part_shows_its_settings(tour);
}
