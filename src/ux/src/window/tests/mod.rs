// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later

mod adding;
mod adding_groups;
mod arrange_deleting;
mod artwork;
mod band_tab;
mod button_keys;
mod clear_key;
mod clip_pictures;
mod closing_question;
mod damaged_midi;
mod deleting;
mod described_lists;
mod dialog_keys;
mod drawing_scroll;
mod dropped_routes;
mod drum_pan;
mod effect_slots;
mod every_choice;
mod every_drag;
mod export_questions;
mod exporting;
mod fades;
pub(super) mod fluidsynth_full;
mod form_tab;
mod fracture;
mod generator_uses;
mod global_tab;
mod guitar_presets;
mod head_fields;
mod home;
mod import_midi;
mod info_texts;
mod instrument_page;
mod keyswitch_map;
mod kit_scrolling;
mod large_song;
mod launches;
mod legend_rooms;
mod listening;
mod live_edits;
mod looping;
mod lost_outputs;
mod on_a_clock;
mod output_spectrum;
mod page_walk;
mod page_work;
mod pages;
mod part_pictures;
mod part_resets;
mod part_tiles;
mod part_types;
mod path;
mod picker_search;
mod play_buttons;
mod presets;
mod program_keys;
mod ramp_lengths;
mod replacing_files;
pub(super) mod roll_and_sound;
mod roll_view;
mod saving_as;
mod scene_countdown;
mod scene_names;
mod set_page;
mod sidebar_groups;
mod sidebar_listening;
mod silenced_output;
mod silent_tracks;
mod single_tab;
mod song_wizard;
mod sound_picker;
mod sounding_parts;
mod tab_keys;
mod tab_switches;
mod top_bar_play;
mod track_halves;
mod typed_texts;
mod typed_texts_exported;
mod undoing_choices;
mod wizard_words;

use core::time::Duration;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::listing::ListActionKind;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::tab_name::TabName;
use llamatron_document::history::History;
use llamatron_document::testing::fixtures;
use llamatron_document::testing::found::{scene_named, track_named};
use llamatron_document::Document;
use llamatron_engine::realizer::SongRealizer;
use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::bars::TopBarPart;
use llamatron_model::commands::pending_object::SharedPending;
use llamatron_model::constants::tabs::{ABOUT, HELP_KEYS, MORE_GENERATORS};
use llamatron_model::file::constants::file_format::{SetSectionWords, SET_EXTENSIONS};
use llamatron_model::objects::ids::{SceneId, TrackId};
use llamatron_model::objects::track;
use llamatron_model::pages::lists::ListRowId;
use llamatron_model::pages::sound_tabs::part_tabs;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_playback::realtime::transport::LIVE_SETTLE;
use llamatron_playback::sound_spec::sound_seed;
use llamatron_session::input::key::Key;
use llamatron_song_writing::choices::WizardChoices;
use llamatron_song_writing::new_song::NewSong;
use llamatron_strings::errors::ERR_CANT_EXPORT_TITLE;
use llamatron_strings::labels::{MSG_ACTIVE_SONG_LABEL, MSG_NAME_LABEL};
use llamatron_strings::text::window::{ActionTitle, MSG_WINDOW_ADD_ROW, MSG_WINDOW_NEW_SONG_ROW};

use super::*;
use crate::description::arrange::{UiArrangeDescription, UiSceneRow};
use crate::description::subwindow::UiDropdownAnchor;
use crate::lights::{UiLightId, UiLightState};
use crate::testing::constants::{
    NEW_SONG, TEST_SCENE, TEST_SET, TEST_TRACK, UNDO_KEY, WINDOW_TESTS_FOLDER, WIZARD_SEED,
    WIZARD_SET,
};
use crate::testing::live_pages::with_every_generator;
use crate::testing::{
    click_inputs, click_moving_on, click_on, click_sidebar_row, held_stroke, item_names,
    key_stroke, press_on, test_window, UiDescriptionReader,
};
use crate::window::engine_request::FileChoice;
use crate::window::input::{
    UiChosenAction, UiChosenPath, UiHiddenButtons, UiKeyStroke, UiModifiers,
};

/// The keys this file presses, each by what it does here.
const OPEN_KEY: Key = Key::Control('o');
/// The mode whose list the sidebar's walks browse, its rows standing under no heading.
const BROWSED_MODE: SidebarMode = SidebarMode::Draws;

/// A key as the web engine sends it.
pub(super) fn key(key: Key) -> UiUserInput {
    UiUserInput::Key(key_stroke(key))
}

/// Arrange's upper-left cell is its first place, and names the current song: the one a set opens on, the one another
/// choice of Active song on the page the cell opens makes current, and after Undo the first again.
#[test]
fn arranges_upper_left_cell_is_its_first_place_and_names_the_current_song() {
    let mut reader = UiDescriptionReader::new();
    let corner = |reader: &UiDescriptionReader| {
        let Some(UiPageDescription::Arrange(arrange)) = reader.page() else {
            panic!("the window shows Arrange");
        };
        let first = arrange.places().first().map(|(_, place)| place.clone());
        assert_eq!(first, Some(Focus::Corner), "the upper-left cell is the first place");
        arrange.song_name.clone()
    };
    let first = corner(&reader);
    assert_eq!(first, reader.window().session.document.current_song_name());
    assert!(reader.click_place(&Focus::Corner, UiClickCount::Double), "the song's page opens");
    assert_eq!(reader.value(MSG_ACTIVE_SONG_LABEL), Some(first.as_str()));
    assert!(reader.click(MSG_ACTIVE_SONG_LABEL, UiClickCount::Double), "the songs drop down");
    assert!(reader.click_subwindow_row(MSG_WINDOW_NEW_SONG_ROW));
    assert!(reader.type_in_box(NEW_SONG));
    reader.press(Key::Enter);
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
    window.perform(key(Key::Down));
    window.perform(key(Key::Enter));
    let after = window.description();
    let page = after.page.expect("another page shows");
    assert_eq!(page.cursor(), window.describe_page().cursor());
    assert!(after.page_cursor.is_none());
}

#[test]
fn an_arrow_in_the_sidebars_list_sends_only_its_cursors_and_foot_where_they_now_stand() {
    let mut window = test_window();
    click_mode(&mut window, SidebarMode::Patterns);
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
    window.perform(key(Key::Down));
    let second = window.description().revision;
    assert!(second > first);
}

#[test]
fn escape_on_arrange_does_nothing_and_asks_the_engine_for_nothing() {
    let mut window = test_window();
    window.description();
    let asked = window.perform(key(Key::Escape));
    assert!(asked.is_empty());
    assert_eq!(window.session.navigation.trail().top().address, PageAddress::Arrange);
    assert!(window.description().page.is_none());
}

#[test]
fn enter_on_a_tracks_header_puts_its_page_on_the_trail_and_escape_takes_it_off() {
    let mut window = test_window();
    let track = track_id(&window, TEST_TRACK);
    window.session.navigation.trail_mut().top_mut().cursor =
        Some(Focus::TrackHeader { track, half: TrackHalf::Track });
    window.perform(key(Key::Enter));
    assert_eq!(
        window.session.navigation.trail().top().address,
        PageAddress::Track { track, half: TrackHalf::Track }
    );
    window.perform(key(Key::Escape));
    assert_eq!(window.session.navigation.trail().top().address, PageAddress::Arrange);
}

#[test]
fn escape_closes_one_page_and_back_to_arrange_every_page_over_arrange() {
    let mut window = test_window();
    let track = track_id(&window, TEST_TRACK);
    let scene = scene_id(&window, TEST_SCENE);
    let clip = PageAddress::Clip { track, scene };
    window.session.navigation.open(PageAddress::Track { track, half: TrackHalf::Track });
    window.session.navigation.open(clip.clone());
    window.session.navigation.open(PageAddress::Scene { scene });
    window.perform(key(Key::Escape));
    assert_eq!(window.session.navigation.trail().top().address, clip);
    window.perform(choose(Command::BackToArrange));
    assert_eq!(window.session.navigation.trail().top().address, PageAddress::Arrange);
}

/// The top bar the window describes now.
pub(super) fn top_bar(window: &mut UiWindow) -> UiTopBarDescription {
    window.described.top_bar = None;
    window.description().top_bar.expect("a top bar forgotten is described again")
}

/// The standing of the top bar's button for an action; none where the bar has no such button.
fn top_button(window: &mut UiWindow, action: Command) -> Option<Availability> {
    let bar = top_bar(window);
    let mut buttons = bar.arrange_buttons.iter().chain(&bar.buttons);
    buttons.find(|button| button.action == action).map(|button| button.availability)
}

/// The id of a track of the window's song, by the name a person sees it by.
pub(super) fn track_id(window: &UiWindow, name: &str) -> TrackId {
    track_named(window.session.document.song(), name).expect("the song has the track")
}

/// The id of a scene of the window's song, by the name a person sees it by.
pub(super) fn scene_id(window: &UiWindow, name: &str) -> SceneId {
    scene_named(window.session.document.song(), name).expect("the song has the scene")
}

/// A button pressed, or a menu item chosen.
pub(super) fn choose(action: Command) -> UiUserInput {
    UiUserInput::Action(UiChosenAction { action })
}

/// The song wizard's page on a new song of some choices.
fn new_song_address(choices: WizardChoices) -> PageAddress {
    PageAddress::Pending(History::new(SharedPending::new(NewSong::new(choices))))
}

/// The names of the rows of the dropdown open, and what it stands under; none where no dropdown is open.
fn dropdown(window: &UiWindow) -> Option<(Vec<String>, UiDropdownAnchor)> {
    let UiSubwindowDescription::Dropdown { anchor, list, .. } = &window.subwindow() else {
        return None;
    };
    Some((list.rows.iter().map(|row| row.name().to_string()).collect(), *anchor))
}

#[test]
fn the_top_bar_shows_the_sets_file_name_its_buttons_and_the_songs_button_in_order() {
    let mut window = test_window();
    let bar = top_bar(&mut window);
    assert_eq!(bar.set_name, "duck_blur.yml");
    let set: Vec<Command> = bar.set_buttons.iter().map(|button| button.action).collect();
    let gear = bar.set_buttons.iter().find(|button| button.action == Command::SetSettings);
    let gear_hint = crate::actions::hint(Command::SetSettings);
    assert!(gear_hint.starts_with(ActionTitle::FILE_SETTINGS), "{gear_hint}");
    assert_eq!(gear.map(|gear| gear.hint.as_str()), Some(gear_hint.as_str()));
    let expected =
        [Command::Open, Command::ImportMidi, Command::Save, Command::SetSettings, Command::Export];
    assert_eq!(set, expected);
    let wizard: Vec<Command> = bar.wizard_buttons.iter().map(|button| button.action).collect();
    assert_eq!(wizard, [Command::SongWizard]);
    assert_eq!(bar.song.name, window.session.document.current_song_name());
    let song_parts =
        [&bar.song.settings, &bar.song.songs].map(|part| part.as_ref().map(|b| b.action));
    assert_eq!(song_parts, [Some(Command::SongSettings), Some(Command::Songs)]);
    assert_eq!(bar.cursor, None, "the keys start on the page");
}

#[test]
fn the_top_bar_names_the_parts_that_leave_it_in_the_models_order_each_a_part_of_the_bar() {
    let mut window = test_window();
    let bar = top_bar(&mut window);
    let declared: Vec<Vec<TopBarPart>> =
        TOP_BAR_LEAVING.iter().map(|place| place.to_vec()).collect();
    assert_eq!(bar.leaving_order, declared);
    let on_the_bar: Vec<Command> = TOP_BAR_ORDER.iter().flat_map(|bar| bar.commands()).collect();
    let strays: Vec<&TopBarPart> = bar
        .leaving_order
        .iter()
        .flatten()
        .filter(|part| match part {
            TopBarPart::Stripe => false,
            TopBarPart::Button { command } => !on_the_bar.contains(command),
        })
        .collect();
    assert!(strays.is_empty(), "parts not on the top bar: {strays:?}");
    assert_eq!(bar.leaving_order.first().map(Vec::as_slice), Some([TopBarPart::Stripe].as_slice()));
}

#[test]
fn up_from_the_pages_top_gives_the_keys_to_the_top_bar_where_the_arrows_move_along_and_enter_presses(
) {
    let mut window = test_window();
    for _ in 0..window.describe_page().places().len() {
        window.perform(key(Key::Up));
    }
    let first = top_bar(&mut window).cursor;
    assert_eq!(first, Some(Command::BackToArrange), "the bar's first button first");
    let gear = window.top_bar_actions().iter().position(|id| *id == Command::SetSettings);
    for _ in 0..gear.unwrap_or_default() {
        window.perform(key(Key::Right));
    }
    assert_eq!(top_bar(&mut window).cursor, Some(Command::SetSettings));
    for action in [Command::Save, Command::ImportMidi, Command::Open] {
        window.perform(key(Key::Left));
        assert_eq!(top_bar(&mut window).cursor, Some(action));
    }
    for action in [Command::ImportMidi, Command::Save] {
        window.perform(key(Key::Right));
        assert_eq!(top_bar(&mut window).cursor, Some(action));
    }
    window.perform(key(Key::Down));
    assert_eq!(top_bar(&mut window).cursor, None, "Down gives the keys back to the page");
    window.perform(key(Key::Up));
    assert_eq!(
        top_bar(&mut window).cursor,
        Some(Command::Save),
        "Up returns to where the keys left"
    );
    window.perform(key(Key::Right));
    window.perform(key(Key::Enter));
    assert_eq!(*window.page_address(), PageAddress::SetFile);
    assert_eq!(window.key_scope(), KeyScope::Page, "the page opened takes the keys");
    window.perform(choose(Command::SetSettings));
    assert_eq!(
        *window.page_address(),
        PageAddress::Arrange,
        "the gear pressed again closes the page"
    );
}

/// The power button is only a cosmetic simulation (3402 A): on a set with unsaved changes it asks nothing and only
/// switches the box's look off, the page playing its shutdown.
#[test]
fn the_power_button_with_unsaved_changes_asks_nothing_and_switches_the_box_off() {
    let mut window = test_window();
    window.perform(choose(Command::InsertScene));
    assert!(window.session.document.is_dirty(), "the set has unsaved changes");
    assert_eq!(window.perform(choose(Command::Power)), Vec::new(), "the power button asks nothing");
    assert!(!window.has_subwindow(), "no question about saving opens");
    assert!(top_bar(&mut window).is_off, "the box switches off");
}

/// While the box is off, no key, click or other input the window gets switches it back on or changes anything: it
/// comes back only by the power button chosen again, which the page chooses on a person's key or click (the user,
/// where the box powered back up by itself).
#[test]
fn the_box_stays_off_under_every_input_but_the_power_button() {
    let mut window = test_window();
    window.perform(key(Key::Down));
    let place = window.describe_page();
    window.perform(choose(Command::Power));
    let target = window.describe_page().places().first().map(|(target, _)| *target);
    let (lines, columns) = (40, 100);
    let room = UiGlassRoom { lines, columns };
    let mut inputs =
        vec![key(Key::Down), key(Key::Enter), choose(Command::Quit), UiUserInput::Room(room)];
    inputs.extend(target.into_iter().flat_map(|target| click_inputs(target, UiClickCount::Single)));
    for input in inputs {
        assert_eq!(window.perform(input.clone()), Vec::new(), "{input:?} asks nothing");
        assert!(top_bar(&mut window).is_off, "{input:?} switches the box back on");
    }
    assert_eq!(window.describe_page(), place, "nothing changes while it is off");
}

/// The power button chosen while the box is off, as the page chooses it on a person's key or click, switches the box
/// back on with nothing lost: the window as it was, the set unchanged and still unsaved.
#[test]
fn a_key_or_a_click_brings_the_box_back_with_the_set_unchanged_and_still_unsaved() {
    let mut window = test_window();
    window.perform(choose(Command::InsertScene));
    window.perform(key(Key::Down));
    let place = window.describe_page();
    let set = window.session.document.setlist().clone();
    window.perform(choose(Command::Power));
    assert_eq!(
        window.perform(choose(Command::Power)),
        Vec::new(),
        "the box comes back asking nothing"
    );
    assert!(!top_bar(&mut window).is_off, "the box is back on");
    assert_eq!(window.describe_page(), place, "the window is as it was");
    assert_eq!(window.session.document.setlist(), &set, "the set is unchanged");
    assert!(window.session.document.is_dirty(), "the set is still unsaved");
}

/// The window's close button while the box is off closes as it always does, the box switched back on so that the
/// question about unsaved changes is seen.
#[test]
fn the_close_button_while_the_box_is_off_switches_it_on_and_asks_about_unsaved_changes() {
    let mut window = test_window();
    window.perform(choose(Command::InsertScene));
    window.perform(choose(Command::Power));
    assert_eq!(window.perform(UiUserInput::Closing), Vec::new(), "unsaved changes ask first");
    assert!(!top_bar(&mut window).is_off, "the box is on to show the question");
    assert!(window.has_subwindow(), "the question about unsaved changes opens");
}

#[test]
fn the_songs_button_drops_down_the_songs_by_name_then_add_under_the_songs_name() {
    let mut window = test_window();
    window.perform(choose(Command::Songs));
    let anchor = UiDropdownAnchor::SongButton;
    let songs = songs_by_name(window.session.document.setlist());
    let count = songs.len();
    let rows = [songs.clone(), vec![MSG_WINDOW_ADD_ROW.to_string()]].concat();
    assert_eq!(dropdown(&window), Some((rows, anchor)));
    for _ in 0..=count {
        window.perform(key(Key::Down));
    }
    window.perform(key(Key::Enter));
    window.perform(key(Key::Enter));
    let names = songs_by_name(window.session.document.setlist());
    assert_eq!(names.len(), count + 1, "the last row asks a song's name, OK adding it");
    let current = window.session.document.current_song_name().to_string();
    assert!(!songs.contains(&current), "the song added is current: {current}");
    assert_eq!(dropdown(&window), None);
}

#[test]
fn export_opens_a_dialog_of_the_export_menus_choices_whose_ok_space_or_enter_asks_for_its_folder() {
    let mut window = test_window();
    window.perform(choose(Command::Export));
    let UiSubwindowDescription::Open { look, buttons, .. } = window.subwindow() else {
        panic!("Export opens a dialog");
    };
    let UiPageDescription::List(list) = *look else { panic!("the dialog lists the exports") };
    assert_eq!(list.rows.len(), ExportKind::ALL.len());
    assert_eq!(list.chosen, None, "no export is marked chosen: only the cursor marks one");
    let actions: Vec<Command> = buttons.iter().map(|button| button.action).collect();
    assert_eq!(actions, [Command::ChooseInDialog, Command::Cancel]);
    window.perform(choose(Command::Cancel));
    assert!(!window.has_subwindow(), "Cancel closes the dialog");
    for (ok, export) in [(Key::Enter, 0), (Key::Space, 1)] {
        window.perform(choose(Command::Export));
        for _ in 0..export {
            window.perform(key(Key::Down));
        }
        assert_eq!(
            window.perform(key(ok)),
            [UiEngineRequest::ChooseFile(FileChoice::ExportFolder(ExportKind::ALL[export]))]
        );
        assert!(!window.has_subwindow(), "{ok:?} chooses and closes the dialog");
    }
}

/// Play lights the top bar's Play and Stop puts it out; Stop is lit while nothing plays, never grayed out.
#[test]
fn play_lights_the_top_bars_play_and_stop_puts_it_out() {
    let mut window = test_window();
    assert_eq!(top_button(&mut window, Command::Play), Some(Availability::Enabled));
    assert_eq!(top_button(&mut window, Command::Stop), Some(Availability::Enabled));
    window.perform(choose(Command::Play));
    assert_eq!(top_button(&mut window, Command::Play), Some(Availability::Active));
    window.perform(choose(Command::Stop));
    assert_eq!(top_button(&mut window, Command::Play), Some(Availability::Enabled));
}

/// Each Play draws a fresh seed, which the song's draws and its built-in synths' sound both take, so that Play, Stop
/// and Play again sound apart: the second play's seed is another, and the sound is given each play's own.
#[test]
fn each_play_draws_a_fresh_seed_that_its_draws_and_its_sound_take() {
    let mut window = test_window();
    let mut play_and_stop = || {
        window.perform(choose(Command::Play));
        let transport = window.session.playback.transport();
        let seeds = (transport.play_seed(), transport.sound_play_seed());
        window.perform(choose(Command::Stop));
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

#[test]
fn space_plays_on_arrange_and_stops_while_something_plays() {
    let mut window = test_window();
    window.perform(key(Key::Space));
    assert!(window.is_playing());
    window.perform(key(Key::Space));
    assert!(!window.is_playing());
}

/// While the song plays, Space away from Arrange and a scene's page does not stop it (2568 A); Space on Arrange does.
#[test]
fn space_on_a_tracks_page_leaves_the_song_playing() {
    let mut window = test_window();
    window.perform(key(Key::Space));
    assert!(window.is_playing());
    let track = track_id(&window, TEST_TRACK);
    window.session.navigation.open(PageAddress::Track { track, half: TrackHalf::Track });
    window.perform(key(Key::Space));
    assert!(window.is_playing(), "Space on a track's page leaves the song playing");
    window.perform(choose(Command::BackToArrange));
    window.perform(key(Key::Space));
    assert!(!window.is_playing(), "Space on Arrange stops it");
}

/// Back to Arrange is the top bar's first button on every page, greyed on Arrange and lit on every other page.
#[test]
fn back_to_arrange_is_the_top_bars_first_greyed_on_arrange_and_lit_elsewhere() {
    let mut window = test_window();
    let (track, scene) = (track_id(&window, TEST_TRACK), scene_id(&window, TEST_SCENE));
    let back = |window: &mut UiWindow| top_button(window, Command::BackToArrange);
    assert_eq!(back(&mut window), Some(Availability::Disabled));
    assert_eq!(window.top_bar_actions().first(), Some(&Command::BackToArrange));
    window.session.navigation.open(PageAddress::Track { track, half: TrackHalf::Track });
    assert_eq!(back(&mut window), Some(Availability::Active));
    window.session.navigation.open(PageAddress::Clip { track, scene });
    assert_eq!(back(&mut window), Some(Availability::Active));
}

#[test]
fn f1_opens_the_keys_list_and_escape_closes_it_before_the_page_under_it() {
    let mut window = test_window();
    let track = track_id(&window, TEST_TRACK);
    window.session.navigation.open(PageAddress::Track { track, half: TrackHalf::Track });
    window.perform(key(Key::F1));
    assert!(window.has_subwindow());
    window.perform(key(Key::Escape));
    assert!(!window.has_subwindow());
    assert_ne!(window.session.navigation.trail().top().address, PageAddress::Arrange);
    window.perform(key(Key::Escape));
    assert_eq!(window.session.navigation.trail().top().address, PageAddress::Arrange);
}

/// The keys list opened from any area, by F1 or the Keys button, closes by ESC, by F1 again, by the Keys button again
/// and by a click on the glass round it, leaving the page under it.
#[test]
fn the_keys_list_closes_every_way_from_every_area() {
    let keys_button = || UiUserInput::Action(UiChosenAction { action: Command::KeysList });
    let click_round = UiUserInput::Action(UiChosenAction { action: Command::Back });
    let closers = [key(Key::Escape), key(Key::F1), keys_button(), click_round];
    let regions = [KeyRegion::Page, KeyRegion::TopBar, KeyRegion::List, KeyRegion::Modes];
    for region in regions {
        let openers = [key(Key::F1), keys_button()].into_iter().cycle();
        for (opener, closer) in openers.zip(closers.clone()) {
            let mut window = test_window();
            let track = track_id(&window, TEST_TRACK);
            window.session.navigation.open(PageAddress::Track { track, half: TrackHalf::Track });
            window.perform(UiUserInput::Region(UiRegionClick { region }));
            window.perform(opener);
            assert!(window.has_subwindow(), "{region:?}");
            window.perform(closer.clone());
            assert!(!window.has_subwindow(), "{region:?} {closer:?}");
            assert_ne!(window.session.navigation.trail().top().address, PageAddress::Arrange);
        }
    }
}

/// A click on Play while the song plays stops it, as Space does; on a pattern's page, a click on Listen while it plays
/// stops it, as L does (2713 A).
#[test]
fn a_click_on_an_active_play_or_listen_button_stops_it() {
    let song = test_window().session.document.song().clone();
    let mut clips = song.scenes().iter().flat_map(|scene| scene.clip_slots());
    let pattern = clips.next().map(|(_, clip)| clip.first_pattern_name());
    let pattern = pattern.expect("the song plays a pattern");
    let pages = [PageAddress::Arrange, PageAddress::pattern(&pattern)];
    for (page, button) in pages.into_iter().zip([Command::Play, Command::Listen]) {
        let mut window = test_window();
        window.open(page);
        window.perform(choose(button));
        assert!(window.is_playing(), "{button:?} plays");
        assert_eq!(window.availability(button), Availability::Active, "{button:?} is on");
        window.perform(choose(button));
        assert!(!window.is_playing(), "a click on the active {button:?} stops it");
    }
}

/// A titled refusal shows in a dialog under its title with OK under its lines, which closes it as ESC does (2860 B),
/// and ENTER answers it by OK, as it answers every dialog.
#[test]
fn a_titled_refusal_closes_by_its_ok_and_by_enter() {
    let mut window = test_window();
    let problem = "the folder is not there".to_string();
    let refusal = Refused::shown(ERR_CANT_EXPORT_TITLE, vec![problem]);
    window.session.show_refusal(refusal.clone());
    let Some(UiSubwindowDescription::Open { buttons, .. }) = window.description().subwindow else {
        panic!("a titled refusal opens a dialog");
    };
    let actions: Vec<Command> = buttons.iter().map(|button| button.action).collect();
    assert_eq!(actions, [Command::CloseNotice], "OK alone stands under its lines");
    window.perform(choose(Command::CloseNotice));
    assert!(!window.has_subwindow(), "OK closes it");
    assert_eq!(window.dispatcher().command_for(Key::Enter), None, "ENTER is not OK once it closed");
    window.session.show_refusal(refusal);
    assert_eq!(window.dispatcher().command_for(Key::Enter), Some(Command::CloseNotice));
    window.perform(key(Key::Enter));
    assert!(!window.has_subwindow(), "ENTER closes it");
    assert!(window.session.notice().is_none(), "no notice is open");
}

/// Help closes as ESC does by a click outside it, on a row of the sidebar's list or on the page's caption, the row's
/// page left unshown; and by its X, the button in its upper right corner, Back's (2559).
#[test]
fn help_closes_by_a_click_outside_it_and_by_its_x() {
    let outside_row = |window: &UiWindow| {
        let row = window.sidebar().list.rows.first().map(|row| row.target);
        press_on(row.expect("the sidebar lists a row"), UiClickCount::Single)
    };
    let caption = UiUserInput::Region(UiRegionClick { region: KeyRegion::Page });
    let x = UiUserInput::Action(UiChosenAction { action: Command::Back });
    for closer in [None, Some(caption), Some(x)] {
        let mut window = test_window();
        let track = track_id(&window, TEST_TRACK);
        window.session.navigation.open(PageAddress::Track { track, half: TrackHalf::Track });
        window.perform(key(Key::F1));
        let Some(UiSubwindowDescription::Open { close_button, .. }) =
            window.description().subwindow
        else {
            panic!("F1 opens Help");
        };
        assert_eq!(close_button.map(|button| button.action), Some(Command::Back), "Help's X");
        let closer = closer.unwrap_or_else(|| outside_row(&window));
        window.perform(closer.clone());
        assert!(!window.has_subwindow(), "{closer:?} closes Help");
        assert_eq!(
            window.session.navigation.trail().top().address,
            PageAddress::Track { track, half: TrackHalf::Track }
        );
    }
}

#[test]
fn open_and_an_export_ask_the_engine_for_its_chooser() {
    let mut window = test_window();
    let control_o = key(OPEN_KEY);
    let open = FileChoice::Open { folder: None, extension: SET_EXTENSIONS[0] };
    assert_eq!(window.perform(control_o), [UiEngineRequest::ChooseFile(open)]);
    let wav = window.perform(choose(Command::ExportWav));
    assert_eq!(wav, [UiEngineRequest::ChooseFile(FileChoice::ExportFolder(ExportKind::Wav))]);
    assert_eq!(window.perform(key(Key::F3)), Vec::new(), "F3 opens Help on About");
    let Some(UiSubwindowDescription::Open { title, tabs, .. }) = window.description().subwindow
    else {
        panic!("F3 opens Help");
    };
    assert_eq!(title, ActionTitle::HELP);
    let chosen = tabs.labels.iter().find(|tab| tab.is_chosen).and_then(|tab| tab.name);
    assert_eq!(chosen, Some(ABOUT));
    window.perform(key(Key::Left));
    let Some(UiSubwindowDescription::Open { tabs, .. }) = window.description().subwindow else {
        panic!("Help stays open");
    };
    let chosen = tabs.labels.iter().find(|tab| tab.is_chosen).and_then(|tab| tab.name);
    assert_eq!(chosen, Some(HELP_KEYS), "Left shows the keys");
    window.perform(key(Key::F1));
    assert!(!window.has_subwindow(), "F1 closes Help");
}

/// Once a set file is chosen through Open, Open's chooser starts next in that set's folder, taking only a set file;
/// before any is, it starts where the system starts it (the test above).
#[test]
fn open_starts_in_the_folder_of_the_set_last_opened() {
    let mut window = test_window();
    window.perform(UiUserInput::Chosen(UiChosenPath { path: Some(TEST_SET.to_string()) }));
    let folder = std::path::Path::new(TEST_SET).parent().map(std::path::Path::to_path_buf);
    let open = FileChoice::Open { folder, extension: SET_EXTENSIONS[0] };
    assert_eq!(window.perform(key(OPEN_KEY)), [UiEngineRequest::ChooseFile(open)]);
}

/// The same key held down: the web engine's repeat of it.
fn held(key: Key) -> UiUserInput {
    UiUserInput::Key(held_stroke(key))
}

#[test]
fn the_arrows_cross_between_the_glass_and_the_sidebar_where_a_held_one_stops_at_the_edge() {
    let mut window = test_window();
    window.perform(held(Key::Left));
    assert_eq!(window.key_scope(), KeyScope::Page, "a held Left stops at the glass's edge");
    window.perform(key(Key::Left));
    assert_eq!(
        window.key_scope(),
        KeyScope::SidebarList,
        "Left past the glass goes to the sidebar's list"
    );
    for _ in [KeyRegion::List, KeyRegion::Filter] {
        window.perform(key(Key::Up));
    }
    assert!(window.is_on_mode_icons(), "Up from the list's top passes the filter box");
    for _ in 1..MODES_A_ROW {
        window.perform(key(Key::Right));
    }
    assert!(window.is_on_mode_icons(), "Right moves along the icons' row");
    window.perform(key(Key::Right));
    assert_eq!(
        window.session.navigation.region(),
        KeyRegion::TopBar,
        "Right past the row's end goes to the top bar"
    );
    assert_eq!(window.top_bar_action(), window.top_bar_actions().first().copied());
    window.perform(key(Key::Left));
    assert!(window.is_on_mode_icons(), "Left from the top bar's first comes back to the icons");
    for _ in 1..MODES_A_ROW {
        window.perform(key(Key::Left));
    }
    assert_eq!(window.description().sidebar.map(|sidebar| sidebar.mode_cursor), Some(0));
    window.perform(key(Key::Right));
    window.perform(key(Key::Enter));
    let chosen = || window.sidebar().modes.iter().position(|mode| mode.is_chosen);
    assert_eq!(chosen(), Some(1), "ENTER shows the mode of the icon under the cursor");
    assert_eq!(window.key_scope(), KeyScope::SidebarList);
}

/// The Control keys that choose the sidebar's modes, in their icons' order, and the one that goes back to Arrange
/// (3104 A).
pub(super) const MODE_KEYS: [Key; 6] = [
    Key::Control('p'),
    Key::Control('l'),
    Key::Control('m'),
    Key::Control('d'),
    Key::Control('g'),
    Key::Control('r'),
];
pub(super) const ARRANGE_KEY: Key = Key::Control('a');

/// The sidebar's modes stand Patterns first, shown as the window opens, then Scales, Mixers, Draws, Generators and
/// Grooves last (the user, 2026-12-14), Ctrl+P, L, M, D, G and R choosing them in that order.
#[test]
fn patterns_stand_first_and_show_as_the_window_opens_and_the_control_keys_follow_the_modes_order() {
    let mut window = test_window();
    let order = [
        SidebarMode::Patterns,
        SidebarMode::Scales,
        SidebarMode::Mixers,
        SidebarMode::Draws,
        SidebarMode::Generators,
        SidebarMode::Grooves,
    ];
    assert_eq!(window.modes(), order);
    assert_eq!(window.shown_mode(), SidebarMode::Patterns);
    assert_eq!(window.mode_cursor(), 0, "the icons' cursor starts on the mode shown");
    for (pressed, mode) in MODE_KEYS.iter().zip(order).rev() {
        window.perform(key(*pressed));
        assert_eq!(window.shown_mode(), mode, "{pressed:?}");
    }
}

/// Every mode's Control key shows its mode from the sidebar's list, the keys staying there, and `[` and `]` then step a
/// mode, stopping at the ends.
#[test]
fn a_control_key_chooses_its_icons_mode_from_the_list_and_the_brackets_step_a_mode() {
    let mut window = test_window();
    let chosen = |window: &UiWindow| window.sidebar().modes.iter().position(|mode| mode.is_chosen);
    let (first, third) = (0, 2);
    window.perform(UiUserInput::Region(UiRegionClick { region: KeyRegion::List }));
    for (at, pressed) in MODE_KEYS.iter().enumerate() {
        window.perform(key(*pressed));
        assert_eq!(chosen(&window), Some(at), "{pressed:?} in the list");
        assert_eq!(window.key_scope(), KeyScope::SidebarList, "{pressed:?} leaves the keys there");
    }
    window.perform(key(MODE_KEYS[third]));
    window.perform(key(Key::Character(']')));
    assert_eq!(chosen(&window), Some(third + 1));
    window.perform(key(MODE_KEYS[first]));
    window.perform(key(Key::Character('[')));
    assert_eq!(chosen(&window), Some(first), "[ stops at the first mode");
}

/// A window just opened shows the first mode, and `]` in its list shows the second.
#[test]
fn the_first_right_bracket_in_a_window_just_opened_shows_the_second_mode() {
    let mut reader = UiDescriptionReader::new();
    reader.send(UiUserInput::Region(UiRegionClick { region: KeyRegion::List }));
    reader.press(Key::Character(']'));
    let sidebar = reader.sidebar().expect("the sidebar");
    assert_eq!(sidebar.modes.iter().position(|mode| mode.is_chosen), Some(1));
}

/// On a settings page, with the cursor on its field, every mode's Control key shows its mode and leaves the page shown,
/// and Ctrl+A goes back to Arrange.
#[test]
fn a_control_key_chooses_a_mode_from_a_settings_page_and_ctrl_a_goes_back_to_arrange() {
    let mut window = test_window();
    window.perform(choose(Command::SongSettings));
    let page = window.page_address().clone();
    assert_ne!(page, PageAddress::Arrange, "the song's settings page is open");
    for (pressed, mode) in MODE_KEYS.iter().zip(window.modes()) {
        window.perform(key(*pressed));
        assert_eq!(window.shown_mode(), mode, "{pressed:?}");
        assert_eq!(*window.page_address(), page, "{pressed:?} leaves the page shown");
    }
    window.perform(key(ARRANGE_KEY));
    assert_eq!(*window.page_address(), PageAddress::Arrange, "Ctrl+A goes back to Arrange");
}

/// A letter is never a mode's key: P with Caps Lock on, which the web engine sends as a capital with no Shift, and P
/// with Shift, leave the mode shown as it was.
#[test]
fn p_with_caps_lock_or_shift_never_chooses_patterns() {
    let mut window = test_window();
    window.perform(key(MODE_KEYS[1]));
    window.perform(UiUserInput::Region(UiRegionClick { region: KeyRegion::List }));
    let scales = window.shown_mode();
    let capital = "P".to_string();
    let shift = UiModifiers { shift: true, ..UiModifiers::default() };
    for modifiers in [UiModifiers::default(), shift] {
        window.perform(UiUserInput::Key(UiKeyStroke {
            key: capital.clone(),
            modifiers,
            is_held: false,
        }));
        assert_eq!(window.shown_mode(), scales, "{capital} with {modifiers:?}");
    }
}

#[test]
fn a_greyed_action_chosen_does_nothing() {
    let mut window = test_window();
    window.perform(choose(Command::Stop));
    window.perform(choose(Command::Play));
    assert!(window.is_playing());
    assert_eq!(window.perform(choose(Command::SceneView)), Vec::new());
}

/// The confirmation open: its title, its box's text where it has one, and the answer under the keys' cursor.
fn confirmation(window: &UiWindow) -> Option<(String, Option<String>, Option<Command>)> {
    let UiSubwindowDescription::Open { title, text_box, button_cursor, .. } = &window.subwindow()
    else {
        return None;
    };
    Some((title.clone(), text_box.as_ref().map(|text_box| text_box.text.clone()), *button_cursor))
}

/// Delete chosen on the set's page's Song tab, the keys on the page, stands for the current song: it refuses the set's
/// last song in the status, and asks first, NO doing nothing. The sidebar's foot's Delete is its list's row's, never
/// the page's song (5103).
#[test]
fn delete_on_a_songs_page_asks_first_and_refuses_the_last_song() {
    let mut window = test_window();
    window.perform(choose(Command::SongSettings));
    let foots_delete_is_the_rows = |window: &mut UiWindow| {
        let row_deletes = window.offers_on(window.list_row_item(), ListActionKind::Delete);
        window.described.sidebar = None;
        window.description().sidebar.is_some_and(|sidebar| {
            sidebar.buttons.iter().any(|button| button.action == Command::Delete) == row_deletes
        })
    };
    assert!(foots_delete_is_the_rows(&mut window), "the foot's Delete stands for the list's row");
    window.perform(choose(Command::Delete));
    assert_eq!(window.session.document.setlist().song_names().len(), 1, "the set holds one song");
    let is_refused = window.session.status().is_refusal && !window.has_subwindow();
    assert!(is_refused, "the last song is refused in the status");
    window.add_song();
    type_and_answer(&mut window, TEST_TRACK);
    window.perform(choose(Command::SongSettings));
    let song = window.session.document.current_song_name().to_string();
    window.perform(choose(Command::Delete));
    let (title, text, cursor) = confirmation(&window).expect("Delete asks first");
    assert!(title.contains(&song), "{title} names the song");
    assert_eq!((text, cursor), (None, Some(Command::Yes)));
    window.perform(key(Key::Right));
    assert_eq!(confirmation(&window).and_then(|(_, _, cursor)| cursor), Some(Command::No));
    window.perform(key(Key::Enter));
    let is_refused = !window.has_subwindow() && window.session.status().text.is_empty();
    assert!(is_refused, "NO refuses and does nothing");
    assert!(window.session.document.setlist().song(&song).is_some(), "the song stays");
}

/// The program's window opens on the set named, Arrange showing its song's scenes, and on a new set where none is
/// named; a set that is not there is refused with its path.
#[test]
fn the_window_opens_on_the_set_named_and_else_on_a_new_set() {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(WINDOW_TESTS_FOLDER).join(WIZARD_SET);
    let mut saved = fixtures::wizard_song(fixtures::arena_rock(), WIZARD_SEED);
    saved.save(&path).expect("the set saves");
    for (path, held) in [(Some(path.as_path()), saved), (None, fixtures::empty_set())] {
        let mut window = UiWindow::on_set(path).expect("the set opens");
        let Some(UiPageDescription::Arrange(arrange)) = window.description().page else {
            panic!("the window opens on Arrange");
        };
        let names: Vec<String> = arrange.scenes.iter().map(|row| row.header.name.clone()).collect();
        let song = held.song();
        let held: Vec<String> = (0..song.scenes().len()).map(|at| song.scene_name(at)).collect();
        assert_eq!(names, held);
    }
    let missing = std::path::Path::new(WIZARD_SET);
    let opened = UiWindow::on_set(Some(missing));
    assert!(opened.is_err_and(|refusal| refusal.to_string().contains(WIZARD_SET)));
}

/// The window on the wizard's song, which every test of playing plays silently, and Arrange as it shows it.
fn wizard_window() -> (UiWindow, UiArrangeDescription) {
    let document = fixtures::wizard_song(fixtures::arena_rock(), WIZARD_SEED);
    let mut window = UiWindow::new(SetSession::new(document));
    let Some(UiPageDescription::Arrange(arrange)) = window.description().page else {
        panic!("the window opens on Arrange");
    };
    (window, *arrange)
}

/// A light's state in the window's report now.
fn light_state(window: &UiWindow, light: UiLightId) -> Option<UiLightState> {
    let report = window.lights();
    report.lights.iter().find(|reading| reading.light == light).map(|reading| reading.state)
}

/// How long a test of playing waits for a light, step by step on its clock: a second in all.
pub(super) const WAIT_STEP: Duration = Duration::from_millis(10);
pub(super) const WAIT_STEPS: usize = 100;

/// Tick the window, as its thread does between inputs, the clock it plays on moved on before each, until a light comes
/// to a state; whether it came within a second.
fn wait_for_light(
    (window, clock): (&mut UiWindow, &TestClock),
    light: UiLightId,
    state: UiLightState,
) -> bool {
    for _ in 0..WAIT_STEPS {
        if light_state(window, light) == Some(state) {
            return true;
        }
        clock.advance(WAIT_STEP);
        window.tick();
    }
    false
}

/// The window's ticks after the set has stayed unchanged for the settle, the clock it plays on standing still.
pub(super) fn settle(window: &mut UiWindow) {
    window.tick();
    std::thread::sleep(LIVE_SETTLE);
    window.tick();
}

/// The lights of a row of Arrange: its scene's, then each clip's.
fn row_lights(row: &UiSceneRow) -> Vec<UiLightId> {
    let clips = row.cells.iter().filter_map(|cell| cell.clip.as_ref()).map(|clip| clip.light);
    std::iter::once(row.header.light).chain(clips).collect()
}

/// Space on a scene plays the song from it: its light is queued to start or plays at once, then plays with its clips,
/// and the clock moves from the song's length to where the song is, the status saying nothing of where it plays from;
/// Space again stops it, every light put out and the status saying so.
#[test]
fn space_on_a_scene_plays_the_song_from_it_lights_it_and_space_again_stops_it() {
    let (mut window, arrange) = wizard_window();
    let clock = TestClock::default();
    window.session.playback.use_test_clock(&clock);
    let row = &arrange.scenes[1];
    let stopped = window.lights();
    let lit = row_lights(row);
    assert!(lit.iter().all(|light| light_state(&window, *light) == Some(UiLightState::Stopped)));
    window.session.navigation.trail_mut().top_mut().cursor =
        Some(Focus::SceneHeader(row.header.id));
    window.perform(key(Key::Space));
    assert!(!window.session.status().is_refusal, "{}", window.session.status().text);
    assert!(
        window.session.status().text.is_empty(),
        "the strip says nothing of a scene started at once"
    );
    assert!(window.is_playing());
    let starting = [UiLightState::QueuedToStart, UiLightState::Playing].map(Some);
    assert!(starting.contains(&light_state(&window, row.header.light)));
    assert!(wait_for_light((&mut window, &clock), row.header.light, UiLightState::Playing));
    let playing =
        lit.iter().filter(|light| light_state(&window, **light) == Some(UiLightState::Playing));
    assert!(playing.count() > 1, "the scene's clips play with it");
    let first = arrange.scenes[0].header.light;
    assert_eq!(light_state(&window, first), Some(UiLightState::Stopped));
    assert_ne!(window.lights().clock_text, stopped.clock_text);
    window.perform(key(Key::Space));
    assert!(!window.is_playing());
    assert!(lit.iter().all(|light| light_state(&window, *light) == Some(UiLightState::Stopped)));
    assert_eq!(window.session.status().text, llamatron_strings::text::messages::MSG_STOPPED);
    assert_eq!(window.lights().clock_text, stopped.clock_text);
}

/// Where a light's box's play head stands across the box in the window's report now, if it stands anywhere.
fn light_play_head(window: &UiWindow, light: UiLightId) -> Option<f64> {
    let report = window.lights();
    report
        .lights
        .iter()
        .find(|reading| reading.light == light)
        .and_then(|reading| reading.play_head)
}

/// The play head sweeps across the playing scene's header and each playing clip, standing between a box's left edge
/// and its right, and stands nowhere on a scene that does not play; Stop takes every play head away.
#[test]
fn a_playing_scene_and_its_playing_clips_carry_a_play_head_across_their_boxes() {
    let (mut window, arrange) = wizard_window();
    let clock = TestClock::default();
    window.session.playback.use_test_clock(&clock);
    let row = &arrange.scenes[1];
    let lit = row_lights(row);
    window.session.navigation.trail_mut().top_mut().cursor =
        Some(Focus::SceneHeader(row.header.id));
    window.perform(key(Key::Space));
    assert!(wait_for_light((&mut window, &clock), row.header.light, UiLightState::Playing));
    let across = 0.0..=1.0;
    let playing: Vec<UiLightId> = lit
        .iter()
        .copied()
        .filter(|light| light_state(&window, *light) == Some(UiLightState::Playing))
        .collect();
    assert!(playing.len() > 1, "the scene's clips play with it");
    for light in playing {
        let at = light_play_head(&window, light).expect("a playing box's play head");
        assert!(across.contains(&at), "{at} lies across its box");
    }
    let first = arrange.scenes[0].header.light;
    assert_eq!(light_play_head(&window, first), None, "a scene that does not play has none");
    window.perform(key(Key::Space));
    assert!(
        lit.iter().all(|light| light_play_head(&window, *light).is_none()),
        "Stop takes them away"
    );
}

/// Play on a clip plays it alone: its light plays while the other clips of its scene stay out, its scene's light
/// playing with it; Silence stops it.
#[test]
fn play_on_a_clip_plays_it_alone_and_silence_stops_it() {
    let (mut window, arrange) = wizard_window();
    let clock = TestClock::default();
    window.session.playback.use_test_clock(&clock);
    let row = &arrange.scenes[0];
    let (header, clip) = arrange
        .tracks()
        .zip(&row.cells)
        .find_map(|(header, cell)| Some((header, cell.clip.as_ref()?)))
        .expect("the first scene holds a clip");
    let place = Focus::Clip { track: header.id, scene: row.header.id };
    window.session.navigation.trail_mut().top_mut().cursor = Some(place);
    window.perform(choose(Command::Play));
    assert!(!window.session.status().is_refusal, "{}", window.session.status().text);
    assert!(wait_for_light((&mut window, &clock), clip.light, UiLightState::Playing));
    let mut others = row_lights(row).into_iter().skip(1).filter(|light| *light != clip.light);
    assert!(others.all(|light| light_state(&window, light) == Some(UiLightState::Stopped)));
    window.perform(choose(Command::Silence));
    assert!(!window.is_playing());
    assert!(!window.session.status().text.is_empty(), "Silence says what it silenced");
}

/// A muted track's light is muted and a soloed one's soloed, whether or not anything plays.
#[test]
fn a_muted_track_and_a_soloed_track_light_so() {
    let mut document = fixtures::wizard_song(fixtures::arena_rock(), WIZARD_SEED);
    let song = document.current_song_name().to_string();
    let tracks = document.song().track_ids();
    let (muted, soloed) = (tracks[0], tracks[1]);
    document.change_set(|setlist| {
        let held = setlist.song_mut(&song).expect("the current song");
        for (track, setting) in [(muted, &track::MUTE), (soloed, &track::SOLO)] {
            let changed = held.track_mut(track).map(|track| track.set(setting, Some(true)));
            assert!(changed.is_some_and(|changed| changed.is_ok()));
        }
    });
    let mut window = UiWindow::new(SetSession::new(document));
    let Some(UiPageDescription::Arrange(arrange)) = window.description().page else {
        panic!("the window opens on Arrange");
    };
    let light =
        |id: TrackId| arrange.tracks().find(|track| track.id == id).map(|track| track.light);
    let state = |id: TrackId| light(id).and_then(|light| light_state(&window, light));
    assert_eq!(state(muted), Some(UiLightState::Muted));
    assert_eq!(state(soloed), Some(UiLightState::Soloed));
}

/// Where nothing can play, Play is refused in a dialog under the refusal's title, its reason a line of it (1810 A), and
/// nothing plays.
#[test]
fn play_where_nothing_can_play_is_refused_in_a_dialog() {
    let mut document = fixtures::empty_set();
    let song = document.current_song_name().to_string();
    let tracks = document.song().track_ids();
    document.change_set(|setlist| {
        let held = setlist.song_mut(&song).expect("the current song");
        for track in tracks {
            held.remove_track(track);
        }
    });
    let mut window = UiWindow::new(SetSession::new(document));
    window.perform(choose(Command::Play));
    let UiSubwindowDescription::Open { title, .. } = &window.subwindow() else {
        panic!("a dialog says why nothing plays");
    };
    assert_eq!(title, llamatron_strings::text::errors::ERR_NO_INSTRUMENTS_TITLE);
    let reason = llamatron_strings::text::errors::ERR_ADD_INSTRUMENT_FIRST;
    assert_eq!(crate::testing::subwindow_rows(&window.subwindow()), vec![reason.to_string()]);
    assert!(!window.is_playing());
}

/// The window's set with every scale taken out of it, the song and its scenes left naming theirs, so that the song
/// cannot be played into clips; the plain reason its render gives, as WAV export says it.
pub(super) fn without_its_scales(window: &mut UiWindow) -> String {
    let scales = window.session.document.setlist().names_of(SetSectionWords::SCALES);
    window.session.document.change_set(|set| {
        for scale in &scales {
            set.remove_item(SetSectionWords::SCALES, scale).expect("a scale of the set");
        }
    });
    let document = &window.session.document;
    let render = SongRealizer::new(document.setlist(), document.song(), None).render();
    render.err().expect("a song whose clip has no pattern is refused").to_string()
}

/// Where the song cannot be played into clips, Play is refused in a dialog under "Cannot play" whose line is the plain
/// reason, as WAV export gives it, never the error's own form (3916 A); nothing plays.
#[test]
fn play_where_the_song_cannot_be_played_shows_the_plain_reason() {
    let mut window = test_window();
    let reason = without_its_scales(&mut window);
    window.perform(choose(Command::Play));
    let UiSubwindowDescription::Open { title, .. } = &window.subwindow() else {
        panic!("a dialog says why the song cannot play");
    };
    assert_eq!(title, llamatron_strings::text::errors::ERR_CANT_PLAY_TITLE);
    assert_eq!(crate::testing::subwindow_rows(&window.subwindow()), vec![reason]);
    assert!(!window.is_playing());
}

/// The sidebar's mode chosen by a click on its icon.
fn click_mode(window: &mut UiWindow, mode: SidebarMode) {
    let modes = window.sidebar().modes.clone();
    let target =
        modes.iter().find(|shown| shown.id == mode).expect("the sidebar has the mode").target;
    click(window, target);
}

/// A single click with the main button on a target.
fn click(window: &mut UiWindow, target: UiTargetId) {
    click_on(window, target, UiClickCount::Single);
}

/// A text typed into the box of the dialog open and answered by ENTER, as a person answers it.
pub(crate) fn type_and_answer(window: &mut UiWindow, text: &str) {
    let UiSubwindowDescription::Open { text_box: Some(text_box), .. } = &window.subwindow() else {
        panic!("no dialog with a box is open: {:?}", window.subwindow());
    };
    let target = text_box.target;
    window.perform(UiUserInput::Text(UiTextEntry { target, text: text.to_string() }));
    window.perform(UiUserInput::Key(key_stroke(Key::Enter)));
}

/// The mode the browsing tests walk shown, and its rows' names: a list of rows alone, no group heading among them.
fn browsed_rows(window: &mut UiWindow) -> Vec<String> {
    click_mode(window, BROWSED_MODE);
    item_names(&window.sidebar().list)
}

/// The Patterns mode shown, and its patterns' names.
fn pattern_rows(window: &mut UiWindow) -> Vec<String> {
    click_mode(window, SidebarMode::Patterns);
    item_names(&window.sidebar().list)
}

/// The name of the row the sidebar's list draws chosen, as the page shows it; none where it draws none.
fn drawn_row(window: &mut UiWindow) -> Option<String> {
    window.described.sidebar = None;
    let list = window.description().sidebar?.list;
    let row = list.rows.iter().find(|row| Some(row.target) == list.cursor)?;
    Some(row.name().to_string())
}

fn pattern_page(name: &str) -> PageAddress {
    PageAddress::Item { mode: SidebarMode::Patterns, name: name.to_string() }
}

/// The page a row of the mode the browsing tests walk opens.
fn browsed_page(name: &str) -> PageAddress {
    PageAddress::Item { mode: BROWSED_MODE, name: name.to_string() }
}

#[test]
fn a_single_click_on_a_sidebar_row_shows_its_page_drawn_chosen_the_keys_staying_on_the_list() {
    let mut window = test_window();
    let rows = pattern_rows(&mut window);
    let second = &rows[1];
    click_sidebar_row(&mut window, second);
    assert_eq!(window.session.navigation.trail().top().address, pattern_page(second));
    assert_eq!(drawn_row(&mut window).as_ref(), Some(second));
    assert_eq!(window.key_scope(), KeyScope::SidebarList, "the keys stay on the list");
}

/// Clicks following quickly on one pattern's row after another, the pointer moving a little on each row before it is
/// let go: each click opens the pattern clicked on.
#[test]
fn quick_clicks_on_one_sidebar_row_after_another_each_open_the_row_clicked() {
    let mut window = test_window();
    let rows = pattern_rows(&mut window);
    for name in rows.iter().take(QUICK_CLICKS) {
        let sidebar = window.sidebar();
        let target = sidebar.list.rows.iter().find(|row| row.name() == name).map(|row| row.target);
        for input in click_moving_on(target.expect("the sidebar's list shows the row")) {
            window.perform(input);
        }
        assert_eq!(window.session.navigation.trail().top().address, pattern_page(name));
    }
}

/// How many rows the quick clicks go over.
const QUICK_CLICKS: usize = 3;

/// The name of the row the sidebar's list marks with its dot as the one whose page is open; none where it marks none.
fn dotted_row(window: &mut UiWindow) -> Option<String> {
    window.described.sidebar = None;
    let list = window.description().sidebar?.list;
    let row = list.rows.iter().find(|row| Some(row.target) == list.chosen)?;
    Some(row.name().to_string())
}

/// The dot marks the pattern open on the page while the list's cursor stands on its row, and still marks it when the
/// cursor stands on another row, the page left as it is.
#[test]
fn the_sidebars_dot_marks_the_open_patterns_row_wherever_the_cursor_stands() {
    let mut window = test_window();
    let rows = pattern_rows(&mut window);
    let last = rows.last().expect("the tests' set has patterns");
    click_sidebar_row(&mut window, last);
    assert_eq!(drawn_row(&mut window).as_ref(), Some(last), "the cursor is on the open pattern");
    assert_eq!(dotted_row(&mut window).as_ref(), Some(last), "its dot marks it");
    let first = rows.first().expect("the tests' set has patterns");
    window.session.navigation.sidebar_mut().cursor = Some(Focus::Row(ListRowId::new(first)));
    assert_eq!(drawn_row(&mut window).as_ref(), Some(first), "the cursor is on another row");
    assert_eq!(window.session.navigation.trail().top().address, pattern_page(last));
    assert_eq!(dotted_row(&mut window).as_ref(), Some(last), "the open pattern keeps its dot");
}

#[test]
fn after_a_mode_changes_no_row_is_drawn_chosen_until_down_chooses_the_first_and_shows_it() {
    let mut window = test_window();
    let rows = browsed_rows(&mut window);
    window.perform(UiUserInput::Region(UiRegionClick { region: KeyRegion::List }));
    assert_eq!(drawn_row(&mut window), None, "a mode just chosen draws no row chosen");
    window.perform(key(Key::Down));
    assert_eq!(window.session.navigation.trail().top().address, browsed_page(&rows[0]));
    assert_eq!(drawn_row(&mut window).as_ref(), rows.first());
    click_mode(&mut window, SidebarMode::Scales);
    assert_eq!(drawn_row(&mut window), None, "a new mode draws no row chosen");
    click_mode(&mut window, BROWSED_MODE);
    assert_eq!(drawn_row(&mut window), None, "coming back draws none either");
}

#[test]
fn up_and_down_on_the_sidebars_list_show_each_rows_page_in_place_of_the_last() {
    let mut window = test_window();
    let rows = browsed_rows(&mut window);
    window.perform(UiUserInput::Region(UiRegionClick { region: KeyRegion::List }));
    let walked = 3;
    for row in &rows[..walked] {
        window.perform(key(Key::Down));
        assert_eq!(window.session.navigation.trail().top().address, browsed_page(row));
        assert_eq!(drawn_row(&mut window).as_ref(), Some(row));
    }
    window.perform(key(Key::Up));
    assert_eq!(window.session.navigation.trail().top().address, browsed_page(&rows[1]));
    assert_eq!(window.key_scope(), KeyScope::SidebarList);
    window.perform(key(Key::Escape));
    assert_eq!(
        window.session.navigation.trail().top().address,
        PageAddress::Arrange,
        "browsing leaves one page open"
    );
}

/// The most presses any walk below takes to reach an edge.
const PRESSES_TO_AN_EDGE: usize = 60;

/// Press a key until the keys reach a region, at most to an edge's presses; whether they did.
fn press_until(window: &mut UiWindow, pressed: Key, region: KeyRegion) -> bool {
    for _ in 0..PRESSES_TO_AN_EDGE {
        if window.session.navigation.region() == region {
            return true;
        }
        window.perform(key(pressed));
    }
    window.session.navigation.region() == region
}

/// The bar's buttons the cursor stands on, pressing Left to the bar's first, Right back onto it where Left went on
/// past it to the mode keys, and then Right to its last.
fn walked_along(window: &mut UiWindow, region: KeyRegion) -> Vec<Command> {
    for _ in 0..PRESSES_TO_AN_EDGE {
        window.perform(key(Key::Left));
    }
    press_until(window, Key::Right, region);
    let mut walked = Vec::new();
    for _ in 0..window.bar_actions(region).len() {
        walked.extend(window.bar_action(region));
        if walked.len() < window.bar_actions(region).len() {
            window.perform(key(Key::Right));
        }
    }
    walked
}

/// The whole window by the arrows alone: Up from the glass's top reaches the top bar; Left and Right reach every
/// top-bar button, the power key last, and Left from the first goes on to the sidebar's mode keys at the bar's left;
/// Down from the bar goes to the glass, Down from the mode keys to the sidebar's list, and Up from the list's top back
/// to the mode keys. Down off the end of a sidebar list reaches its foot's buttons, Left and Right reach each, Right
/// from the last goes to the glass, Left from the glass's edge comes back to the foot, and Up from the foot goes back
/// to the list.
#[test]
fn the_arrows_reach_every_top_bar_button_every_foot_button_and_both_panels() {
    let mut window = test_window();
    assert!(press_until(&mut window, Key::Up, KeyRegion::TopBar), "Up from the glass");
    let along = walked_along(&mut window, KeyRegion::TopBar);
    assert_eq!(along, window.top_bar_actions(), "Left and Right reach every top-bar button");
    assert_eq!(window.top_bar_action(), Some(Command::Power), "the power key is the bar's last");
    window.perform(key(Key::Down));
    assert_eq!(
        window.session.navigation.region(),
        KeyRegion::Page,
        "Down from the bar goes to the glass"
    );
    assert!(press_until(&mut window, Key::Up, KeyRegion::TopBar));
    assert!(press_until(&mut window, Key::Left, KeyRegion::Modes), "Left past the bar's first");
    window.perform(key(Key::Down));
    assert_eq!(
        window.session.navigation.region(),
        KeyRegion::List,
        "Down from the mode keys goes to the list"
    );
    assert!(press_until(&mut window, Key::Up, KeyRegion::Modes), "Up from the list's top");

    let patterns = window.modes().iter().position(|mode| *mode == SidebarMode::Patterns);
    window.choose_icon(patterns.expect("a Patterns mode"));
    assert!(press_until(&mut window, Key::Down, KeyRegion::Foot), "Down off the list's end");
    let foot = walked_along(&mut window, KeyRegion::Foot);
    assert_eq!(foot, window.bar_actions(KeyRegion::Foot), "Left and Right reach every foot button");
    let described = window.description().sidebar.and_then(|sidebar| sidebar.foot_cursor);
    assert_eq!(described, foot.last().copied(), "the foot's cursor is described");
    window.perform(key(Key::Right));
    assert_eq!(
        window.session.navigation.region(),
        KeyRegion::Page,
        "Right from the foot's last button"
    );
    assert!(press_until(&mut window, Key::Left, KeyRegion::Foot), "Left from the glass's edge");
    window.perform(key(Key::Up));
    assert_eq!(window.session.navigation.region(), KeyRegion::List, "Up from the foot");
}

/// The top bar's buttons the page left off a narrow window, in the model's leaving order, as the page tells them: the
/// leaving order's first places, Back to Arrange's included.
fn hidden_through_back_to_arrange() -> Vec<Command> {
    let through = TOP_BAR_LEAVING
        .iter()
        .position(|place| place.contains(&TopBarPart::Button { command: Command::BackToArrange }));
    let places = &TOP_BAR_LEAVING[..=through.expect("Back to Arrange leaves the bar")];
    let parts = places.iter().flat_map(|place| place.iter());
    parts
        .filter_map(|part| match part {
            TopBarPart::Stripe => None,
            TopBarPart::Button { command } => Some(*command),
        })
        .collect()
}

/// In a window too narrow for some of the top bar's buttons (3414 A), Left and Right along the bar reach only the
/// buttons still shown, in their order, skipping Back to Arrange and the others left off, and never stand on one; once
/// the window is wide again they reach every button.
#[test]
fn left_and_right_skip_the_top_bar_buttons_left_off_a_narrow_window() {
    let mut window = test_window();
    let every = window.top_bar_actions();
    let hidden = hidden_through_back_to_arrange();
    window.perform(UiUserInput::HiddenButtons(UiHiddenButtons { actions: hidden.clone() }));
    assert!(press_until(&mut window, Key::Up, KeyRegion::TopBar), "Up from the glass");
    let along = walked_along(&mut window, KeyRegion::TopBar);
    let shown: Vec<Command> =
        every.iter().copied().filter(|action| !hidden.contains(action)).collect();
    assert_eq!(along, shown, "Left and Right reach the buttons shown");
    assert!(!along.contains(&Command::BackToArrange), "Back to Arrange, left off, is skipped");
    assert_eq!(
        top_bar(&mut window).cursor,
        along.last().copied(),
        "the cursor is described on a button shown"
    );
    window.perform(UiUserInput::HiddenButtons(UiHiddenButtons { actions: Vec::new() }));
    let along = walked_along(&mut window, KeyRegion::TopBar);
    assert_eq!(along, every, "at full width Left and Right reach every button");
}

/// The keys' cursor stays on the top-bar button it stands on as other buttons leave the bar.
#[test]
fn the_top_bar_cursor_stays_on_its_button_as_others_leave_the_bar() {
    let mut window = test_window();
    let hidden = hidden_through_back_to_arrange();
    let staying =
        window.top_bar_actions().into_iter().rev().find(|action| !hidden.contains(action));
    assert!(press_until(&mut window, Key::Up, KeyRegion::TopBar), "Up from the glass");
    for _ in 0..PRESSES_TO_AN_EDGE {
        if window.top_bar_action() == staying {
            break;
        }
        window.perform(key(Key::Right));
    }
    assert_eq!(window.top_bar_action(), staying, "the cursor on the last button that stays");
    window.perform(UiUserInput::HiddenButtons(UiHiddenButtons { actions: hidden }));
    assert_eq!(window.top_bar_action(), staying, "the cursor stays on its button");
}

/// A mode's list of no rows, such as Generators in a set of none, never holds the keys: Left from the glass lands on
/// the foot's Add, and Up from it on the search box above the list.
#[test]
fn the_keys_pass_an_empty_sidebar_list_to_its_foot_and_back_up_to_the_search_box() {
    let (mut window, _) = wizard_window();
    let generators = window.modes().iter().position(|mode| *mode == SidebarMode::Generators);
    window.choose_icon(generators.expect("a Generators mode"));
    assert!(window.sidebar().list.rows.is_empty(), "the tests' set has no generator");
    window.session.navigation.give_keys(KeyRegion::Page);
    assert!(press_until(&mut window, Key::Left, KeyRegion::Foot), "Left from the glass's edge");
    assert_eq!(window.bar_action(KeyRegion::Foot), Some(Command::Add), "the foot's first button");
    window.perform(key(Key::Up));
    assert_eq!(window.session.navigation.region(), KeyRegion::Filter, "Up from the foot");
}

/// The top bar's buttons that sound, or ask the system for a file or switch the box off, which have walks of their own.
const NOT_PRESSED_BY_ENTER: [Command; 4] =
    [Command::PreviewPattern, Command::Play, Command::Open, Command::Power];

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
    let actions = test_window().top_bar_actions();
    for (at, id) in actions.iter().enumerate().filter(|(_, id)| !NOT_PRESSED_BY_ENTER.contains(id))
    {
        let mut by_keys = test_window();
        assert!(press_until(&mut by_keys, Key::Up, KeyRegion::TopBar));
        by_keys.session.navigation.set_bar_cursor(KeyRegion::TopBar, at);
        by_keys.perform(key(Key::Enter));
        let mut clicked = test_window();
        clicked.perform(choose(*id));
        assert_eq!(by_keys.path(), clicked.path(), "{id:?}");
        // Each window started an object of its own on a page of one, so its path alone is the same.
        if by_keys.page_address().pending().is_none() {
            assert_eq!(by_keys.page_address(), clicked.page_address(), "{id:?}");
        }
        let kinds = (subwindow_kind(&by_keys.subwindow()), subwindow_kind(&clicked.subwindow()));
        assert_eq!(kinds.0, kinds.1, "{id:?}");
        assert_eq!(by_keys.session.status(), clicked.session.status(), "{id:?}");
    }
}

/// The page buttons a window describes now, by their actions.
pub(in crate::window) fn page_buttons(window: &mut UiWindow) -> Vec<Command> {
    window.described.page = None;
    match window.description().page {
        Some(UiPageDescription::Details(details)) => {
            details.buttons.iter().map(|button| button.action).collect()
        }
        _ => Vec::new(),
    }
}

/// Every page listened to stands Listen and Stop under it, which listen to it and stop it, as L does: each clip's page,
/// each pattern's, each scale's and each track's Instrument page on the tests' set; a page of nothing to listen to
/// has neither.
#[test]
fn listen_and_stop_stand_under_every_page_listened_to_and_listen_and_stop() {
    let mut window = test_window();
    window.session.playback.use_test_clock(&TestClock::default());
    let song = window.session.document.song();
    let tracks = song.track_ids();
    let mut clips = Vec::new();
    for held in song.scenes() {
        for track in tracks.iter().filter(|track| held.clip_slot(**track).is_some()) {
            clips.push(PageAddress::Clip { track: *track, scene: held.id() });
        }
    }
    let patterns = window.session.document.setlist().names_of(SetSectionWords::PATTERNS);
    let patterns =
        patterns.into_iter().map(|name| PageAddress::Item { mode: SidebarMode::Patterns, name });
    let scales = window.session.document.setlist().names_of(SetSectionWords::SCALES);
    let scales =
        scales.into_iter().map(|name| PageAddress::Item { mode: SidebarMode::Scales, name });
    let instruments =
        tracks.iter().map(|&track| PageAddress::Track { track, half: TrackHalf::Instrument });
    let mut walked = 0;
    for address in clips.into_iter().chain(patterns).chain(scales).chain(instruments) {
        window.show_arrange();
        assert!(window.open(address.clone()), "{address:?} opens");
        let buttons = page_buttons(&mut window);
        assert!(buttons.ends_with(&[Command::Listen, Command::Stop]), "{address:?}: {buttons:?}");
        window.perform(choose(Command::Listen));
        assert!(window.is_playing(), "{address:?}: Listen plays: {}", window.session.status().text);
        window.perform(choose(Command::Stop));
        assert!(!window.is_playing(), "{address:?}: Stop stops");
        walked += 1;
    }
    assert!(walked > tracks.len(), "the walk met every side and the clips and patterns");
    window.show_arrange();
    window.perform(choose(Command::SongSettings));
    let buttons = page_buttons(&mut window);
    assert!(!buttons.contains(&Command::Listen), "the song's page has nothing to listen to");
}

/// The light report says that something moves from the moment Listen is pressed, before the pattern's first step
/// sounds, so that the page's lights go on asking from the first frame; nothing moves before Listen, and nothing once
/// Stop stops it.
#[test]
fn the_light_report_says_listen_plays_from_the_moment_it_is_pressed() {
    let mut window = test_window();
    let pattern = window.session.document.setlist().names_of(SetSectionWords::PATTERNS);
    let pattern = pattern.into_iter().next().expect("the tests' set has a pattern");
    assert!(window.open(PageAddress::Item { mode: SidebarMode::Patterns, name: pattern }));
    assert!(!window.lights().is_moving, "nothing plays");
    window.perform(choose(Command::Listen));
    assert!(window.lights().is_moving, "Listen plays at once");
    window.perform(choose(Command::Stop));
    assert!(!window.lights().is_moving, "Stop stops it");
}

/// What shows the keys' cursor in the window's whole description: the page, the sidebar's list, the top bar.
fn shown_cursors(window: &mut UiWindow) -> (bool, bool, Option<Command>) {
    window.described = UiDescribedRegions::default();
    let shown = window.description();
    let page = shown.page.and_then(|page| page.cursor()).is_some();
    let list = shown.sidebar.and_then(|sidebar| sidebar.list.cursor).is_some();
    (page, list, shown.top_bar.and_then(|bar| bar.cursor))
}

/// One thing at a time shows the keys' cursor, where the keys are: from a scene's header, Left gives the keys to the
/// sidebar and the header goes dark; Up to the power button lights it alone, so ENTER presses only what shows the
/// cursor; Down and Right back to the page light the header again.
#[test]
fn only_where_the_keys_are_does_the_window_show_their_cursor() {
    let mut window = test_window();
    let Some(UiPageDescription::Arrange(arrange)) = window.description().page else {
        panic!("the window opens on Arrange");
    };
    click(&mut window, arrange.scenes[0].header.target);
    assert_eq!(shown_cursors(&mut window), (true, false, None), "on the scene's header");
    window.perform(key(Key::Left));
    let (page, _, top) = shown_cursors(&mut window);
    assert!(!page && top.is_none(), "the keys in the sidebar leave the header dark");
    assert!(press_until(&mut window, Key::Right, KeyRegion::Page));
    assert!(press_until(&mut window, Key::Up, KeyRegion::TopBar));
    while shown_cursors(&mut window).2 != Some(Command::Power) {
        let before = shown_cursors(&mut window).2;
        window.perform(key(Key::Right));
        assert_ne!(
            shown_cursors(&mut window).2,
            before,
            "Right reaches the power key, the top bar's last"
        );
    }
    assert_eq!(shown_cursors(&mut window), (false, false, Some(Command::Power)));
    window.perform(key(Key::Down));
    assert_eq!(shown_cursors(&mut window), (true, false, None), "back on the page");
}

/// The names of the rows the sidebar's list shows.
fn listed(window: &UiWindow) -> Vec<String> {
    window.sidebar().list.rows.iter().map(|row| row.name().to_string()).collect()
}

/// A generator added from the sidebar's Generators list, on a new set and on the wizard's, is a row like any other: a
/// click on it shows its own page and draws the list's cursor on it, and the arrows reach it again from the row above
/// (it once had no page on any set but the tests' own, so the list could neither show nor reach it).
#[test]
fn a_generator_added_in_the_sidebar_is_shown_by_a_click_and_reached_by_the_arrows() {
    for fixture in &fixtures::FIXTURES {
        let mut window = UiWindow::new(SetSession::new((fixture.build)()));
        click_mode(&mut window, SidebarMode::Generators);
        let before = listed(&window);
        window.perform(choose(Command::Add));
        while window.has_subwindow() {
            window.perform(key(Key::Enter));
        }
        let added = listed(&window).into_iter().find(|name| !before.contains(name));
        let added = added.unwrap_or_else(|| panic!("{}: Add adds no generator", fixture.name));
        let page = PageAddress::Item { mode: SidebarMode::Generators, name: added.clone() };
        window.show_arrange();
        let rows = window.sidebar().list.rows.clone();
        let row = rows.iter().find(|row| row.name() == added).expect("the new generator's row");
        click(&mut window, row.target);
        assert_eq!(*window.page_address(), page, "{}: a click shows its page", fixture.name);
        assert!(window.live_page().is_some(), "{}: {added} is drawn from the set", fixture.name);
        assert_eq!(drawn_row(&mut window).as_deref(), Some(added.as_str()), "{}", fixture.name);
        window.perform(key(Key::Up));
        window.perform(key(Key::Down));
        assert_eq!(drawn_row(&mut window).as_deref(), Some(added.as_str()), "{}", fixture.name);
        assert_eq!(*window.page_address(), page, "{}: the arrows show its page", fixture.name);
    }
}

/// A click on a scene's play button on Arrange plays the song from that scene, and a click on it again, its stop while
/// it plays, stops it; a clip's button plays the clip and stops it the same way.
#[test]
fn a_click_on_arranges_play_button_plays_and_a_click_on_its_stop_stops() {
    let mut window = test_window();
    window.session.playback.use_test_clock(&TestClock::default());
    let Some(UiPageDescription::Arrange(arrange)) = window.description().page else {
        panic!("the window opens on Arrange");
    };
    let row = &arrange.scenes[0];
    let clip =
        row.cells.iter().find_map(|cell| cell.clip.as_ref()).expect("the first scene has a clip");
    for target in [row.header.play, clip.play] {
        click(&mut window, target);
        assert!(window.is_playing(), "a click on the play button plays");
        click(&mut window, target);
        assert!(!window.is_playing(), "a click on its stop stops");
    }
}

/// Left from the glass's left edge always lands in the sidebar itself, even just after a mode key was chosen at the
/// top bar's left: on the list, or on the foot past a list of no rows; the mode keys are reached only by Up (the user,
/// 2026-12-14).
#[test]
fn left_from_the_glass_lands_in_the_sidebar_never_on_the_mode_keys() {
    let mut window = test_window();
    for mode in window.sidebar().modes.iter().map(|mode| mode.id).collect::<Vec<_>>() {
        click_mode(&mut window, mode);
        window.show_arrange();
        window.perform(UiUserInput::Region(UiRegionClick { region: KeyRegion::Page }));
        for _ in 0..PRESSES_TO_AN_EDGE {
            if window.session.navigation.region().is_in_sidebar() {
                break;
            }
            window.perform(key(Key::Left));
        }
        let is_empty = window.sidebar().list.rows.is_empty();
        let expected = if is_empty { KeyRegion::Foot } else { KeyRegion::List };
        assert_eq!(window.session.navigation.region(), expected, "{mode:?}: Left from the glass");
    }
}

/// With a scale's page open and the Patterns mode just chosen, a click on the scale's first field and Left put the
/// sidebar's cursor on the first pattern's row, the scale's page staying (the user, 2026-12-14).
#[test]
fn left_from_a_field_lands_on_a_row_of_a_mode_just_chosen_and_the_page_stays() {
    let mut window = test_window();
    let scale = window.session.document.setlist().names_of(SetSectionWords::SCALES).remove(0);
    let page = PageAddress::Item { mode: SidebarMode::Scales, name: scale };
    assert!(window.open(page.clone()));
    click_mode(&mut window, SidebarMode::Patterns);
    let field = shown_details(&mut window).and_then(|details| details.fields().next().cloned());
    click(&mut window, field.expect("the scale's page has a field").target);
    if window.has_subwindow() {
        window.perform(key(Key::Escape));
    }
    window.perform(key(Key::Left));
    assert_eq!(window.session.navigation.region(), KeyRegion::List, "Left from the field");
    let first = window.sidebar().list.places().into_iter().next().map(|(_, place)| place);
    assert_eq!(window.sidebar().list.cursor_place(), first, "the cursor is on the first row");
    assert_eq!(*window.page_address(), page, "the scale's page stays");
}

/// The page's details as the window describes them now; none on a page of no details.
fn shown_details(window: &mut UiWindow) -> Option<UiDetailsDescription> {
    window.described.page = None;
    match window.description().page {
        Some(UiPageDescription::Details(details)) => Some(*details),
        _ => None,
    }
}

/// The action of the page's button the keys' cursor is on, as the window describes it.
fn button_cursor(window: &mut UiWindow) -> Option<Command> {
    shown_details(window).and_then(|page| page.button_cursor)
}

/// The page's buttons' cursor on the first, where Left stops it, then Right pressed once for each button before Listen,
/// landing on Listen.
fn move_from_the_first_button_to_listen(window: &mut UiWindow, address: &PageAddress) {
    let buttons = window.bar_actions(KeyRegion::PageButtons);
    assert_eq!(button_cursor(window), buttons.first().copied(), "{address:?}: the first");
    window.perform(key(Key::Left));
    assert_eq!(button_cursor(window), buttons.first().copied(), "{address:?}: Left stops");
    for _ in buttons.iter().take_while(|each| **each != Command::Listen) {
        window.perform(key(Key::Right));
    }
    assert_eq!(button_cursor(window), Some(Command::Listen), "{address:?}: Right moves");
}

/// Down from a page's last row reaches the buttons under it, the cursor on the first: Right and Left move along them,
/// stopping at either end, ENTER presses the one under the cursor, and Up gives the keys back to the page. A scale's
/// page, on the tests' set.
#[test]
fn down_from_a_pages_last_row_reaches_its_buttons_and_enter_presses_them() {
    let mut window = test_window();
    window.session.playback.use_test_clock(&TestClock::default());
    let scale = window.session.document.setlist().names_of(SetSectionWords::SCALES).remove(0);
    let address = PageAddress::Item { mode: SidebarMode::Scales, name: scale };
    assert!(window.open(address.clone()), "{address:?} opens");
    window.session.navigation.give_keys(KeyRegion::Page);
    assert!(press_until(&mut window, Key::Down, KeyRegion::PageButtons));
    assert_eq!(shown_details(&mut window).and_then(|page| page.cursor), None, "one cursor");
    move_from_the_first_button_to_listen(&mut window, &address);
    window.perform(key(Key::Enter));
    assert!(window.is_playing(), "ENTER on Listen listens");
    window.perform(key(Key::Right));
    window.perform(key(Key::Right));
    assert_eq!(button_cursor(&mut window), Some(Command::Stop), "Right stops");
    window.perform(key(Key::Enter));
    assert!(!window.is_playing(), "ENTER on Stop stops");
    window.perform(key(Key::Up));
    assert_eq!(window.session.navigation.region(), KeyRegion::Page, "Up goes back to the page");
    let cursor = shown_details(&mut window).and_then(|page| page.cursor);
    assert!(cursor.is_some(), "the page shows its cursor again");
    assert!(press_until(&mut window, Key::Down, KeyRegion::PageButtons));
    window.perform(choose(Command::BackToArrange));
    assert_eq!(
        window.session.navigation.region(),
        KeyRegion::Page,
        "Back to Arrange from a button"
    );
}

/// The tabs of a track's page with the same buttons under them take the lines of the longest of them, the track's name
/// above the first tab counted, so that those buttons are in one place as the tabs change.
#[test]
fn the_tabs_with_the_same_buttons_take_the_lines_of_the_longest_of_them() {
    let mut window = test_window();
    let track = track_id(&window, TEST_TRACK);
    assert!(window.open(PageAddress::Track { track, half: TrackHalf::Track }));
    let page = shown_details(&mut window).expect("the page");
    let names: Vec<TabName> = page.tabs.labels.iter().filter_map(|tab| tab.name).collect();
    assert!(names.len() > 1, "the page has tabs");
    let mut lines_of = |name: &TabName| {
        window.session.navigation.trail_mut().top_mut().show_tab(Some(*name));
        shown_details(&mut window).expect("the tab").tab_box.rows
    };
    let lines: Vec<u32> = names.iter().map(&mut lines_of).collect();
    assert!(lines.iter().all(|rows| *rows == lines[0]), "{names:?}: {lines:?}");
}

/// Keys that come into the sidebar's list from the glass move its cursor and leave the page worked on shown; ENTER
/// opens the row's page and gives the keys to it. A click on a row shows its page, and then Up and Down show each row's
/// page, until the keys go back to the glass (the user, 2026-12-14).
#[test]
fn the_sidebars_rows_open_only_after_a_click_or_enter() {
    let mut window = test_window();
    let rows = browsed_rows(&mut window);
    let [first, second, third, fourth, ..] = rows.as_slice() else {
        panic!("the browsed mode has four rows: {rows:?}");
    };
    window.show_arrange();
    window.perform(UiUserInput::Region(UiRegionClick { region: KeyRegion::Page }));
    assert!(press_until(&mut window, Key::Left, KeyRegion::List));
    assert_eq!(drawn_row(&mut window).as_ref(), Some(first), "Left lands on the first row");
    assert_eq!(*window.page_address(), PageAddress::Arrange, "the page worked on stays");
    window.perform(key(Key::Enter));
    assert_eq!(*window.page_address(), browsed_page(first), "ENTER opens the row's page");
    assert_eq!(
        window.session.navigation.region(),
        KeyRegion::Page,
        "ENTER gives the keys to the page"
    );
    assert!(press_until(&mut window, Key::Left, KeyRegion::List));
    window.perform(key(Key::Down));
    assert_eq!(drawn_row(&mut window).as_ref(), Some(second));
    assert_eq!(*window.page_address(), browsed_page(first), "the opened page stays");
    click_sidebar_row(&mut window, third);
    assert_eq!(*window.page_address(), browsed_page(third), "a click shows the row's page");
    window.perform(key(Key::Down));
    assert_eq!(*window.page_address(), browsed_page(fourth), "after a click, Down browses");
    assert!(press_until(&mut window, Key::Right, KeyRegion::Page));
    assert!(press_until(&mut window, Key::Left, KeyRegion::List));
    window.perform(key(Key::Up));
    assert_eq!(*window.page_address(), browsed_page(fourth), "back from the glass, no browsing");
}

/// The names of the rows of the page's list, the row that adds one last; none on a page of no list.
fn page_rows(window: &mut UiWindow) -> Vec<(String, bool)> {
    let list = shown_details(window).and_then(|page| page.list().cloned());
    let rows = list.map(|list| list.rows).unwrap_or_default();
    rows.iter().map(|row| (row.name().to_string(), row.is_new_item)).collect()
}

/// Open a page on its More Generators tab, the keys' cursor on the row that adds, and press ENTER there; the rows of
/// its list before.
fn enter_on_the_more_generators_add_row(
    window: &mut UiWindow,
    address: &PageAddress,
) -> Vec<(String, bool)> {
    window.show_arrange();
    assert!(window.open(address.clone()), "{address:?} opens");
    window.session.navigation.trail_mut().top_mut().show_tab(Some(MORE_GENERATORS));
    window.session.navigation.give_keys(KeyRegion::Page);
    let before = page_rows(window);
    let Some((_, true)) = before.last() else {
        panic!("{address:?}: the list ends in the row that adds: {before:?}");
    };
    window.session.navigation.trail_mut().top_mut().cursor = Some(Focus::NewItem);
    window.perform(key(Key::Enter));
    before
}

/// A track's, a scene's and a clip's More Generators tab lists the generators each lists, the row that adds one last:
/// ENTER there opens the picker of the set's generators, choosing one lists it, one undo step, the cursor
/// on its row, and undo takes it out again. On a set of no generators, ENTER there is refused in the status.
#[test]
fn a_more_generators_tab_lists_a_generator_chosen_from_its_last_row() {
    let mut window = test_window();
    let (track, scene) = (track_id(&window, TEST_TRACK), scene_id(&window, TEST_SCENE));
    let clip = PageAddress::Clip { track, scene };
    let (track, scene) =
        (PageAddress::Track { track, half: TrackHalf::Track }, PageAddress::Scene { scene });
    enter_on_the_more_generators_add_row(&mut window, &track);
    assert!(
        window.session.picker().is_none() && window.session.status().is_refusal,
        "no generators: refused"
    );
    let path = std::path::Path::new(TEST_SET);
    let document = Document::open(path).expect("the tests' set opens");
    let mut window = UiWindow::new(SetSession::new(with_every_generator(document)));
    for address in [track, scene, clip] {
        let before = enter_on_the_more_generators_add_row(&mut window, &address);
        assert!(
            window.session.picker().is_some(),
            "{address:?}: ENTER opens the picker: {:?}",
            window.session.status()
        );
        window.perform(key(Key::Enter));
        let after = page_rows(&mut window);
        assert_eq!(after.len(), before.len() + 1, "{address:?}: {after:?}");
        let listed = after.get(before.len() - 1).map(|(name, _)| Focus::Row(ListRowId::new(name)));
        assert_eq!(
            window.session.navigation.trail().top().cursor,
            listed,
            "{address:?}: the cursor on the new row"
        );
        window.perform(choose(Command::Undo));
        assert_eq!(page_rows(&mut window), before, "{address:?}: undo takes it out");
    }
}

/// A clip's patterns stand in a box at least 40 characters wide, room for a long pattern's name, showing eight rows at
/// once (the user, 2026-12-14), as the first column of its Settings, beside its ORDER and PLAYING, under its Name.
#[test]
fn a_clips_patterns_stand_in_a_box_wide_enough_for_a_long_name() {
    let mut window = test_window();
    let clip = PageAddress::Clip {
        track: track_id(&window, TEST_TRACK),
        scene: scene_id(&window, TEST_SCENE),
    };
    assert!(window.open(clip));
    let page = shown_details(&mut window).expect("the clip's page");
    let chosen = page.chosen_tab().map(|tab| tab.title.clone());
    assert_eq!(chosen, Some(tabs::SETTINGS.label()), "the clip opens on its Settings");
    let with_list = page.groups.iter().position(|group| group.list.is_some());
    let name_group = page.groups.iter().position(|group| {
        group
            .columns
            .iter()
            .flat_map(|column| &column.fields)
            .any(|field| field.label == MSG_NAME_LABEL)
    });
    assert!(name_group < with_list, "the Name stands above the list");
    let headings = |at: usize| {
        page.groups[at].columns.iter().filter_map(|column| column.heading.clone()).count()
    };
    let with_list = with_list.expect("the Settings list the clip's patterns");
    let order_and_playing = 2;
    assert_eq!(headings(with_list), order_and_playing, "ORDER and PLAYING follow the list");
    let list = page.list().cloned().expect("the clip's patterns");
    let widest = list.headings.first().map(|heading| heading.cells).unwrap_or_default();
    let long_name = "a pattern named at forty characters long";
    assert!(widest >= u32::try_from(long_name.len()).unwrap_or(u32::MAX), "{widest} cells");
    let eight_rows = 8;
    assert_eq!(list.shown_rows, Some(eight_rows));
}

/// The Mod Matrix's column of each route's polarity is headed by the setting's own word, Polarity, which the glass
/// shows in capitals, where it was a sign (the user, 2026-12-14).
#[test]
fn the_mod_matrixs_polarity_column_is_headed_polarity() {
    let mut window = test_window();
    assert!(window.open(PageAddress::Track {
        track: track_id(&window, TEST_TRACK),
        half: TrackHalf::Instrument
    }));
    window.session.navigation.trail_mut().top_mut().show_tab(Some(part_tabs::MATRIX));
    let page = shown_details(&mut window).expect("the Instrument page");
    let columns = page.table.iter().flat_map(|table| &table.columns);
    let headings: Vec<String> = columns.map(|column| column.title.clone()).collect();
    let polarity = "Polarity";
    assert!(headings.iter().any(|heading| heading == polarity), "{headings:?}");
}
