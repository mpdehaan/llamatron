// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tests of the window, a file for each subject; and here those of the window as a whole: what it sends to its page,
//! its bars, its dialogs, the sidebar's list, the keys that go from one region to another, its launch and its lights.

mod adding;
mod adding_groups;
mod arrange_deleting;
mod artwork;
mod audio_inputs;
mod audio_outputs;
mod button_keys;
pub(super) mod cases;
mod clear_key;
mod clip_pictures;
mod context_bar;
mod damaged_midi;
mod deleting;
mod described_lists;
mod dialog_keys;
mod drawing_scroll;
mod dropped_routes;
mod drum_pan;
mod effect_slots;
mod every_control;
mod every_drag;
mod export_progress;
mod exporting;
pub(super) mod fluidsynth_full;
mod fracture;
mod global_window;
mod guitar_presets;
mod guitar_tab;
mod guitar_tunings;
mod home;
mod import_midi;
mod instrument_page;
mod kit_scrolling;
mod large_song;
mod launches;
mod legend;
mod legend_rooms;
mod listening;
mod live_edits;
mod looping;
mod lost_outputs;
mod midi_devices;
mod mixer_pages;
mod modulator_panel;
mod on_a_clock;
mod output_spectrum;
mod page_walk;
mod page_work;
mod pages;
mod panel_tabs;
mod part_pictures;
mod part_resets;
mod part_tiles;
mod part_types;
mod picker_search;
mod play_buttons;
mod playing_style;
#[cfg(target_os = "macos")]
mod plugin_effects;
#[cfg(target_os = "macos")]
mod plugin_loads;
#[cfg(target_os = "macos")]
mod plugin_players;
#[cfg(target_os = "macos")]
mod plugin_tracks;
mod presets;
mod program_keys;
mod ramp_lengths;
mod rename_titles;
mod replacing_files;
pub(super) mod roll_and_sound;
mod roll_view;
mod saved_set;
mod saving_as;
mod scene_countdown;
mod scene_names;
mod set_page;
mod sidebar_groups;
mod sidebar_listening;
mod silenced_output;
mod silent_tracks;
mod single_tab;
mod sound_picker;
mod sounding_parts;
mod tab_keys;
mod tab_switches;
mod tile_types;
mod top_bar_play;
mod typed_texts;
mod typed_texts_exported;
mod undoing_choices;

use core::time::Duration;
use std::path::Path;

use llamatron_document::testing::fixtures;
use llamatron_document::Document;
use llamatron_engine::realizer::SongRealizer;
use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_model::commands::availability::Availability;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_playback::sound_spec::sound_seed;
use llamatron_session::input::key::Key;
use llamatron_strings::errors::{
    ERR_ADD_INSTRUMENT_FIRST, ERR_CANT_PLAY_TITLE, ERR_NO_INSTRUMENTS_TITLE,
};
use llamatron_strings::labels::{PageName, MSG_NAME_LABEL, MSG_NEW_SET_BUTTON};
use llamatron_strings::text::window::{
    ActionTitle, MSG_ADD_SONG_BUTTON, MSG_WINDOW_HELP_ABOUT, MSG_WINDOW_HELP_KEYS,
};

use self::adding::add_song;
use self::context_bar::{on_clip, on_clips_pattern, on_track};
use super::*;
use crate::lights::UiLightState;
use crate::testing::constants::{
    ADD_KEY, NEW_SONG, TEST_SCENE, TEST_SET, TEST_TRACK, UNDO_KEY, WINDOW_TESTS_FOLDER, WIZARD_SET,
};
use crate::testing::{
    item_names, key_stroke, subwindow_marks, subwindow_tabs, test_window, window_on,
    UiDescriptionReader,
};
use crate::window::input::UiChosenAction;

/// The keys this file presses, each by what it does here.
const OPEN_KEY: Key = Key::Control('o');
const PREVIOUS_LIST_KEY: Key = Key::Character('[');
const NEXT_LIST_KEY: Key = Key::Character(']');
const MUTE_KEY: Key = Key::Character('m');
const SOLO_KEY: Key = Key::Character('s');
const LISTEN_KEY: Key = Key::Character('l');
/// The list whose rows, under no heading, the tests go along.
const BROWSED_LIST: &str = PageName::DRAWS;

/// What the line over the page says of the page of a row of the list that the tests go along.
fn browsed_page(name: &str) -> Option<(&str, &str)> {
    Some((PageName::DRAW, name))
}

/// A key as the web engine sends it.
pub(super) fn key(key: Key) -> UiUserInput {
    UiUserInput::Key(key_stroke(key))
}

/// Arrange's upper-left cell is its first place, and names the current song, whose page it opens: the one a set opens
/// on, the one added from the window of the songs, and after Undo the first again.
#[test]
fn arranges_upper_left_cell_is_its_first_place_and_names_the_current_song() {
    let mut reader = UiDescriptionReader::new();
    let corner = |reader: &UiDescriptionReader| {
        let Some(UiPageDescription::Arrange(arrange)) = reader.page() else {
            panic!("the window shows Arrange");
        };
        let first = arrange.places().first().map(|(_, place)| place.clone());
        assert_eq!(first, Some(reader.corner()), "the upper-left cell is the first place");
        arrange.song_name.clone()
    };
    let first = corner(&reader);
    assert_eq!(first, reader.song_name());
    reader.click_place(&reader.corner(), UiClickCount::Double);
    assert_eq!(reader.value(MSG_NAME_LABEL), first);
    add_song(&mut reader, NEW_SONG);
    reader.press(ARRANGE_KEY);
    assert_eq!(corner(&reader), NEW_SONG, "the cell names the song made current");
    reader.press(UNDO_KEY);
    assert_eq!(corner(&reader), first);
}

#[test]
fn the_first_description_holds_every_region_and_an_unchanged_one_is_left_out_of_the_next() {
    let mut window = test_window();
    let first = window.description();
    assert!(first.top_bar.is_some() && first.sidebar.is_some() && first.page.is_some());
    assert!(first.subwindow.is_some() && first.status.is_some());
    let again = window.description();
    assert!(again.top_bar.is_none() && again.sidebar.is_none() && again.page.is_none());
    assert!(again.subwindow.is_none() && again.status.is_none());
}

#[test]
fn an_arrow_on_the_page_sends_only_the_cursor_where_it_now_stands_and_never_the_sidebar() {
    let mut window = test_window();
    window.description();
    window.perform(key(Key::Down));
    let after = window.description();
    let moved = after.page_cursor.expect("the cursor moved");
    assert_eq!(moved.target, window.describe_page().cursor());
    assert!(after.page.is_none(), "nothing on the page but its cursor changed");
    assert!(after.sidebar.is_none() && after.top_bar.is_none());
}

#[test]
fn a_page_opened_is_sent_whole_with_its_cursor_and_never_the_cursor_alone() {
    let mut window = test_window();
    window.description();
    window.perform(key(Key::Enter));
    let after = window.description();
    let page = after.page.expect("another page shows");
    assert_eq!(page.cursor(), window.describe_page().cursor());
    assert!(after.page_cursor.is_none());
}

#[test]
fn an_arrow_in_the_sidebars_list_sends_only_its_cursors_and_foot_where_they_now_stand() {
    let mut window = test_window();
    window.perform(choose(SidebarMode::Patterns.command()));
    window.perform(UiUserInput::Region(UiRegionClick { region: KeyRegion::List }));
    window.perform(key(Key::Down));
    window.description();
    window.perform(key(Key::Down));
    let after = window.description();
    let moved = after.sidebar_cursor.expect("the sidebar's cursor moved");
    assert_eq!(moved, window.sidebar_cursor(&window.sidebar()));
    assert!(moved.cursor.is_some(), "the list's cursor is on a row");
    assert!(after.sidebar.is_none(), "nothing of the sidebar but its cursors changed");
}

#[test]
fn a_sidebar_mode_chosen_is_sent_whole_with_its_cursors_and_never_the_cursors_alone() {
    let mut window = test_window();
    window.perform(UiUserInput::Region(UiRegionClick { region: KeyRegion::List }));
    window.description();
    window.perform(key(MODE_KEYS[1]));
    let after = window.description();
    let sidebar = after.sidebar.expect("another mode's list shows");
    let mut described = UiSidebarDescription::clone(&window.sidebar());
    described.set_cursor_part(window.sidebar_cursor(&described));
    assert_eq!(sidebar, described);
    assert!(after.sidebar_cursor.is_none());
}

#[test]
fn each_description_has_a_higher_revision_than_the_last() {
    let mut window = test_window();
    let first = window.description().revision;
    window.perform(key(Key::Enter));
    let second = window.description().revision;
    assert!(second > first);
}

#[test]
fn enter_on_a_tracks_header_puts_its_page_on_the_trail_and_escape_takes_it_off() {
    let mut reader = UiDescriptionReader::new();
    reader.click_track(TEST_TRACK, UiClickCount::Single);
    reader.press(Key::Enter);
    assert_eq!(reader.shown_place(), Some((PageName::TRACK, TEST_TRACK)));
    reader.press(Key::Escape);
    assert!(reader.is_on_arrange());
}

#[test]
fn escape_closes_one_page_and_back_to_arrange_every_page_over_arrange() {
    let mut reader = on_clip();
    reader.click_context(PageName::TRACK);
    reader.click_context(PageName::SCENE);
    reader.press(Key::Escape);
    assert_eq!(reader.shown_place(), Some((PageName::TRACK, TEST_TRACK)));
    reader.click_titled(KeyRegion::ContextBar, ActionTitle::BACK_TO_ARRANGE);
    assert!(reader.is_on_arrange());
}

/// A button pressed, or a menu item chosen.
pub(super) fn choose(action: Command) -> UiUserInput {
    UiUserInput::Action(UiChosenAction { action })
}

/// Up from the page's top goes on through the line to the top bar, Left and Right move along it, Down goes back by the
/// same way, Up again to the button left, and ENTER presses it.
#[test]
fn the_keys_go_up_to_the_top_bar_and_along_it_and_enter_presses() {
    let mut reader = UiDescriptionReader::new();
    assert!(press_until(&mut reader, Key::Up, KeyRegion::TopBar), "Up from the page's top");
    let first = Some(MSG_NEW_SET_BUTTON);
    assert_eq!(reader.button_under_cursor(), first, "the bar's first button first");
    let after_first = [
        ActionTitle::OPEN,
        PageName::SAVE,
        PageName::GLOBAL,
        ActionTitle::IMPORT_MIDI,
        PageName::EXPORT,
        ActionTitle::SONG_SETTINGS,
        PageName::SONGS,
    ];
    for title in after_first {
        reader.press(Key::Right);
        assert_eq!(reader.button_under_cursor(), Some(title));
    }
    reader.press(Key::Down);
    assert_eq!(reader.button_under_cursor(), None);
    assert_eq!(reader.keys_region(), KeyRegion::ContextBar, "Down to the line");
    reader.press(Key::Down);
    assert_eq!(reader.keys_region(), KeyRegion::Page, "and to the page");
    for _ in [KeyRegion::ContextBar, KeyRegion::TopBar] {
        reader.press(Key::Up);
    }
    let on = reader.button_under_cursor();
    assert_eq!(on, Some(PageName::SONGS), "Up returns to where the keys left");
    reader.press(Key::Enter);
    let opened = reader.subwindow_title();
    assert_eq!(opened, Some(PageName::SONGS), "ENTER opens the window of the songs");
}

/// Whether the top bar shows the box's look switched off.
fn is_off(reader: &UiDescriptionReader) -> bool {
    reader.top_bar().is_some_and(|bar| bar.is_off)
}

/// The tests' set with a scene added by the `+` under its scenes, a change that is not saved.
fn with_unsaved_scene() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    let before = reader.saved_set();
    reader.click_place(&reader.add_scene_place(), UiClickCount::Single);
    assert_ne!(reader.saved_set(), before, "the set has unsaved changes");
    reader
}

/// The power button is only a cosmetic simulation (3402 A): on a set with unsaved changes it asks nothing and only
/// switches the box's look off, the page playing its shutdown.
#[test]
fn the_power_button_with_unsaved_changes_asks_nothing_and_switches_the_box_off() {
    let mut reader = with_unsaved_scene();
    let asked = reader.click_titled(KeyRegion::TopBar, ActionTitle::POWER);
    assert_eq!(asked, Vec::new(), "the power button asks nothing");
    assert!(!reader.is_subwindow_open(), "no question about saving opens");
    assert!(is_off(&reader), "the box switches off");
}

/// While the box is off, no key, click or other input the window gets switches it back on or changes anything: it
/// comes back only by the power button chosen again, which the page chooses on a person's key or click.
#[test]
fn the_box_stays_off_under_every_input_but_the_power_button() {
    let mut reader = UiDescriptionReader::new();
    reader.click_track(TEST_TRACK, UiClickCount::Single);
    reader.click_titled(KeyRegion::TopBar, ActionTitle::POWER);
    let place = reader.page().cloned();
    let (lines, columns) = (40, 100);
    let room = UiGlassRoom { lines, columns };
    let inputs = [key(Key::Space), key(Key::Enter), choose(Command::Quit), UiUserInput::Room(room)];
    for input in inputs {
        assert_eq!(reader.send(input.clone()), Vec::new(), "{input:?} asks nothing");
        assert!(is_off(&reader), "{input:?} switches the box back on");
    }
    reader.click_place(&reader.corner(), UiClickCount::Single);
    assert!(is_off(&reader), "a click switches the box back on");
    assert_eq!(reader.page().cloned(), place, "nothing changes while it is off");
}

/// The power button chosen while the box is off, as the page chooses it on a person's key or click, switches the box
/// back on with nothing lost: the window as it was, the set unchanged and still unsaved.
#[test]
fn a_key_or_a_click_brings_the_box_back_with_the_set_unchanged_and_still_unsaved() {
    let mut reader = with_unsaved_scene();
    reader.click_track(TEST_TRACK, UiClickCount::Single);
    let place = reader.page().cloned();
    let set = reader.saved_set();
    reader.click_titled(KeyRegion::TopBar, ActionTitle::POWER);
    let asked = reader.click_titled(KeyRegion::TopBar, ActionTitle::POWER);
    assert_eq!(asked, Vec::new(), "the box comes back asking nothing");
    assert!(!is_off(&reader), "the box is back on");
    assert_eq!(reader.page().cloned(), place, "the window is as it was");
    assert_eq!(reader.saved_set(), set, "the set is unchanged");
    reader.send(UiUserInput::Closing);
    assert!(reader.is_subwindow_open(), "closing asks about the set still unsaved");
}

/// The window's close button while the box is off closes as it always does, the box switched back on so that the
/// question about unsaved changes is seen.
#[test]
fn the_close_button_while_the_box_is_off_switches_it_on_and_asks_about_unsaved_changes() {
    let mut reader = with_unsaved_scene();
    reader.click_titled(KeyRegion::TopBar, ActionTitle::POWER);
    assert_eq!(reader.send(UiUserInput::Closing), Vec::new(), "unsaved changes ask first");
    assert!(!is_off(&reader), "the box is on to show the question");
    assert!(reader.is_subwindow_open(), "the question about unsaved changes opens");
}

#[test]
fn the_songs_button_opens_the_songs_by_name_over_the_button_that_adds_one() {
    let mut reader = UiDescriptionReader::new();
    let first = reader.song_name().to_string();
    reader.click_titled(KeyRegion::TopBar, PageName::SONGS);
    assert_eq!(reader.subwindow_rows(), [first.as_str()], "the set has one song");
    reader.click_dialog_button(MSG_ADD_SONG_BUTTON);
    reader.press(Key::Enter);
    assert!(!reader.is_subwindow_open(), "the window of the songs closes on the new song");
    let added = reader.song_name().to_string();
    assert_ne!(added, first, "the song added is current");
    let mut names = [first, added];
    names.sort_by_key(|name| name.to_lowercase());
    reader.click_titled(KeyRegion::TopBar, PageName::SONGS);
    assert_eq!(reader.subwindow_rows(), names, "the button asks a song's name, OK adding it");
}

#[test]
fn export_opens_a_dialog_of_the_export_menus_choices_whose_ok_space_or_enter_asks_for_its_file() {
    let mut reader = UiDescriptionReader::new();
    reader.click_titled(KeyRegion::TopBar, PageName::EXPORT);
    assert_eq!(reader.subwindow_rows(), ExportKind::ALL.map(ExportKind::label));
    let chosen = reader.subwindow().and_then(|open| subwindow_marks(open).1);
    assert_eq!(chosen, None, "no export is marked chosen: only the cursor marks one");
    assert_eq!(reader.dialog_titles(), [ActionTitle::OK, ActionTitle::CANCEL]);
    reader.click_dialog_button(ActionTitle::CANCEL);
    assert!(!reader.is_subwindow_open(), "Cancel closes the dialog");
    for (ok, export) in [Key::Enter, Key::Space].into_iter().zip(ExportKind::ALL) {
        reader.click_titled(KeyRegion::TopBar, PageName::EXPORT);
        reader.move_to_subwindow_row(export.label());
        reader.press(ok);
        assert_eq!(reader.subwindow_title(), Some(export.job().title), "{ok:?} chooses");
        reader.press(Key::Escape);
    }
}

/// Play lights the top bar's Play and Stop puts it out; Stop is lit while nothing plays, never grayed out.
#[test]
fn play_lights_the_top_bars_play_and_stop_puts_it_out() {
    let mut reader = UiDescriptionReader::new();
    let state = |reader: &UiDescriptionReader, title| {
        reader.titled_button(KeyRegion::TopBar, title).availability
    };
    assert_eq!(state(&reader, ActionTitle::PLAY), Availability::Enabled);
    assert_eq!(state(&reader, ActionTitle::STOP), Availability::Enabled);
    reader.click_titled(KeyRegion::TopBar, ActionTitle::PLAY);
    assert_eq!(state(&reader, ActionTitle::PLAY), Availability::Active);
    reader.click_titled(KeyRegion::TopBar, ActionTitle::STOP);
    assert_eq!(state(&reader, ActionTitle::PLAY), Availability::Enabled);
}

/// Each Play draws a fresh seed, which the song's draws and its built-in synths' sound both take, so that Play, Stop
/// and Play again sound apart: the second play's seed is another, and the sound is given each play's own.
#[test]
fn each_play_draws_a_fresh_seed_that_its_draws_and_its_sound_take() {
    let mut reader = UiDescriptionReader::new();
    let mut play_and_stop = || {
        reader.click_titled(KeyRegion::TopBar, ActionTitle::PLAY);
        let transport = reader.window().session.playback.transport();
        let seeds = (transport.play_seed(), transport.sound_play_seed());
        reader.click_titled(KeyRegion::TopBar, ActionTitle::STOP);
        seeds
    };
    let (first, first_sound) = play_and_stop();
    let (second, second_sound) = play_and_stop();
    let first = first.expect("the first play's seed");
    let second = second.expect("the second play's seed");
    assert_ne!(first, second, "the second play draws another seed");
    assert_eq!(first_sound, Some(sound_seed(first)), "the first play's sound takes its seed");
    assert_eq!(second_sound, Some(sound_seed(second)), "the second play's sound takes its seed");
}

/// A launch that plays the song does so at the window's first tick, and one whose seconds are up asks the engine to
/// quit.
#[test]
fn a_launch_plays_the_song_at_the_first_tick_and_quits_once_its_seconds_are_up() {
    let mut window = test_window();
    let playing = LaunchOptions { autoplay: true, ..LaunchOptions::default() };
    window.begin_launch(playing).expect("the test set's song ends");
    assert_eq!(window.tick(), Vec::new(), "the launch goes on");
    assert!(window.is_playing(), "the song plays");
    let no_seconds = LaunchOptions { max_seconds: Some(0.0), ..LaunchOptions::default() };
    window.begin_launch(no_seconds).expect("the test set's song ends");
    assert_eq!(window.tick(), vec![UiEngineRequest::Quit]);
}

/// Whether the window's first description plays the boot, after the launch is begun.
fn is_boot_played(launch: LaunchOptions) -> bool {
    let mut window = test_window();
    window.begin_launch(launch).expect("the test set's song ends");
    window.description().boot.expect("the first description gives the boot").is_played
}

/// A recording opens on the window itself, without the boot, so that its take shows only the song.
#[test]
fn a_recording_opens_without_the_boot() {
    let recording = LaunchOptions { for_recording: true, ..LaunchOptions::default() };
    assert!(!is_boot_played(recording));
}

/// Any launch but a recording opens with the boot, as the window always does.
#[test]
fn a_launch_that_is_not_a_recording_opens_with_the_boot() {
    assert!(is_boot_played(LaunchOptions::default()));
    assert!(is_boot_played(LaunchOptions { autoplay: true, ..LaunchOptions::default() }));
}

/// A recording's song plays only once the recording is cued, and then after its lead-in.
#[test]
fn a_recording_plays_only_once_cued() {
    let mut window = crate::testing::recording_window();
    assert!(window.is_launch_waiting_for_cue());
    assert_eq!(window.tick(), Vec::new());
    assert!(!window.is_playing(), "nothing plays before the cue");
    window.cue_launch();
    assert!(!window.is_launch_waiting_for_cue(), "the lead-in has begun");
}

/// Whether something plays, as the page's lights show it.
fn is_playing(reader: &UiDescriptionReader) -> bool {
    reader.lights().is_moving
}

#[test]
fn space_plays_on_arrange_and_stops_while_something_plays() {
    let mut reader = UiDescriptionReader::new();
    reader.press(Key::Space);
    assert!(is_playing(&reader));
    reader.press(Key::Space);
    assert!(!is_playing(&reader));
}

/// While the song plays, Space away from Arrange and a scene's page does not stop it (2568 A); Space on Arrange does.
#[test]
fn space_on_a_tracks_page_leaves_the_song_playing() {
    let mut reader = UiDescriptionReader::new();
    reader.press(Key::Space);
    assert!(is_playing(&reader));
    reader.click_track(TEST_TRACK, UiClickCount::Double);
    reader.press(Key::Space);
    assert!(is_playing(&reader), "Space on a track's page leaves the song playing");
    reader.click_titled(KeyRegion::ContextBar, ActionTitle::BACK_TO_ARRANGE);
    reader.press(Key::Space);
    assert!(!is_playing(&reader), "Space on Arrange stops it");
}

#[test]
fn f1_opens_the_keys_list_and_escape_closes_it_before_the_page_under_it() {
    let mut reader = on_track();
    reader.press(Key::F1);
    assert!(reader.is_subwindow_open());
    reader.press(Key::Escape);
    assert!(!reader.is_subwindow_open());
    assert_eq!(reader.shown_place(), Some((PageName::TRACK, TEST_TRACK)));
    reader.press(Key::Escape);
    assert!(reader.is_on_arrange());
}

fn press_f1(reader: &mut UiDescriptionReader) {
    reader.press(Key::F1);
}

fn press_escape(reader: &mut UiDescriptionReader) {
    reader.press(Key::Escape);
}

/// A way to close a dialog, by its words.
type UiDialogCloser = (&'static str, fn(&mut UiDescriptionReader));

/// The keys list opened from any area, by F1 or its square, closes by ESC, by F1 again, by its square again and by a
/// click on the glass around it, leaving the page under it.
#[test]
fn the_keys_list_closes_every_way_from_every_area() {
    let click_square: fn(&mut UiDescriptionReader) = |reader| reader.click_help_square();
    let closers: &[UiDialogCloser] = &[
        ("ESC", press_escape),
        ("F1", press_f1),
        ("the square", click_square),
        ("a click around it", |reader| reader.click_around_dialog()),
    ];
    let regions = [KeyRegion::Page, KeyRegion::TopBar, KeyRegion::List, KeyRegion::ContextBar];
    for region in regions {
        let openers = [press_f1, click_square].into_iter().cycle();
        for (open, (name, close)) in openers.zip(closers) {
            let mut reader = on_track();
            reader.click_region(region);
            open(&mut reader);
            assert!(reader.is_subwindow_open(), "{region:?}");
            close(&mut reader);
            assert!(!reader.is_subwindow_open(), "{region:?} {name}");
            assert_eq!(reader.shown_place(), Some((PageName::TRACK, TEST_TRACK)), "{region:?}");
        }
    }
}

/// A click on Play while the song plays stops it, as Space does; on a pattern's page, where Play listens to the pattern,
/// a click on it while it listens stops it, as L does (2713 A).
#[test]
fn a_click_on_an_active_play_or_listen_button_stops_it() {
    for (heard, mut reader) in
        [("the song", UiDescriptionReader::new()), ("a pattern", on_clips_pattern())]
    {
        reader.click_titled(KeyRegion::TopBar, ActionTitle::PLAY);
        assert!(is_playing(&reader), "Play plays {heard}");
        reader.click_titled(KeyRegion::TopBar, ActionTitle::PLAY);
        assert!(!is_playing(&reader), "a click on Play while {heard} plays stops it");
    }
}

/// The window on a new set with every track deleted, where nothing can play.
fn on_song_of_no_tracks() -> UiDescriptionReader {
    let mut document = fixtures::empty_set();
    let song = document.current_song_name().to_string();
    let tracks = document.song().track_ids();
    document.change_set(|setlist| {
        let current = setlist.song_mut(&song).expect("the current song");
        for track in tracks {
            current.remove_track(track);
        }
    });
    UiDescriptionReader::of(window_on(document))
}

/// A titled refusal shows in a dialog under its title with OK under its lines, which closes it as ESC does (2860 B),
/// and ENTER answers it by OK, as it answers every dialog.
#[test]
fn a_titled_refusal_closes_by_its_ok_and_by_enter() {
    let mut reader = on_song_of_no_tracks();
    reader.click_titled(KeyRegion::TopBar, ActionTitle::PLAY);
    assert_eq!(reader.dialog_titles(), [ActionTitle::OK], "OK alone is under its lines");
    reader.click_dialog_button(ActionTitle::OK);
    assert!(!reader.is_subwindow_open(), "OK closes it");
    reader.click_titled(KeyRegion::TopBar, ActionTitle::PLAY);
    assert!(reader.is_subwindow_open(), "Play is refused again");
    reader.press(Key::Enter);
    assert!(!reader.is_subwindow_open(), "ENTER closes it");
}

/// Help closes as ESC does by a click outside it, on a row of the sidebar's list or on the page's caption, the row's
/// page left unshown; and by its X, the button in its upper right corner (2559).
#[test]
fn help_closes_by_a_click_outside_it_and_by_its_x() {
    let closers: &[UiDialogCloser] = &[
        ("a click on a row", |reader| {
            let row = sidebar_items(reader).swap_remove(0);
            reader.click(&row, UiClickCount::Single);
        }),
        ("a click on the page", |reader| reader.click_region(KeyRegion::Page)),
        ("the X", |reader| reader.click_dialog_x()),
    ];
    for (name, close) in closers {
        let mut reader = on_track();
        reader.click_mode(PageName::PATTERNS);
        reader.press(Key::F1);
        assert!(reader.is_subwindow_open(), "F1 opens Help");
        close(&mut reader);
        assert!(!reader.is_subwindow_open(), "{name} closes Help");
        assert_eq!(reader.shown_place(), Some((PageName::TRACK, TEST_TRACK)), "{name}");
    }
}

/// F3 opens Help on About, Left shows the tab beside it, the keys, and F1 closes Help.
#[test]
fn f3_opens_help_on_about_and_f1_closes_it() {
    let mut reader = UiDescriptionReader::new();
    let shown_tab =
        |reader: &UiDescriptionReader| reader.subwindow().and_then(|open| subwindow_tabs(open).1);
    reader.press(Key::F3);
    assert_eq!(reader.subwindow_title(), Some(ActionTitle::HELP));
    assert_eq!(shown_tab(&reader).as_deref(), Some(MSG_WINDOW_HELP_ABOUT));
    reader.press(Key::Left);
    assert_eq!(shown_tab(&reader).as_deref(), Some(MSG_WINDOW_HELP_KEYS), "Left shows the keys");
    reader.press(Key::F1);
    assert!(!reader.is_subwindow_open(), "F1 closes Help");
}

/// Once a set file is chosen through Open, Open shows that set's folder next, also after New.
#[test]
fn open_starts_in_the_folder_of_the_set_last_opened() {
    let mut reader = UiDescriptionReader::of(UiWindow::on_set(None).expect("a new set opens"));
    reader.press(OPEN_KEY);
    let test_set = std::path::absolute(TEST_SET).expect("the tests' set has a path");
    reader.choose_path(&test_set);
    reader.click_titled(KeyRegion::TopBar, MSG_NEW_SET_BUTTON);
    reader.press(Key::Enter);
    reader.press(OPEN_KEY);
    let shown = reader.shown_folder().map(std::path::PathBuf::from);
    let folder = test_set.parent().and_then(|folder| folder.canonicalize().ok());
    assert_eq!(shown.and_then(|shown| shown.canonicalize().ok()), folder);
}

/// The titles of the top bar's buttons for the sidebar's lists that are lit.
fn lit_lists(reader: &UiDescriptionReader) -> Vec<String> {
    let buttons = reader.top_bar().into_iter().flat_map(|bar| &bar.list_buttons);
    let lit = buttons.filter(|button| button.availability == Availability::Active);
    lit.map(|button| button.title.clone()).collect()
}

fn is_sidebar_open(reader: &UiDescriptionReader) -> bool {
    reader.sidebar().is_some_and(|sidebar| sidebar.is_open)
}

/// The title of the list the sidebar shows.
fn shown_list(reader: &UiDescriptionReader) -> Option<&str> {
    reader.sidebar().map(|sidebar| sidebar.title.as_str())
}

/// The sidebar is closed as the window opens. A click on the button of each list opens it, the keys going to it and its
/// button alone lit, over the list open before; a click on the same button closes it, whether the keys are in the list
/// or on the page, and the page then has them.
#[test]
fn a_click_on_a_lists_button_opens_it_lit_and_a_click_on_the_same_button_closes_it() {
    let mut reader = UiDescriptionReader::new();
    assert!(!is_sidebar_open(&reader), "the window opens with the sidebar closed");
    for title in LIST_TITLES {
        reader.click_mode(title);
        assert!(is_sidebar_open(&reader), "{title}");
        assert_eq!(shown_list(&reader), Some(title));
        assert_eq!(lit_lists(&reader), [title]);
        assert_eq!(reader.keys_region(), KeyRegion::List, "{title}: the keys are in the list");
    }
    for region in [KeyRegion::List, KeyRegion::Page] {
        reader.show_mode(PageName::PATTERNS);
        reader.click_region(region);
        reader.click_mode(PageName::PATTERNS);
        assert!(!is_sidebar_open(&reader), "the keys in {region:?}");
        assert!(lit_lists(&reader).is_empty(), "no list is open");
        assert_eq!(reader.keys_region(), KeyRegion::Page, "the keys in {region:?}");
    }
}

/// Left pressed fresh at the page's left edge goes to the list of the open sidebar; a repeat of one held down stops at
/// the edge, and so does every Left while the sidebar is closed.
#[test]
fn left_from_the_pages_edge_goes_to_the_open_list_and_nowhere_while_none_is_open() {
    let mut reader = UiDescriptionReader::new();
    reader.press(Key::Left);
    assert_eq!(reader.keys_region(), KeyRegion::Page, "no list is open");
    reader.click_mode(PageName::PATTERNS);
    reader.click_region(KeyRegion::Page);
    reader.step(Key::Left);
    assert_eq!(reader.keys_region(), KeyRegion::Page, "a held Left stops at the page's edge");
    reader.press(Key::Left);
    assert_eq!(reader.keys_region(), KeyRegion::List);
}

/// The Control keys that choose the sidebar's lists, in their buttons' order, and the one that goes back to Arrange
/// (3104 A).
pub(super) const MODE_KEYS: [Key; 5] =
    [Key::Control('p'), Key::Control('l'), Key::Control('m'), Key::Control('d'), Key::Control('r')];
pub(super) const ARRANGE_KEY: Key = Key::Control('a');
/// The sidebar's lists in their buttons' order.
const LIST_TITLES: [&str; 5] =
    [PageName::PATTERNS, PageName::SCALES, PageName::MIXERS, PageName::DRAWS, PageName::GROOVES];

/// The sidebar's modes are Patterns first, shown as the window opens, then Scales, Mixers, Draws and Grooves last,
/// Ctrl+P, L, M, D and R choosing them in that order.
#[test]
fn patterns_stand_first_and_show_as_the_window_opens_and_the_control_keys_follow_the_modes_order() {
    let mut reader = UiDescriptionReader::new();
    let buttons = reader.top_bar().into_iter().flat_map(|bar| &bar.list_buttons);
    let titles: Vec<&str> = buttons.map(|button| button.title.as_str()).collect();
    assert_eq!(titles, LIST_TITLES);
    assert_eq!(shown_list(&reader), Some(PageName::PATTERNS));
    for (pressed, title) in MODE_KEYS.iter().zip(LIST_TITLES).rev() {
        reader.press(*pressed);
        assert_eq!(shown_list(&reader), Some(title), "{pressed:?}");
    }
}

/// Every mode's Control key shows its mode from the sidebar's list, the keys staying there, and `[` and `]` then step a
/// mode, stopping at the ends.
#[test]
fn a_control_key_chooses_its_icons_mode_from_the_list_and_the_brackets_step_a_mode() {
    let mut reader = UiDescriptionReader::new();
    reader.click_region(KeyRegion::List);
    for (pressed, title) in MODE_KEYS.iter().zip(LIST_TITLES) {
        reader.press(*pressed);
        assert_eq!(lit_lists(&reader), [title], "{pressed:?} in the list");
        assert_eq!(reader.keys_region(), KeyRegion::List, "{pressed:?} leaves the keys there");
    }
    reader.show_mode(PageName::MIXERS);
    reader.press(NEXT_LIST_KEY);
    assert_eq!(lit_lists(&reader), [PageName::DRAWS]);
    reader.show_mode(PageName::PATTERNS);
    reader.press(PREVIOUS_LIST_KEY);
    assert_eq!(lit_lists(&reader), [PageName::PATTERNS], "[ stops at the first mode");
}

/// On a settings page, with the cursor on its field, every mode's Control key shows its mode and leaves the page shown,
/// and Ctrl+A goes back to Arrange.
#[test]
fn a_control_key_chooses_a_mode_from_a_settings_page_and_ctrl_a_goes_back_to_arrange() {
    let mut reader = UiDescriptionReader::new();
    reader.click_titled(KeyRegion::TopBar, ActionTitle::SONG_SETTINGS);
    let page = reader.chosen_tab().map(str::to_string);
    assert!(page.is_some(), "a tab of the song's settings page is open");
    for (pressed, title) in MODE_KEYS.iter().zip(LIST_TITLES) {
        reader.press(*pressed);
        assert_eq!(shown_list(&reader), Some(title), "{pressed:?}");
        let shown = reader.chosen_tab().map(str::to_string);
        assert_eq!(shown, page, "{pressed:?} leaves the page shown");
    }
    reader.press(ARRANGE_KEY);
    assert!(reader.is_on_arrange(), "Ctrl+A goes back to Arrange");
}

/// Undo in the menu bar is greyed on a set nobody has changed.
#[test]
fn a_greyed_action_chosen_does_nothing() {
    let mut reader = UiDescriptionReader::new();
    let before = reader.saved_set();
    assert_eq!(reader.send(choose(Command::Undo)), Vec::new());
    assert_eq!(reader.saved_set(), before);
}

/// Backspace in the window of the songs refuses the set's last song in the status, the window still open, and asks first
/// where there are more, Cancel doing nothing.
#[test]
fn backspace_on_a_song_asks_first_and_refuses_the_last_song() {
    let mut reader = UiDescriptionReader::new();
    let is_refusal =
        |reader: &UiDescriptionReader| reader.status().is_some_and(|status| status.is_refusal);
    reader.click_titled(KeyRegion::TopBar, PageName::SONGS);
    reader.press(Key::Backspace);
    assert_eq!(reader.subwindow_rows().len(), 1, "the set has one song");
    assert!(is_refusal(&reader), "the last song is refused in the status");
    let shown = reader.subwindow_title();
    assert_eq!(shown, Some(PageName::SONGS), "the window of the songs is still open");
    reader.press(ADD_KEY);
    reader.type_in_box(NEW_SONG);
    reader.press(Key::Enter);
    reader.click_titled(KeyRegion::TopBar, PageName::SONGS);
    reader.press(Key::Backspace);
    let lines = reader.subwindow_rows();
    assert!(lines.iter().any(|line| line.contains(NEW_SONG)), "{lines:?} name the song");
    assert_eq!(reader.box_text(), None);
    assert_eq!(reader.dialog_button_under_cursor(), Some(ActionTitle::DELETE));
    reader.click_dialog_button(ActionTitle::CANCEL);
    assert!(reader.status().is_none_or(|status| status.text.is_empty()), "Cancel says nothing");
    let shown = reader.subwindow_title();
    assert_eq!(shown, Some(PageName::SONGS), "the window of the songs is open again");
    assert!(reader.subwindow_rows().iter().any(|row| row == NEW_SONG), "the song stays");
}

/// The program's window opens on the set named, Arrange showing its song's scenes, and on a new set where none is
/// named; a set that is not there is refused with its path.
#[test]
fn the_window_opens_on_the_set_named_and_else_on_a_new_set() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(WINDOW_TESTS_FOLDER).join(WIZARD_SET);
    let mut saved = fixtures::wizard_song();
    saved.save(&path).expect("the set saves");
    for (path, opened) in [(Some(path.as_path()), saved), (None, fixtures::empty_set())] {
        let reader = UiDescriptionReader::of(UiWindow::on_set(path).expect("the set opens"));
        assert!(reader.is_on_arrange(), "the window opens on Arrange");
        let song = opened.song();
        let scenes: Vec<String> = (0..song.scenes().len()).map(|at| song.scene_name(at)).collect();
        assert_eq!(reader.scene_names(), scenes);
    }
    let missing = Path::new(WIZARD_SET);
    let opened = UiWindow::on_set(Some(missing));
    assert!(opened.is_err_and(|refusal| refusal.to_string().contains(WIZARD_SET)));
}

/// The window on the wizard's song, which every test of playing plays silently, on a clock moved on by hand.
fn on_wizard_song() -> (UiDescriptionReader, TestClock) {
    let clock = TestClock::default();
    (UiDescriptionReader::from_document_on_clock(fixtures::wizard_song(), &clock), clock)
}

/// How long a test of playing waits for a light, step by step on its clock: a second in all.
pub(super) const WAIT_STEP: Duration = Duration::from_millis(10);
pub(super) const WAIT_STEPS: usize = 100;

/// Tick the window, as its thread does between inputs, the clock it plays on moved on before each, until the light of a
/// box of Arrange comes to play; whether it came within a second.
fn wait_until_playing(
    (reader, clock): (&mut UiDescriptionReader, &TestClock),
    place: &Focus,
) -> bool {
    for _ in 0..WAIT_STEPS {
        if reader.light(place).state == UiLightState::Playing {
            return true;
        }
        clock.advance(WAIT_STEP);
        reader.tick();
    }
    false
}

/// The clips on a scene's row of Arrange.
fn clip_places(reader: &UiDescriptionReader, scene: &str) -> Vec<Focus> {
    let tracks = reader.track_names();
    let with_clip = tracks.iter().filter(|track| reader.clip(track, scene).is_some());
    with_clip.map(|track| reader.cell(track, scene)).collect()
}

/// The boxes of a scene's row of Arrange that have a light: its header, then each clip.
fn row_places(reader: &UiDescriptionReader, scene: &str) -> Vec<Focus> {
    std::iter::once(reader.scene_header(scene)).chain(clip_places(reader, scene)).collect()
}

/// The names of the wizard's song's first two scenes, as Arrange shows them.
fn first_scenes(reader: &UiDescriptionReader) -> (String, String) {
    match reader.scene_names().as_slice() {
        [first, second, ..] => (first.clone(), second.clone()),
        names => panic!("the song has two scenes, not only {names:?}"),
    }
}

/// Space on a scene plays the song from it: its light is queued to start or plays at once, then plays with its clips,
/// and the clock shows the time, the status saying nothing of where it plays from; Space again stops it, every light put
/// out, the clock at the length of the song and the status saying so.
#[test]
fn space_on_a_scene_plays_the_song_from_it_lights_it_and_space_again_stops_it() {
    let (mut reader, clock) = on_wizard_song();
    let (first, second) = first_scenes(&reader);
    let header = reader.scene_header(&second);
    let lit = row_places(&reader, &second);
    let are_all_stopped = |reader: &UiDescriptionReader| {
        lit.iter().all(|place| reader.light(place).state == UiLightState::Stopped)
    };
    let song_length = reader.lights().clock;
    assert!(are_all_stopped(&reader));
    reader.click_scene(&second, UiClickCount::Single);
    reader.press(Key::Space);
    let status = reader.status().cloned().unwrap_or_default();
    assert!(!status.is_refusal, "{}", status.text);
    assert!(status.text.is_empty(), "the strip says nothing of a scene started at once");
    assert!(is_playing(&reader));
    let starting = [UiLightState::QueuedToStart, UiLightState::Playing];
    assert!(starting.contains(&reader.light(&header).state));
    assert!(wait_until_playing((&mut reader, &clock), &header));
    let playing = lit.iter().filter(|place| reader.light(place).state == UiLightState::Playing);
    assert!(playing.count() > 1, "the scene's clips play with it");
    let other = reader.light(&reader.scene_header(&first)).state;
    assert_eq!(other, UiLightState::Stopped);
    assert_ne!(reader.lights().clock, song_length, "the clock shows the time");
    reader.press(Key::Space);
    assert!(!is_playing(&reader));
    assert!(are_all_stopped(&reader));
    assert_eq!(reader.lights().clock, song_length, "the clock shows the length of the song");
}

/// The play head sweeps across the playing scene's header and each playing clip, between a box's left edge and its
/// right, and is nowhere on a scene that does not play; Stop takes every play head away.
#[test]
fn a_playing_scene_and_its_playing_clips_carry_a_play_head_across_their_boxes() {
    let (mut reader, clock) = on_wizard_song();
    let (first, second) = first_scenes(&reader);
    let lit = row_places(&reader, &second);
    reader.click_scene(&second, UiClickCount::Single);
    reader.press(Key::Space);
    let header = reader.scene_header(&second);
    assert!(wait_until_playing((&mut reader, &clock), &header));
    let across = 0.0..=1.0;
    let readings = lit.iter().map(|place| reader.light(place));
    let playing: Vec<_> =
        readings.filter(|reading| reading.state == UiLightState::Playing).collect();
    assert!(playing.len() > 1, "the scene's clips play with it");
    for reading in playing {
        let at = reading.play_head.expect("a playing box's play head");
        assert!(across.contains(&at), "{at} lies across its box");
    }
    let other = reader.light(&reader.scene_header(&first)).play_head;
    assert_eq!(other, None, "a scene that does not play has none");
    reader.press(Key::Space);
    assert!(
        lit.iter().all(|place| reader.light(place).play_head.is_none()),
        "Stop takes them away"
    );
}

/// Play on a clip plays it alone: its light plays while the other clips of its scene stay out, its scene's light
/// playing with it; Silence stops it.
#[test]
fn play_on_a_clip_plays_it_alone_and_silence_stops_it() {
    let (mut reader, clock) = on_wizard_song();
    let (scene, _) = first_scenes(&reader);
    let clips = clip_places(&reader, &scene);
    let (clip, others) = clips.split_first().expect("the first scene has a clip");
    reader.click_place(clip, UiClickCount::Single);
    reader.click_titled(KeyRegion::TopBar, ActionTitle::PLAY);
    let status = reader.status().cloned().unwrap_or_default();
    assert!(!status.is_refusal, "{}", status.text);
    assert!(wait_until_playing((&mut reader, &clock), clip));
    assert!(others.iter().all(|other| reader.light(other).state == UiLightState::Stopped));
    reader.click_titled(KeyRegion::TopBar, ActionTitle::SILENCE);
    assert!(!is_playing(&reader));
    let is_said = reader.status().is_some_and(|status| !status.text.is_empty());
    assert!(is_said, "Silence says what it silenced");
}

/// A muted track's light is muted and a soloed one's soloed, whether or not anything plays.
#[test]
fn a_muted_track_and_a_soloed_track_light_so() {
    let mut reader = UiDescriptionReader::new();
    let switched =
        [("bass", MUTE_KEY, UiLightState::Muted), (TEST_TRACK, SOLO_KEY, UiLightState::Soloed)];
    for (track, pressed, _) in switched {
        reader.click_track(track, UiClickCount::Single);
        reader.press(pressed);
    }
    for (track, _, state) in switched {
        assert_eq!(reader.light(&reader.track_header(track)).state, state, "{track}");
    }
}

/// Where nothing can play, Play is refused in a dialog under the refusal's title, its reason a line of it (1810 A), and
/// nothing plays.
#[test]
fn play_where_nothing_can_play_is_refused_in_a_dialog() {
    let mut reader = on_song_of_no_tracks();
    reader.click_titled(KeyRegion::TopBar, ActionTitle::PLAY);
    assert_eq!(reader.subwindow_title(), Some(ERR_NO_INSTRUMENTS_TITLE));
    assert_eq!(reader.subwindow_rows(), [ERR_ADD_INSTRUMENT_FIRST]);
    assert!(!is_playing(&reader));
}

fn test_document() -> Document {
    Document::open(Path::new(TEST_SET)).expect("the tests' set opens")
}

/// Every scale taken out of a set, the song and its scenes left naming theirs, so that the song cannot be played into
/// clips; the plain reason its render gives, as WAV export says it.
pub(super) fn without_its_scales(document: &mut Document) -> String {
    let scales = document.setlist().names_of(SetSectionWords::SCALES);
    document.change_set(|set| {
        for scale in &scales {
            set.remove_item(SetSectionWords::SCALES, scale).expect("a scale of the set");
        }
    });
    let render = SongRealizer::new(document.setlist(), document.song(), None).render();
    render.err().expect("a song whose clip has no pattern is refused").to_string()
}

/// Where the song cannot be played into clips, Play is refused in a dialog under "Cannot play" whose line is the plain
/// reason, as WAV export gives it, never the error's own form (3916 A); nothing plays.
#[test]
fn play_where_the_song_cannot_be_played_shows_the_plain_reason() {
    let mut document = test_document();
    let reason = without_its_scales(&mut document);
    let mut reader = UiDescriptionReader::of(window_on(document));
    reader.click_titled(KeyRegion::TopBar, ActionTitle::PLAY);
    assert_eq!(reader.subwindow_title(), Some(ERR_CANT_PLAY_TITLE));
    assert_eq!(reader.subwindow_rows(), [reason]);
    assert!(!is_playing(&reader));
}

/// The names of the items the sidebar's list shows, its groups' headings left out.
fn sidebar_items(reader: &UiDescriptionReader) -> Vec<String> {
    reader.sidebar().map(|sidebar| item_names(&sidebar.list)).unwrap_or_default()
}

#[test]
fn a_single_click_on_a_sidebar_row_shows_its_page_drawn_chosen_the_keys_staying_on_the_list() {
    let mut reader = UiDescriptionReader::new();
    reader.click_mode(PageName::PATTERNS);
    let second = sidebar_items(&reader).swap_remove(1);
    reader.click(&second, UiClickCount::Single);
    assert_eq!(reader.shown_place(), Some((PageName::PATTERN, second.as_str())));
    assert_eq!(reader.sidebar_cursor_name().as_ref(), Some(&second));
    assert_eq!(reader.keys_region(), KeyRegion::List, "the keys stay on the list");
}

/// The dot marks the pattern open on the page while the list's cursor is on its row, and still marks it when the cursor
/// is on another row, the page left as it is.
#[test]
fn the_sidebars_dot_marks_the_open_patterns_row_wherever_the_cursor_stands() {
    let mut reader = UiDescriptionReader::new();
    reader.click_mode(PageName::PATTERNS);
    let rows = sidebar_items(&reader);
    let (first, last) = (&rows[0], &rows[rows.len() - 1]);
    reader.click(last, UiClickCount::Single);
    let on = reader.sidebar_cursor_name();
    assert_eq!(on.as_ref(), Some(last), "the cursor is on the open pattern");
    assert_eq!(reader.dotted_row().as_ref(), Some(last), "its dot marks it");
    reader.click_region(KeyRegion::Page);
    assert!(press_until(&mut reader, Key::Left, KeyRegion::List), "Left goes to the list");
    reader.move_to_sidebar_row(first);
    let on = reader.sidebar_cursor_name();
    assert_eq!(on.as_ref(), Some(first), "the cursor is on another row");
    assert_eq!(reader.shown_place(), Some((PageName::PATTERN, last.as_str())));
    assert_eq!(reader.dotted_row().as_ref(), Some(last), "the dot stays on the open pattern");
}

/// On Arrange a list opens with no row chosen. While a row's page shows, another list shows its first item in place of it,
/// and a list a person comes back to shows the item last opened from it, its row chosen.
#[test]
fn another_list_shows_the_item_last_opened_from_it_or_its_first_in_place_of_a_rows_page() {
    let mut reader = UiDescriptionReader::new();
    reader.click_mode(BROWSED_LIST);
    let second = sidebar_items(&reader).swap_remove(1);
    let on = reader.sidebar_cursor_name();
    assert_eq!(on, None, "a list opened on Arrange draws no row chosen");
    reader.click(&second, UiClickCount::Single);
    assert_eq!(reader.shown_place(), browsed_page(&second));
    assert_eq!(reader.sidebar_cursor_name().as_ref(), Some(&second));
    reader.click_mode(PageName::SCALES);
    let first = sidebar_items(&reader).swap_remove(0);
    let shown = reader.shown_place();
    let page = Some((PageName::SCALE, first.as_str()));
    assert_eq!(shown, page, "a list nothing was opened from shows its first");
    assert_eq!(reader.sidebar_cursor_name(), Some(first));
    reader.click_mode(BROWSED_LIST);
    let shown = reader.shown_place();
    assert_eq!(shown, browsed_page(&second), "the item last opened from the list");
    assert_eq!(reader.sidebar_cursor_name(), Some(second));
}

#[test]
fn up_and_down_on_the_sidebars_list_show_each_rows_page_in_place_of_the_last() {
    let mut reader = UiDescriptionReader::new();
    reader.click_mode(BROWSED_LIST);
    reader.click_region(KeyRegion::List);
    let rows = sidebar_items(&reader);
    let walked = 3;
    for row in &rows[..walked] {
        reader.press(Key::Down);
        assert_eq!(reader.shown_place(), browsed_page(row));
        assert_eq!(reader.sidebar_cursor_name().as_ref(), Some(row));
    }
    reader.press(Key::Up);
    assert_eq!(reader.shown_place(), browsed_page(&rows[1]));
    assert_eq!(reader.keys_region(), KeyRegion::List);
    reader.press(Key::Escape);
    assert!(reader.is_on_arrange(), "browsing leaves one page open");
}

/// The most presses any walk below takes to reach an edge.
const PRESSES_TO_AN_EDGE: usize = 60;

/// Press a key until the keys reach a region, at most to an edge's presses; whether they did.
fn press_until(reader: &mut UiDescriptionReader, pressed: Key, region: KeyRegion) -> bool {
    for _ in 0..PRESSES_TO_AN_EDGE {
        if reader.keys_region() == region {
            return true;
        }
        reader.press(pressed);
    }
    reader.keys_region() == region
}

/// Press a key along a bar until the keys' cursor is on the button of a title.
fn press_to_button(reader: &mut UiDescriptionReader, pressed: Key, title: &str) {
    while reader.button_under_cursor() != Some(title) {
        let before = reader.button_under_cursor().map(str::to_string);
        reader.press(pressed);
        let after = reader.button_under_cursor().map(str::to_string);
        assert_ne!(after, before, "{pressed:?} reaches the button {title}");
    }
}

/// The titles of the bar's buttons the cursor is on, pressing Left to the bar's first and then Right to its last.
fn walked_along(reader: &mut UiDescriptionReader, region: KeyRegion) -> Vec<String> {
    let titles = reader.button_titles(region);
    let first = titles.first().expect("the bar has a button");
    press_to_button(reader, Key::Left, first);
    let mut walked = vec![first.clone()];
    for _ in 1..titles.len() {
        reader.press(Key::Right);
        walked.extend(reader.button_under_cursor().map(str::to_string));
    }
    walked
}

/// The whole window by the arrows alone: Up from the page's top reaches the top bar, and Left and Right every button of
/// it, Silence last. With the sidebar open, Down off its list's end reaches its foot's buttons, Left and Right
/// reach each, Right from the last goes to the page, Left from the page's edge comes back to the foot, and Up from the
/// foot goes back to the list.
#[test]
fn the_arrows_reach_every_top_bar_button_every_foot_button_and_both_panels() {
    let mut reader = UiDescriptionReader::new();
    assert!(press_until(&mut reader, Key::Up, KeyRegion::TopBar), "Up from the page");
    let along = walked_along(&mut reader, KeyRegion::TopBar);
    let every = reader.button_titles(KeyRegion::TopBar);
    assert_eq!(along, every, "Left and Right reach every top-bar button");
    let last = along.last().map(String::as_str);
    assert_eq!(last, Some(ActionTitle::SILENCE), "Silence is the bar's last");
    assert!(press_until(&mut reader, Key::Down, KeyRegion::Page), "Down from the bar");

    reader.click_mode(PageName::PATTERNS);
    assert!(press_until(&mut reader, Key::Down, KeyRegion::Foot), "Down off the list's end");
    let foot = walked_along(&mut reader, KeyRegion::Foot);
    let every = reader.button_titles(KeyRegion::Foot);
    assert_eq!(foot, every, "Left and Right reach every foot button");
    reader.press(Key::Right);
    assert_eq!(reader.keys_region(), KeyRegion::Page, "Right from the foot's last button");
    assert!(press_until(&mut reader, Key::Left, KeyRegion::Foot), "Left from the glass's edge");
    reader.press(Key::Up);
    assert_eq!(reader.keys_region(), KeyRegion::List, "Up from the foot");
}

/// A mode's list of no rows, such as Grooves where a search finds none, never has the keys: Left from the glass lands on
/// the foot's Add, and Up from it on the search box above the list.
#[test]
fn the_keys_pass_an_empty_sidebar_list_to_its_foot_and_back_up_to_the_search_box() {
    let mut reader = UiDescriptionReader::new();
    reader.click_mode(PageName::GROOVES);
    reader.type_in_filter("no such groove");
    assert!(reader.sidebar_rows().is_empty(), "the search finds no groove");
    reader.click_region(KeyRegion::Page);
    assert!(press_until(&mut reader, Key::Left, KeyRegion::Foot), "Left from the glass's edge");
    let on = reader.button_under_cursor();
    assert_eq!(on, Some(ActionTitle::ADD), "the foot's first button");
    reader.press(Key::Up);
    assert_eq!(reader.keys_region(), KeyRegion::Filter, "Up from the foot");
}

/// The top bar's buttons that sound, or ask the system for a file or switch the box off, which have walks of their own.
const NOT_PRESSED_BY_ENTER: [&str; 3] = [ActionTitle::PLAY, ActionTitle::OPEN, ActionTitle::POWER];

/// What a subwindow is, by its title: a dialog's, or a dropdown's anchor; none where none is open. Help's keys list
/// lists the keys where the keys are, the top bar's by keys and the page's by a click, so only its title is compared.
fn subwindow_kind(subwindow: &UiSubwindowDescription) -> Option<String> {
    match subwindow {
        UiSubwindowDescription::Open { title, .. } => Some(title.clone()),
        UiSubwindowDescription::Dropdown { anchor, .. } => Some(format!("{anchor:?}")),
        UiSubwindowDescription::Closed => None,
    }
}

/// ENTER on each top-bar button reached by the arrows does what a click on it does: the same page, the same kind of
/// subwindow and the same words in the status.
#[test]
fn enter_on_every_top_bar_button_does_what_a_click_does() {
    let titles = UiDescriptionReader::new().button_titles(KeyRegion::TopBar);
    for title in titles.iter().filter(|title| !NOT_PRESSED_BY_ENTER.contains(&title.as_str())) {
        let mut by_keys = UiDescriptionReader::new();
        assert!(press_until(&mut by_keys, Key::Up, KeyRegion::TopBar));
        press_to_button(&mut by_keys, Key::Right, title);
        by_keys.press(Key::Enter);
        let mut clicked = UiDescriptionReader::new();
        clicked.click_titled(KeyRegion::TopBar, title);
        let pages =
            [&by_keys, &clicked].map(|reader| (reader.is_on_arrange(), reader.shown_place()));
        assert_eq!(pages[0], pages[1], "{title}");
        let kinds = [&by_keys, &clicked].map(|reader| reader.subwindow().and_then(subwindow_kind));
        assert_eq!(kinds[0], kinds[1], "{title}");
        assert_eq!(by_keys.status(), clicked.status(), "{title}");
    }
}

/// The light report says that something moves from the moment Listen is pressed, before the pattern's first step
/// sounds, so that the page's lights go on asking from the first frame; nothing moves before Listen, and nothing once
/// Stop stops it.
#[test]
fn the_light_report_says_listen_plays_from_the_moment_it_is_pressed() {
    let mut reader = on_clips_pattern();
    assert!(!reader.lights().is_moving, "nothing plays");
    reader.press(LISTEN_KEY);
    assert!(reader.lights().is_moving, "Listen plays at once");
    reader.click_titled(KeyRegion::TopBar, ActionTitle::STOP);
    assert!(!reader.lights().is_moving, "Stop stops it");
}

/// What shows the keys' cursor in the window: the page, the sidebar's list, the button of the top bar.
fn shown_cursors(reader: &UiDescriptionReader) -> (bool, bool, Option<&str>) {
    let on_top_bar = reader.keys_region() == KeyRegion::TopBar;
    let button = reader.button_under_cursor().filter(|_| on_top_bar);
    (reader.cursor().is_some(), reader.sidebar_cursor().is_some(), button)
}

/// One thing at a time shows the keys' cursor, where the keys are: from a scene's header, Left gives the keys to the
/// open sidebar and the header goes dark; Up to the power button lights it alone, so ENTER presses only what shows the
/// cursor; Down and Right back to the page light the header again.
#[test]
fn only_where_the_keys_are_does_the_window_show_their_cursor() {
    let mut reader = UiDescriptionReader::new();
    reader.click_mode(PageName::PATTERNS);
    reader.click_scene(TEST_SCENE, UiClickCount::Single);
    assert_eq!(shown_cursors(&reader), (true, false, None), "on the scene's header");
    reader.press(Key::Left);
    let (page, _, top) = shown_cursors(&reader);
    assert!(!page && top.is_none(), "the keys in the sidebar leave the header dark");
    assert!(press_until(&mut reader, Key::Right, KeyRegion::Page));
    assert!(press_until(&mut reader, Key::Up, KeyRegion::TopBar));
    press_to_button(&mut reader, Key::Right, ActionTitle::POWER);
    assert_eq!(shown_cursors(&reader), (false, false, Some(ActionTitle::POWER)));
    assert!(press_until(&mut reader, Key::Down, KeyRegion::Page));
    assert_eq!(shown_cursors(&reader), (true, false, None), "back on the page");
}

/// A groove added from the sidebar's Grooves list, on a new set and on the wizard's, is a row like any other: a click on
/// it shows its own page and draws the list's cursor on it, and the arrows reach it again from the row above.
#[test]
fn a_groove_added_in_the_sidebar_is_shown_by_a_click_and_reached_by_the_arrows() {
    for fixture in &fixtures::FIXTURES {
        let window = UiWindow::new(SetSession::new((fixture.build)()));
        let mut reader = UiDescriptionReader::of(window);
        reader.click_mode(PageName::GROOVES);
        let before = reader.sidebar_rows();
        reader.click_titled(KeyRegion::Foot, ActionTitle::ADD);
        while reader.is_subwindow_open() {
            reader.press(Key::Enter);
        }
        let rows = reader.sidebar_rows();
        let at = rows.iter().position(|name| !before.contains(name));
        let at = at.unwrap_or_else(|| panic!("{}: Add adds no groove", fixture.name));
        let (above, added) = (&rows[at - 1], &rows[at]);
        let page = Some((PageName::GROOVE, added.as_str()));
        reader.press(ARRANGE_KEY);
        reader.click(added, UiClickCount::Single);
        assert_eq!(reader.shown_place(), page, "{}: a click shows its page", fixture.name);
        assert!(reader.details().is_some(), "{}: {added} is drawn from the set", fixture.name);
        assert_eq!(reader.sidebar_cursor_name().as_ref(), Some(added), "{}", fixture.name);
        reader.move_to_sidebar_row(above);
        reader.move_to_sidebar_row(added);
        assert_eq!(reader.sidebar_cursor_name().as_ref(), Some(added), "{}", fixture.name);
        assert_eq!(reader.shown_place(), page, "{}: the arrows show its page", fixture.name);
    }
}

/// A click on the song's play button on Arrange plays the song, and a click on it again, its stop while it plays, stops
/// it; a scene's button plays the song from that scene, and a clip's plays the clip, and each stops it the same way.
#[test]
fn a_click_on_arranges_play_button_plays_and_a_click_on_its_stop_stops() {
    let mut reader =
        UiDescriptionReader::from_document_on_clock(test_document(), &TestClock::default());
    let clip = clip_places(&reader, TEST_SCENE).swap_remove(0);
    for place in [reader.corner(), reader.scene_header(TEST_SCENE), clip] {
        reader.click_play_button(&place);
        assert!(is_playing(&reader), "a click on the play button of {place:?} plays");
        reader.click_play_button(&place);
        assert!(!is_playing(&reader), "a click on the stop of {place:?} stops");
    }
}

/// Left from the page's left edge goes to the open sidebar just after its list's button was pressed: to the list, or to
/// the foot past a list of no rows.
#[test]
fn left_from_the_page_lands_in_the_sidebar_just_opened() {
    let mut reader = UiDescriptionReader::new();
    for title in LIST_TITLES {
        reader.click_mode(title);
        reader.press(ARRANGE_KEY);
        reader.click_region(KeyRegion::Page);
        for _ in 0..PRESSES_TO_AN_EDGE {
            if reader.keys_region().is_in_sidebar() {
                break;
            }
            reader.press(Key::Left);
        }
        let is_empty = reader.sidebar_rows().is_empty();
        let expected = if is_empty { KeyRegion::Foot } else { KeyRegion::List };
        assert_eq!(reader.keys_region(), expected, "{title}: Left from the glass");
    }
}

/// With a track's page opened from Arrange and the Patterns mode just chosen, a click on the track's first field and Left
/// put the sidebar's cursor on the list's first row, the track's page staying.
#[test]
fn left_from_a_field_lands_on_a_row_of_a_mode_just_chosen_and_the_page_stays() {
    let mut reader = on_track();
    reader.click_mode(PageName::PATTERNS);
    reader.click(MSG_NAME_LABEL, UiClickCount::Single);
    if reader.is_subwindow_open() {
        reader.press(Key::Escape);
    }
    reader.press(Key::Left);
    assert_eq!(reader.keys_region(), KeyRegion::List, "Left from the field");
    let first = reader.sidebar_rows().into_iter().next();
    assert_eq!(reader.sidebar_cursor_name(), first, "the cursor is on the first row");
    let shown = reader.shown_place();
    assert_eq!(shown, Some((PageName::TRACK, TEST_TRACK)), "the track's page stays");
}

/// The page of a scale opened from the sidebar's list, the keys on the first of the buttons under its settings.
fn on_scales_buttons(reader: &mut UiDescriptionReader, scale: &str) {
    reader.show_mode(PageName::SCALES);
    reader.click(scale, UiClickCount::Single);
    reader.press(Key::Enter);
    assert!(press_until(reader, Key::Down, KeyRegion::PageButtons));
}

/// Down from a page's last row reaches the buttons under it, the cursor on the first: Right and Left move along them,
/// stopping at either end, ENTER presses the one under the cursor, and Up gives the keys back to the page. The page of
/// a scale of the set.
#[test]
fn down_from_a_pages_last_row_reaches_its_buttons_and_enter_presses_them() {
    let mut reader = UiDescriptionReader::new();
    reader.click_mode(PageName::SCALES);
    let before = sidebar_items(&reader);
    let scale = &before[0];
    on_scales_buttons(&mut reader, scale);
    assert_eq!(reader.cursor(), None, "one cursor");
    let buttons = reader.button_titles(KeyRegion::PageButtons);
    reader.press(Key::Left);
    let on = reader.button_under_cursor();
    assert_eq!(on, Some(ActionTitle::COPY), "Left stops at the first");
    for title in buttons.iter().skip(1).chain(buttons.last()) {
        reader.press(Key::Right);
        let on = reader.button_under_cursor();
        assert_eq!(on, Some(title.as_str()), "Right stops at the last");
    }
    reader.press(Key::Up);
    assert_eq!(reader.keys_region(), KeyRegion::Page, "Up goes back to the page");
    assert!(reader.cursor().is_some(), "the page shows its cursor again");
    assert!(press_until(&mut reader, Key::Down, KeyRegion::PageButtons));
    press_to_button(&mut reader, Key::Left, ActionTitle::COPY);
    reader.press(Key::Enter);
    let count = sidebar_items(&reader).len();
    assert_eq!(count, before.len() + 1, "ENTER on the first copies the scale");
    on_scales_buttons(&mut reader, scale);
    reader.press(ARRANGE_KEY);
    assert_eq!(reader.keys_region(), KeyRegion::Page, "Back to Arrange from a button");
}

/// Keys that come into the sidebar's list from the glass move its cursor and leave the page worked on shown; ENTER
/// opens the row's page and gives the keys to it. A click on a row shows its page, and then Up and Down show each row's
/// page, until the keys go back to the glass.
#[test]
fn the_sidebars_rows_open_only_after_a_click_or_enter() {
    let mut reader = UiDescriptionReader::new();
    reader.click_mode(BROWSED_LIST);
    let rows = sidebar_items(&reader);
    let [first, second, third, fourth, ..] = rows.as_slice() else {
        panic!("the browsed mode has four rows: {rows:?}");
    };
    reader.click_region(KeyRegion::Page);
    assert!(press_until(&mut reader, Key::Left, KeyRegion::List));
    let on = reader.sidebar_cursor_name();
    assert_eq!(on.as_ref(), Some(first), "Left lands on the first row");
    assert!(reader.is_on_arrange(), "the page worked on stays");
    reader.press(Key::Enter);
    assert_eq!(reader.shown_place(), browsed_page(first), "ENTER opens the row's page");
    assert_eq!(reader.keys_region(), KeyRegion::Page, "ENTER gives the keys to the page");
    assert!(press_until(&mut reader, Key::Left, KeyRegion::List));
    reader.press(Key::Down);
    assert_eq!(reader.sidebar_cursor_name().as_ref(), Some(second));
    assert_eq!(reader.shown_place(), browsed_page(first), "the opened page stays");
    reader.click(third, UiClickCount::Single);
    assert_eq!(reader.shown_place(), browsed_page(third), "a click shows the row's page");
    reader.press(Key::Down);
    assert_eq!(reader.shown_place(), browsed_page(fourth), "after a click, Down browses");
    assert!(press_until(&mut reader, Key::Right, KeyRegion::Page));
    assert!(press_until(&mut reader, Key::Left, KeyRegion::List));
    reader.press(Key::Up);
    assert_eq!(reader.shown_place(), browsed_page(fourth), "back from the glass, no browsing");
}
