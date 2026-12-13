// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later

use llamatron_session::testing::fixtures;
use llamatron_strings::text::window::ActionTitle;

use super::*;
use crate::keys::constants::O;
use crate::lights::{UiLightId, UiLightState};
use crate::testing::constants::{CAPTURE_TRACK, WINDOW_TESTS_FOLDER, WIZARD_SEED, WIZARD_SET};
use crate::window::engine_request::UiFileChoice;
use crate::window::input::{UiChosenAction, UiKeyStroke, UiModifiers};

/// A key as the web engine names it.
fn key(web: &str) -> UiUserInput {
    UiUserInput::Key(UiKeyStroke {
        key: web.to_string(),
        code: String::new(),
        modifiers: UiModifiers::default(),
        is_held: false,
    })
}

#[test]
fn arranges_upper_left_cell_holds_the_song_settings_gear_as_its_first_place_then_names_the_page() {
    let mut window = UiWindow::default();
    let Some(UiPageDescription::Arrange(arrange)) = window.description().page else {
        panic!("the window opens on Arrange");
    };
    assert_eq!(arrange.title.as_deref(), Some(Crumb::ARRANGE));
    let first = arrange.places().first().map(|(_, place)| place.clone());
    assert_eq!(first, Some(UiCursorPlace::Corner), "the upper-left cell's gear is the first place");
}

#[test]
fn the_first_description_holds_every_region_and_an_unchanged_one_is_left_out_of_the_next() {
    let mut window = UiWindow::default();
    let first = window.description();
    assert!(first.top_bar.is_some() && first.sidebar.is_some() && first.page.is_some());
    assert!(first.subwindow.is_some() && first.info_bar.is_some());
    let again = window.description();
    assert!(again.top_bar.is_none() && again.sidebar.is_none() && again.page.is_none());
    assert!(again.subwindow.is_none() && again.info_bar.is_none());
}

#[test]
fn a_key_on_the_page_describes_the_page_again_and_never_the_sidebar() {
    let mut window = UiWindow::default();
    window.description();
    window.perform(key("ArrowDown"));
    let after = window.description();
    assert!(after.page.is_some());
    assert!(after.sidebar.is_none() && after.top_bar.is_none());
}

#[test]
fn each_description_has_a_higher_revision_than_the_last() {
    let mut window = UiWindow::default();
    let first = window.description().revision;
    window.perform(key("ArrowDown"));
    let second = window.description().revision;
    assert!(second > first);
}

#[test]
fn escape_on_arrange_does_nothing_and_asks_the_engine_for_nothing() {
    let mut window = UiWindow::default();
    window.description();
    let asked = window.perform(key("Escape"));
    assert!(asked.is_empty());
    assert_eq!(window.trail.top().address, UiPageAddress::Arrange);
    assert!(window.description().page.is_none());
}

#[test]
fn enter_on_a_tracks_header_puts_its_page_on_the_trail_and_escape_takes_it_off() {
    let mut window = UiWindow::default();
    let track = "chords";
    window.trail.top_mut().cursor = Some(UiCursorPlace::TrackHeader(track.to_string()));
    window.perform(key("Enter"));
    assert_eq!(window.trail.top().address, UiPageAddress::Track { track: track.to_string() });
    window.perform(key("Escape"));
    assert_eq!(window.trail.top().address, UiPageAddress::Arrange);
}

#[test]
fn escape_closes_one_page_and_a_click_on_the_back_arrow_every_page_over_arrange() {
    let mut window = UiWindow::default();
    let track = "chords";
    let scene = "intro";
    let clip = UiPageAddress::Clip { track: track.to_string(), scene: scene.to_string() };
    window.trail.open(UiPageAddress::Track { track: track.to_string() });
    window.trail.open(clip.clone());
    window.trail.open(UiPageAddress::Scene { scene: scene.to_string() });
    window.perform(key("Escape"));
    assert_eq!(window.trail.top().address, clip);
    let home = window.captures.top_bar().home.target;
    window.perform(UiUserInput::Pointer(UiPointerPress {
        target: home,
        button: UiPointerButton::Main,
        clicks: UiClickCount::Single,
        modifiers: UiModifiers::default(),
    }));
    assert_eq!(window.trail.top().address, UiPageAddress::Arrange);
}

#[test]
fn the_lights_report_gives_each_light_named_on_arrange_its_state() {
    let mut window = UiWindow::default();
    let Some(UiPageDescription::Arrange(arrange)) = window.description().page else {
        panic!("the window starts on Arrange");
    };
    let named: Vec<UiLightId> = arrange.scenes.iter().map(|scene| scene.header.light).collect();
    let report = window.lights();
    assert!(!report.lights.is_empty());
    let first_scene = report.lights.iter().find(|reading| reading.light == named[0]);
    assert_eq!(first_scene.map(|reading| reading.state), Some(UiLightState::Playing));
}

/// The top bar the window describes now.
fn top_bar(window: &mut UiWindow) -> UiTopBarDescription {
    window.described.top_bar = None;
    window.description().top_bar.expect("a top bar forgotten is described again")
}

/// The standing of the top bar's button for an action; none where the bar has no such button.
fn top_button(window: &mut UiWindow, action: UiActionId) -> Option<UiActionStanding> {
    let bar = top_bar(window);
    bar.buttons.iter().find(|button| button.action == action).map(|button| button.standing)
}

/// A button pressed, or a menu item chosen.
fn choose(action: UiActionId) -> UiUserInput {
    UiUserInput::Action(UiChosenAction { action })
}

/// The names of the rows of the dropdown open, and what it stands under; none where no dropdown is open.
fn dropdown(window: &UiWindow) -> Option<(Vec<String>, UiDropdownAnchor)> {
    let UiSubwindowDescription::Dropdown { anchor, list, .. } = &window.subwindow else {
        return None;
    };
    Some((list.rows.iter().map(|row| row.name().to_string()).collect(), *anchor))
}

#[test]
fn the_top_bar_shows_the_sets_file_name_its_buttons_and_the_songs_button_in_order() {
    let mut window = UiWindow::default();
    let bar = top_bar(&mut window);
    assert_eq!(bar.set_name, "duck_blur.yml");
    let set: Vec<UiActionId> = bar.set_buttons.iter().map(|button| button.action).collect();
    assert_eq!(
        bar.set_buttons.first().map(|gear| gear.hint.as_str()),
        Some(ActionTitle::FILE_SETTINGS)
    );
    let expected = [
        UiActionId::SetSettings,
        UiActionId::Open,
        UiActionId::Save,
        UiActionId::Export,
        UiActionId::SongWizard,
    ];
    assert_eq!(set, expected);
    assert_eq!(bar.song.name, window.session.document.current_song_name());
    let song_parts =
        [&bar.song.settings, &bar.song.songs].map(|part| part.as_ref().map(|b| b.action));
    assert_eq!(song_parts, [Some(UiActionId::SongSettings), Some(UiActionId::Songs)]);
    assert_eq!(bar.cursor, None, "the keys start on the page");
}

#[test]
fn up_from_the_pages_top_gives_the_keys_to_the_top_bar_where_the_arrows_move_along_and_enter_presses(
) {
    let mut window = UiWindow::default();
    for _ in 0..window.describe_page().places().len() {
        window.perform(key("ArrowUp"));
    }
    assert_eq!(
        top_bar(&mut window).cursor,
        Some(UiActionId::SongSettings),
        "the song's button first"
    );
    window.perform(key("ArrowRight"));
    window.perform(key("ArrowRight"));
    assert_eq!(top_bar(&mut window).cursor, Some(UiActionId::SetSettings));
    // Left past the song's button reaches the power button, the program's name, where it stops.
    let reached =
        [UiActionId::Songs, UiActionId::SongSettings, UiActionId::Power, UiActionId::Power];
    for action in reached {
        window.perform(key("ArrowLeft"));
        assert_eq!(top_bar(&mut window).cursor, Some(action));
    }
    window.perform(key("ArrowDown"));
    assert_eq!(top_bar(&mut window).cursor, None, "Down gives the keys back to the page");
    window.perform(key("ArrowUp"));
    assert_eq!(
        top_bar(&mut window).cursor,
        Some(UiActionId::Power),
        "Up returns to where the keys left"
    );
    for _ in [UiActionId::SongSettings, UiActionId::Songs, UiActionId::SetSettings] {
        window.perform(key("ArrowRight"));
    }
    window.perform(key("Enter"));
    assert_eq!(*window.page_address(), UiPageAddress::SetFile);
    assert_eq!(window.key_scope(), UiActionScope::Page, "the page opened takes the keys");
    window.perform(choose(UiActionId::SetSettings));
    assert_eq!(
        *window.page_address(),
        UiPageAddress::Arrange,
        "the gear pressed again closes the page"
    );
}

#[test]
fn the_power_button_switches_the_box_off_and_any_key_or_click_back_on_changing_nothing_else() {
    let mut window = UiWindow::default();
    window.perform(key("ArrowDown"));
    let before = window.description();
    let place = window.describe_page();
    window.perform(choose(UiActionId::Power));
    assert!(top_bar(&mut window).is_off);
    window.perform(key("ArrowDown"));
    assert_eq!(window.describe_page(), place, "a key only switches the box on");
    assert!(!top_bar(&mut window).is_off);
    window.perform(choose(UiActionId::Power));
    window.perform(choose(UiActionId::KeysList));
    assert!(!top_bar(&mut window).is_off, "a click on any button switches the box on");
    assert!(!window.has_subwindow(), "and does nothing else");
    let after = window.description();
    assert_eq!((after.page, after.sidebar), (None, None), "{before:?}");
}

#[test]
fn the_songs_button_drops_down_the_songs_by_name_then_add_under_the_songs_name() {
    let mut window = UiWindow::default();
    window.perform(choose(UiActionId::Songs));
    let anchor = UiDropdownAnchor::TopBarButton(UiActionId::SongSettings);
    let songs = songs_by_name(&window.session.document);
    let rows = [songs, vec![MSG_WINDOW_ADD_SONG_ROW.to_string()]].concat();
    assert_eq!(dropdown(&window), Some((rows, anchor)));
    window.perform(key("ArrowDown"));
    window.perform(key("Enter"));
    assert!(window.notice.text.contains(ActionTitle::ADD), "{}", window.notice.text);
    assert_eq!(dropdown(&window), None);
}

#[test]
fn export_opens_a_dialog_of_the_export_menus_choices_whose_ok_space_or_enter_asks_for_its_folder() {
    let mut window = UiWindow::default();
    window.perform(choose(UiActionId::Export));
    let UiSubwindowDescription::Open { look, buttons, .. } = window.subwindow.clone() else {
        panic!("Export opens a dialog");
    };
    let UiPageDescription::List(list) = *look else { panic!("the dialog lists the exports") };
    assert_eq!(list.rows.len(), exports().len());
    assert_eq!(list.chosen, None, "no export is marked chosen: only the cursor marks one");
    let actions: Vec<UiActionId> = buttons.iter().map(|button| button.action).collect();
    assert_eq!(actions, [UiActionId::ChooseInDialog, UiActionId::Cancel]);
    window.perform(choose(UiActionId::Cancel));
    assert!(!window.has_subwindow(), "Cancel closes the dialog");
    for (ok, export) in [("Enter", 0), (" ", 1)] {
        window.perform(choose(UiActionId::Export));
        for _ in 0..export {
            window.perform(key("ArrowDown"));
        }
        assert_eq!(
            window.perform(key(ok)),
            [UiEngineRequest::ChooseFile(UiFileChoice::ExportFolder)]
        );
        assert!(!window.has_subwindow(), "{ok:?} chooses and closes the dialog");
    }
}

#[test]
fn play_lights_the_top_bars_play_and_stop_puts_it_out() {
    let mut window = UiWindow::default();
    assert_eq!(top_button(&mut window, UiActionId::Play), Some(UiActionStanding::Applies));
    assert_eq!(top_button(&mut window, UiActionId::Stop), Some(UiActionStanding::Greyed));
    window.perform(choose(UiActionId::Play));
    assert_eq!(top_button(&mut window, UiActionId::Play), Some(UiActionStanding::Lit));
    window.perform(choose(UiActionId::Stop));
    assert_eq!(top_button(&mut window, UiActionId::Play), Some(UiActionStanding::Applies));
}

#[test]
fn space_plays_on_arrange_and_stops_while_something_plays() {
    let mut window = UiWindow::default();
    window.perform(key(" "));
    assert!(window.is_playing());
    window.perform(key(" "));
    assert!(!window.is_playing());
}

#[test]
fn the_back_arrow_stands_over_every_page_but_arrange_and_play_listens_on_a_clips_page() {
    let mut window = UiWindow::default();
    let (track, scene) = ("chords", "intro");
    assert!(!top_bar(&mut window).is_over_arrange);
    window.trail.open(UiPageAddress::Track { track: track.to_string() });
    assert!(top_bar(&mut window).is_over_arrange);
    window.trail.open(UiPageAddress::Clip { track: track.to_string(), scene: scene.to_string() });
    assert!(top_bar(&mut window).is_over_arrange);
    assert_eq!(top_button(&mut window, UiActionId::Listen), Some(UiActionStanding::Applies));
    assert_eq!(top_button(&mut window, UiActionId::Play), None);
}

#[test]
fn f1_opens_the_keys_list_and_escape_closes_it_before_the_page_under_it() {
    let mut window = UiWindow::default();
    window.trail.open(UiPageAddress::Track { track: CAPTURE_TRACK.to_string() });
    window.perform(key("F1"));
    assert!(window.has_subwindow());
    window.perform(key("Escape"));
    assert!(!window.has_subwindow());
    assert_ne!(window.trail.top().address, UiPageAddress::Arrange);
    window.perform(key("Escape"));
    assert_eq!(window.trail.top().address, UiPageAddress::Arrange);
}

/// The keys list opened from any area, by F1 or the Keys button, closes by ESC, by F1 again, by the Keys button again
/// and by the button in its corner, leaving the page under it.
#[test]
fn the_keys_list_closes_every_way_from_every_area() {
    let keys_button = || UiUserInput::Action(UiChosenAction { action: UiActionId::KeysList });
    let corner_button = UiUserInput::Action(UiChosenAction { action: UiActionId::Back });
    let closers = [key("Escape"), key("F1"), keys_button(), corner_button];
    let regions = [
        UiKeyRegion::Page,
        UiKeyRegion::TopBar,
        UiKeyRegion::List,
        UiKeyRegion::Modes,
        UiKeyRegion::Group,
    ];
    for region in regions {
        let openers = [key("F1"), keys_button()].into_iter().cycle();
        for (opener, closer) in openers.zip(closers.clone()) {
            let mut window = UiWindow::default();
            window.trail.open(UiPageAddress::Track { track: CAPTURE_TRACK.to_string() });
            window.perform(UiUserInput::Region(UiRegionClick { region }));
            window.perform(opener);
            assert!(window.has_subwindow(), "{region:?}");
            window.perform(closer.clone());
            assert!(!window.has_subwindow(), "{region:?} {closer:?}");
            assert_ne!(window.trail.top().address, UiPageAddress::Arrange);
        }
    }
}

#[test]
fn a_file_chosen_or_dropped_is_named_in_the_info_bar_as_given_until_the_next_input() {
    let mut window = UiWindow::default();
    let path = "/Users/someone/sets/duck_blur.yml";
    assert_eq!(window.perform(key(O)), Vec::new(), "a plain o opens nothing");
    window.perform(UiUserInput::Chosen(UiChosenPath { path: Some(path.to_string()) }));
    assert_eq!(window.description().info_bar.map(|bar| bar.text).as_deref(), Some(path));
    window.perform(key("ArrowDown"));
    assert_eq!(window.description().info_bar.map(|bar| bar.text).as_deref(), Some(""));
    window.perform(UiUserInput::Dropped(UiDroppedFile { path: path.to_string() }));
    assert_eq!(window.description().info_bar.map(|bar| bar.text).as_deref(), Some(path));
}

#[test]
fn open_and_an_export_ask_the_engine_for_its_chooser() {
    let mut window = UiWindow::default();
    let control_o = UiUserInput::Key(UiKeyStroke {
        key: O.to_string(),
        code: String::new(),
        modifiers: UiModifiers { control: true, ..UiModifiers::default() },
        is_held: false,
    });
    assert_eq!(window.perform(control_o), [UiEngineRequest::ChooseFile(UiFileChoice::Open)]);
    let wav = window.perform(choose(UiActionId::ExportWav));
    assert_eq!(wav, [UiEngineRequest::ChooseFile(UiFileChoice::ExportFolder)]);
    assert_eq!(window.perform(key("F3")), Vec::new(), "F3 opens Help on About");
    let Some(UiSubwindowDescription::Open { title, tabs, .. }) = window.description().subwindow
    else {
        panic!("F3 opens Help");
    };
    assert_eq!(title, ActionTitle::HELP);
    let chosen = tabs.iter().find(|tab| tab.is_chosen).map(|tab| tab.id);
    assert_eq!(chosen, Some(UiTabId::About));
    window.perform(key("ArrowLeft"));
    let Some(UiSubwindowDescription::Open { tabs, .. }) = window.description().subwindow else {
        panic!("Help stays open");
    };
    let chosen = tabs.iter().find(|tab| tab.is_chosen).map(|tab| tab.id);
    assert_eq!(chosen, Some(UiTabId::KeyboardNavigation), "Left shows the keys");
    window.perform(key("F1"));
    assert!(!window.has_subwindow(), "F1 closes Help");
}

/// The same key held down: the web engine's repeat of it.
fn held(web: &str) -> UiUserInput {
    UiUserInput::Key(UiKeyStroke {
        key: web.to_string(),
        code: String::new(),
        modifiers: UiModifiers::default(),
        is_held: true,
    })
}

#[test]
fn the_arrows_cross_between_the_glass_and_the_sidebar_where_a_held_one_stops_at_the_edge() {
    let mut window = UiWindow::default();
    window.perform(held("ArrowLeft"));
    assert_eq!(window.key_scope(), UiActionScope::Page, "a held Left stops at the glass's edge");
    window.perform(key("ArrowLeft"));
    assert_eq!(
        window.key_scope(),
        UiActionScope::Sidebar,
        "Left past the glass goes to the sidebar's list"
    );
    for _ in [UiKeyRegion::List, UiKeyRegion::Filter, UiKeyRegion::Group] {
        window.perform(key("ArrowUp"));
    }
    assert!(
        window.is_on_mode_icons(),
        "Up from the list's top passes the filter box and the group"
    );
    for _ in 1..MODES_A_ROW {
        window.perform(key("ArrowRight"));
    }
    assert!(window.is_on_mode_icons(), "Right moves along the icons' row");
    window.perform(key("ArrowRight"));
    assert_eq!(
        window.key_scope(),
        UiActionScope::Page,
        "Right past the row's end goes to the glass"
    );
    window.perform(key("ArrowLeft"));
    assert!(window.is_on_mode_icons(), "Left past the glass comes back to the icons");
    for _ in 1..MODES_A_ROW {
        window.perform(key("ArrowLeft"));
    }
    assert_eq!(window.description().sidebar.map(|sidebar| sidebar.mode_cursor), Some(0));
    window.perform(key("ArrowDown"));
    window.perform(key("Enter"));
    let chosen = || window.sidebar().modes.iter().position(|mode| mode.is_chosen);
    assert_eq!(chosen(), usize::try_from(MODES_A_ROW).ok());
    assert_eq!(window.key_scope(), UiActionScope::Sidebar);
}

#[test]
fn a_digit_chooses_the_mode_of_its_icon_and_the_brackets_step_a_mode_stopping_at_the_ends() {
    let mut window = UiWindow::default();
    let chosen = |window: &UiWindow| window.sidebar().modes.iter().position(|mode| mode.is_chosen);
    let (first, second, third) = (0, 1, 2);
    let digit = |at: usize| key(UiKeyChord::ICON_DIGITS[at].name);
    window.perform(digit(second));
    assert_eq!(chosen(&window), Some(second), "a digit on Arrange chooses a mode");
    window.perform(UiUserInput::Region(UiRegionClick { region: UiKeyRegion::Filter }));
    window.perform(digit(third));
    assert_eq!(chosen(&window), Some(second), "a digit in the filter box types");
    window.perform(UiUserInput::Region(UiRegionClick { region: UiKeyRegion::List }));
    window.perform(digit(third));
    assert_eq!(chosen(&window), Some(third));
    window.perform(key(UiKeyChord::RIGHT_BRACKET.name));
    assert_eq!(chosen(&window), Some(third + 1));
    window.perform(digit(first));
    window.perform(key(UiKeyChord::LEFT_BRACKET.name));
    assert_eq!(chosen(&window), Some(first), "[ stops at the first mode");
    assert_eq!(window.key_scope(), UiActionScope::Sidebar);
}

#[test]
fn a_greyed_action_chosen_does_nothing() {
    let mut window = UiWindow::default();
    window.perform(choose(UiActionId::Stop));
    window.perform(choose(UiActionId::Play));
    assert!(window.is_playing());
    assert_eq!(window.perform(choose(UiActionId::Save)), Vec::new());
}

/// The confirmation open: its title, its box's text where it has one, and the answer under the keys' cursor.
fn confirmation(window: &UiWindow) -> Option<(String, Option<String>, Option<UiActionId>)> {
    let UiSubwindowDescription::Open { title, text_box, button_cursor, .. } = &window.subwindow
    else {
        return None;
    };
    Some((title.clone(), text_box.as_ref().map(|text_box| text_box.text.clone()), *button_cursor))
}

#[test]
fn the_song_pages_save_save_as_and_delete_each_ask_first_and_yes_alone_does_the_action() {
    let mut window = UiWindow::default();
    window.perform(choose(UiActionId::SongSettings));
    let UiPageDescription::Details(page) = window.describe_page() else { panic!("a song's page") };
    assert!(page.buttons.is_empty(), "the window gives the page its buttons");
    let Some(UiPageDescription::Details(described)) = window.description().page else {
        panic!("the song's page is described");
    };
    let shown: Vec<UiActionId> = described.buttons.iter().map(|button| button.action).collect();
    assert_eq!(shown, [UiActionId::SaveSong, UiActionId::SaveSongAs, UiActionId::DeleteSong]);
    let song = window.session.document.current_song_name().to_string();
    window.perform(choose(UiActionId::DeleteSong));
    assert_eq!(window.session.document.setlist().song_names().len(), 1, "the set holds one song");
    assert!(window.notice.is_refusal && !window.has_subwindow(), "the last song is refused");
    window.confirm(UiConfirmation::delete_song(&song, ActionTitle::DELETE));
    let (title, text, cursor) = confirmation(&window).expect("Delete asks first");
    assert!(title.contains(&song), "{title} names the song");
    assert_eq!((text, cursor), (None, Some(UiActionId::Yes)));
    window.perform(key("ArrowRight"));
    assert_eq!(confirmation(&window).and_then(|(_, _, cursor)| cursor), Some(UiActionId::No));
    window.perform(key("Enter"));
    let is_refused = !window.has_subwindow() && window.notice.text.is_empty();
    assert!(is_refused, "NO refuses and does nothing");
    window.perform(choose(UiActionId::SaveSongAs));
    let set_name = window.set_name().to_string();
    assert_eq!(confirmation(&window).and_then(|(_, text, _)| text), Some(set_name));
    let UiSubwindowDescription::Open { text_box: Some(text_box), .. } = &window.subwindow else {
        panic!("Save As asks the file's name in a box");
    };
    let target = text_box.target;
    window.perform(UiUserInput::Text(UiTextEntry { target, text: CAPTURE_TRACK.to_string() }));
    assert_eq!(
        confirmation(&window).and_then(|(_, text, _)| text),
        Some(CAPTURE_TRACK.to_string())
    );
    window.perform(key("Escape"));
    assert!(!window.has_subwindow() && window.notice.text.is_empty(), "ESC refuses");
    window.perform(choose(UiActionId::SaveSong));
    window.perform(key("ArrowLeft"));
    window.perform(key("Enter"));
    let notice = &window.notice.text;
    assert!(notice.contains(PageName::SAVE), "YES saves, not built yet: {notice}");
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
    assert!(opened.is_err_and(|refusal| refusal.contains(WIZARD_SET)));
}
