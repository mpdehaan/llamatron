// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later

use llamatron_strings::text::window::ActionTitle;

use super::*;
use crate::keys::constants::O;
use crate::lights::{LightId, LightState};
use crate::testing::constants::SAMPLE_TRACK;
use crate::window::engine_request::FileChoice;
use crate::window::input::{ChosenAction, KeyStroke, Modifiers};

/// A key as the web engine names it.
fn key(web: &str) -> UserInput {
    UserInput::Key(KeyStroke {
        key: web.to_string(),
        code: String::new(),
        modifiers: Modifiers::default(),
    })
}

#[test]
fn arranges_upper_left_cell_holds_the_song_settings_gear_as_its_first_place_then_names_the_page() {
    let mut window = UxWindow::default();
    let Some(PageDescription::Arrange(arrange)) = window.description().page else {
        panic!("the window opens on Arrange");
    };
    assert_eq!(arrange.title.as_deref(), Some(Crumb::ARRANGE));
    let first = arrange.places().first().map(|(_, place)| place.clone());
    assert_eq!(first, Some(CursorPlace::Corner), "the upper-left cell's gear is the first place");
}

#[test]
fn the_first_description_holds_every_region_and_an_unchanged_one_is_left_out_of_the_next() {
    let mut window = UxWindow::default();
    let first = window.description();
    assert!(first.top_bar.is_some() && first.sidebar.is_some() && first.page.is_some());
    assert!(first.subwindow.is_some() && first.info_bar.is_some());
    let again = window.description();
    assert!(again.top_bar.is_none() && again.sidebar.is_none() && again.page.is_none());
    assert!(again.subwindow.is_none() && again.info_bar.is_none());
}

#[test]
fn a_key_on_the_page_describes_the_page_again_and_never_the_sidebar() {
    let mut window = UxWindow::default();
    window.description();
    window.perform(key("ArrowDown"));
    let after = window.description();
    assert!(after.page.is_some());
    assert!(after.sidebar.is_none() && after.top_bar.is_none());
}

#[test]
fn each_description_has_a_higher_revision_than_the_last() {
    let mut window = UxWindow::default();
    let first = window.description().revision;
    window.perform(key("ArrowDown"));
    let second = window.description().revision;
    assert!(second > first);
}

#[test]
fn escape_on_arrange_does_nothing_and_asks_the_engine_for_nothing() {
    let mut window = UxWindow::default();
    window.description();
    let asked = window.perform(key("Escape"));
    assert!(asked.is_empty());
    assert_eq!(window.trail.top().address, PageAddress::Arrange);
    assert!(window.description().page.is_none());
}

#[test]
fn enter_on_a_tracks_header_puts_its_page_on_the_trail_and_escape_takes_it_off() {
    let mut window = UxWindow::default();
    let track = "chords";
    window.trail.top_mut().cursor = Some(CursorPlace::TrackHeader(track.to_string()));
    window.perform(key("Enter"));
    assert_eq!(window.trail.top().address, PageAddress::Track { track: track.to_string() });
    window.perform(key("Escape"));
    assert_eq!(window.trail.top().address, PageAddress::Arrange);
}

#[test]
fn escape_closes_one_page_and_a_click_on_the_back_arrow_every_page_over_arrange() {
    let mut window = UxWindow::default();
    let track = "chords";
    let scene = "intro";
    let clip = PageAddress::Clip { track: track.to_string(), scene: scene.to_string() };
    window.trail.open(PageAddress::Track { track: track.to_string() });
    window.trail.open(clip.clone());
    window.trail.open(PageAddress::Scene { scene: scene.to_string() });
    window.perform(key("Escape"));
    assert_eq!(window.trail.top().address, clip);
    let home = window.samples.top_bar().home.target;
    window.perform(UserInput::Pointer(PointerPress {
        target: home,
        button: PointerButton::Main,
        clicks: ClickCount::Single,
        modifiers: Modifiers::default(),
    }));
    assert_eq!(window.trail.top().address, PageAddress::Arrange);
}

#[test]
fn the_lights_report_gives_each_light_named_on_arrange_its_state() {
    let mut window = UxWindow::default();
    let Some(PageDescription::Arrange(arrange)) = window.description().page else {
        panic!("the window starts on Arrange");
    };
    let named: Vec<LightId> = arrange.scenes.iter().map(|scene| scene.header.light).collect();
    let report = window.lights();
    assert!(!report.lights.is_empty());
    let first_scene = report.lights.iter().find(|reading| reading.light == named[0]);
    assert_eq!(first_scene.map(|reading| reading.state), Some(LightState::Playing));
}

/// The top bar the window describes now.
fn top_bar(window: &mut UxWindow) -> TopBarDescription {
    window.described.top_bar = None;
    window.description().top_bar.expect("a top bar forgotten is described again")
}

/// The standing of the top bar's button for an action; none where the bar has no such button.
fn top_button(window: &mut UxWindow, action: ActionId) -> Option<ActionStanding> {
    let bar = top_bar(window);
    bar.buttons.iter().find(|button| button.action == action).map(|button| button.standing)
}

/// A button pressed, or a menu item chosen.
fn choose(action: ActionId) -> UserInput {
    UserInput::Action(ChosenAction { action })
}

/// The names of the rows of the dropdown open, and what it stands under; none where no dropdown is open.
fn dropdown(window: &UxWindow) -> Option<(Vec<String>, DropdownAnchor)> {
    let SubwindowDescription::Dropdown { anchor, list, .. } = &window.subwindow else {
        return None;
    };
    Some((list.rows.iter().map(|row| row.name().to_string()).collect(), *anchor))
}

#[test]
fn the_top_bar_shows_the_sets_file_name_its_buttons_and_the_songs_button_in_order() {
    let mut window = UxWindow::default();
    let bar = top_bar(&mut window);
    assert_eq!(bar.set_name, "duck_blur.yml");
    let set: Vec<ActionId> = bar.set_buttons.iter().map(|button| button.action).collect();
    assert_eq!(
        bar.set_buttons.first().map(|gear| gear.hint.as_str()),
        Some(ActionTitle::FILE_SETTINGS)
    );
    let expected = [
        ActionId::SetSettings,
        ActionId::Open,
        ActionId::Save,
        ActionId::Export,
        ActionId::SongWizard,
    ];
    assert_eq!(set, expected);
    assert_eq!(Some(bar.song.name.as_str()), window.samples.sidebar_sample().current_song());
    let song_parts =
        [&bar.song.settings, &bar.song.songs].map(|part| part.as_ref().map(|b| b.action));
    assert_eq!(song_parts, [Some(ActionId::SongSettings), Some(ActionId::Songs)]);
    assert_eq!(bar.cursor, None, "the keys start on the page");
}

#[test]
fn up_from_the_pages_top_gives_the_keys_to_the_top_bar_where_the_arrows_move_along_and_enter_presses(
) {
    let mut window = UxWindow::default();
    for _ in 0..window.describe_page().places().len() {
        window.perform(key("ArrowUp"));
    }
    assert_eq!(
        top_bar(&mut window).cursor,
        Some(ActionId::SongSettings),
        "the song's button first"
    );
    window.perform(key("ArrowRight"));
    window.perform(key("ArrowRight"));
    assert_eq!(top_bar(&mut window).cursor, Some(ActionId::SetSettings));
    for _ in [ActionId::Songs, ActionId::SongSettings, ActionId::SongSettings] {
        window.perform(key("ArrowLeft"));
    }
    assert_eq!(
        top_bar(&mut window).cursor,
        Some(ActionId::SongSettings),
        "Left stops at the first"
    );
    window.perform(key("ArrowDown"));
    assert_eq!(top_bar(&mut window).cursor, None, "Down gives the keys back to the page");
    window.perform(key("ArrowUp"));
    window.perform(key("ArrowRight"));
    window.perform(key("ArrowRight"));
    window.perform(key("Enter"));
    assert_eq!(*window.page_address(), PageAddress::SetFile);
    assert_eq!(window.key_scope(), ActionScope::Page, "the page opened takes the keys");
    window.perform(choose(ActionId::SetSettings));
    assert_eq!(
        *window.page_address(),
        PageAddress::Arrange,
        "the gear pressed again closes the page"
    );
}

#[test]
fn the_songs_button_drops_down_the_songs_by_name_then_add_under_the_songs_name() {
    let mut window = UxWindow::default();
    window.perform(choose(ActionId::Songs));
    let anchor = DropdownAnchor::TopBarButton(ActionId::SongSettings);
    let songs = window.samples.sidebar_sample().songs_by_name();
    let rows = [songs, vec![MSG_WINDOW_ADD_SONG_ROW.to_string()]].concat();
    assert_eq!(dropdown(&window), Some((rows, anchor)));
    window.perform(key("ArrowDown"));
    window.perform(key("Enter"));
    assert!(window.notice.text.contains(ActionTitle::ADD), "{}", window.notice.text);
    assert_eq!(dropdown(&window), None);
}

#[test]
fn export_opens_a_dialog_of_the_export_menus_choices_whose_ok_space_or_enter_asks_for_its_folder() {
    let mut window = UxWindow::default();
    window.perform(choose(ActionId::Export));
    let SubwindowDescription::Open { look, buttons, .. } = window.subwindow.clone() else {
        panic!("Export opens a dialog");
    };
    let PageDescription::List(list) = *look else { panic!("the dialog lists the exports") };
    assert_eq!(list.rows.len(), exports().len());
    assert_eq!(list.chosen, None, "no export is marked chosen: only the cursor marks one");
    let actions: Vec<ActionId> = buttons.iter().map(|button| button.action).collect();
    assert_eq!(actions, [ActionId::ChooseInDialog, ActionId::Cancel]);
    window.perform(choose(ActionId::Cancel));
    assert!(!window.has_subwindow(), "Cancel closes the dialog");
    for (ok, export) in [("Enter", 0), (" ", 1)] {
        window.perform(choose(ActionId::Export));
        for _ in 0..export {
            window.perform(key("ArrowDown"));
        }
        assert_eq!(window.perform(key(ok)), [EngineRequest::ChooseFile(FileChoice::ExportFolder)]);
        assert!(!window.has_subwindow(), "{ok:?} chooses and closes the dialog");
    }
}

#[test]
fn play_lights_the_top_bars_play_and_stop_puts_it_out() {
    let mut window = UxWindow::default();
    assert_eq!(top_button(&mut window, ActionId::Play), Some(ActionStanding::Applies));
    assert_eq!(top_button(&mut window, ActionId::Stop), Some(ActionStanding::Greyed));
    window.perform(choose(ActionId::Play));
    assert_eq!(top_button(&mut window, ActionId::Play), Some(ActionStanding::Lit));
    window.perform(choose(ActionId::Stop));
    assert_eq!(top_button(&mut window, ActionId::Play), Some(ActionStanding::Applies));
}

#[test]
fn space_plays_on_arrange_and_stops_while_something_plays() {
    let mut window = UxWindow::default();
    window.perform(key(" "));
    assert!(window.is_playing());
    window.perform(key(" "));
    assert!(!window.is_playing());
}

#[test]
fn the_back_arrow_stands_over_every_page_but_arrange_and_play_listens_on_a_clips_page() {
    let mut window = UxWindow::default();
    let (track, scene) = ("chords", "intro");
    assert!(!top_bar(&mut window).is_over_arrange);
    window.trail.open(PageAddress::Track { track: track.to_string() });
    assert!(top_bar(&mut window).is_over_arrange);
    window.trail.open(PageAddress::Clip { track: track.to_string(), scene: scene.to_string() });
    assert!(top_bar(&mut window).is_over_arrange);
    assert_eq!(top_button(&mut window, ActionId::Listen), Some(ActionStanding::Applies));
    assert_eq!(top_button(&mut window, ActionId::Play), None);
}

#[test]
fn f1_opens_the_keys_list_and_escape_closes_it_before_the_page_under_it() {
    let mut window = UxWindow::default();
    window.trail.open(PageAddress::Track { track: SAMPLE_TRACK.to_string() });
    window.perform(key("F1"));
    assert!(window.has_subwindow());
    window.perform(key("Escape"));
    assert!(!window.has_subwindow());
    assert_ne!(window.trail.top().address, PageAddress::Arrange);
    window.perform(key("Escape"));
    assert_eq!(window.trail.top().address, PageAddress::Arrange);
}

/// The keys list opened from any area, by F1 or the Keys button, closes by ESC, by F1 again, by the Keys button again
/// and by the button in its corner, leaving the page under it.
#[test]
fn the_keys_list_closes_every_way_from_every_area() {
    let keys_button = || UserInput::Action(ChosenAction { action: ActionId::KeysList });
    let corner_button = UserInput::Action(ChosenAction { action: ActionId::Back });
    let closers = [key("Escape"), key("F1"), keys_button(), corner_button];
    let regions =
        [KeyRegion::Page, KeyRegion::TopBar, KeyRegion::List, KeyRegion::Modes, KeyRegion::Group];
    for region in regions {
        let openers = [key("F1"), keys_button()].into_iter().cycle();
        for (opener, closer) in openers.zip(closers.clone()) {
            let mut window = UxWindow::default();
            window.trail.open(PageAddress::Track { track: SAMPLE_TRACK.to_string() });
            window.perform(UserInput::Region(RegionClick { region }));
            window.perform(opener);
            assert!(window.has_subwindow(), "{region:?}");
            window.perform(closer.clone());
            assert!(!window.has_subwindow(), "{region:?} {closer:?}");
            assert_ne!(window.trail.top().address, PageAddress::Arrange);
        }
    }
}

#[test]
fn a_file_chosen_or_dropped_is_named_in_the_info_bar_as_given_until_the_next_input() {
    let mut window = UxWindow::default();
    let path = "/Users/someone/sets/duck_blur.yml";
    assert_eq!(window.perform(key(O)), Vec::new(), "a plain o opens nothing");
    window.perform(UserInput::Chosen(ChosenPath { path: Some(path.to_string()) }));
    assert_eq!(window.description().info_bar.map(|bar| bar.text).as_deref(), Some(path));
    window.perform(key("ArrowDown"));
    assert_eq!(window.description().info_bar.map(|bar| bar.text).as_deref(), Some(""));
    window.perform(UserInput::Dropped(DroppedFile { path: path.to_string() }));
    assert_eq!(window.description().info_bar.map(|bar| bar.text).as_deref(), Some(path));
}

#[test]
fn open_and_an_export_ask_the_engine_for_its_chooser() {
    let mut window = UxWindow::default();
    let control_o = UserInput::Key(KeyStroke {
        key: O.to_string(),
        code: String::new(),
        modifiers: Modifiers { control: true, ..Modifiers::default() },
    });
    assert_eq!(window.perform(control_o), [EngineRequest::ChooseFile(FileChoice::Open)]);
    let wav = window.perform(choose(ActionId::ExportWav));
    assert_eq!(wav, [EngineRequest::ChooseFile(FileChoice::ExportFolder)]);
    assert_eq!(window.perform(key("F3")), Vec::new(), "F3 opens Help on About");
    let Some(SubwindowDescription::Open { title, tabs, .. }) = window.description().subwindow
    else {
        panic!("F3 opens Help");
    };
    assert_eq!(title, ActionTitle::HELP);
    let chosen = tabs.iter().find(|tab| tab.is_chosen).map(|tab| tab.id);
    assert_eq!(chosen, Some(TabId::About));
    window.perform(key("ArrowLeft"));
    let Some(SubwindowDescription::Open { tabs, .. }) = window.description().subwindow else {
        panic!("Help stays open");
    };
    let chosen = tabs.iter().find(|tab| tab.is_chosen).map(|tab| tab.id);
    assert_eq!(chosen, Some(TabId::KeyboardNavigation), "Left shows the keys");
    window.perform(key("F1"));
    assert!(!window.has_subwindow(), "F1 closes Help");
}

#[test]
fn up_from_the_list_reaches_the_mode_icons_whose_enter_shows_its_mode_and_sends_the_keys_to_its_list(
) {
    let mut window = UxWindow::default();
    let shift_tab = || {
        UserInput::Key(KeyStroke {
            key: "Tab".to_string(),
            code: String::new(),
            modifiers: Modifiers { shift: true, ..Modifiers::default() },
        })
    };
    window.perform(shift_tab());
    assert_eq!(window.key_scope(), ActionScope::Sidebar, "Shift+Tab goes to the sidebar's list");
    for _ in [KeyRegion::List, KeyRegion::Filter, KeyRegion::Group] {
        window.perform(key("ArrowUp"));
    }
    assert!(
        window.is_on_mode_icons(),
        "Up from the list's top passes the filter box and the group"
    );
    window.perform(shift_tab());
    window.perform(shift_tab());
    assert!(window.is_on_mode_icons(), "Shift+Tab comes back to the icons");
    window.perform(key("ArrowLeft"));
    assert_eq!(window.description().sidebar.map(|sidebar| sidebar.mode_cursor), Some(0));
    window.perform(key("ArrowDown"));
    window.perform(key("Enter"));
    let chosen = || window.sidebar().modes.iter().position(|mode| mode.is_chosen);
    assert_eq!(chosen(), usize::try_from(MODES_A_ROW).ok());
    assert_eq!(window.key_scope(), ActionScope::Sidebar);
}

#[test]
fn a_digit_chooses_the_mode_of_its_icon_and_the_brackets_step_a_mode_stopping_at_the_ends() {
    let mut window = UxWindow::default();
    let chosen = |window: &UxWindow| window.sidebar().modes.iter().position(|mode| mode.is_chosen);
    let (first, second, third) = (0, 1, 2);
    let digit = |at: usize| key(KeyChord::ICON_DIGITS[at].name);
    window.perform(digit(second));
    assert_eq!(chosen(&window), Some(second), "a digit on Arrange chooses a mode");
    window.perform(UserInput::Region(RegionClick { region: KeyRegion::Filter }));
    window.perform(digit(third));
    assert_eq!(chosen(&window), Some(second), "a digit in the filter box types");
    window.perform(UserInput::Region(RegionClick { region: KeyRegion::List }));
    window.perform(digit(third));
    assert_eq!(chosen(&window), Some(third));
    window.perform(key(KeyChord::RIGHT_BRACKET.name));
    assert_eq!(chosen(&window), Some(third + 1));
    window.perform(digit(first));
    window.perform(key(KeyChord::LEFT_BRACKET.name));
    assert_eq!(chosen(&window), Some(first), "[ stops at the first mode");
    assert_eq!(window.key_scope(), ActionScope::Sidebar);
}

#[test]
fn a_greyed_action_chosen_does_nothing() {
    let mut window = UxWindow::default();
    window.perform(choose(ActionId::Stop));
    window.perform(choose(ActionId::Play));
    assert!(window.is_playing());
    assert_eq!(window.perform(choose(ActionId::Save)), Vec::new());
}

/// The confirmation open: its title, its box's text where it has one, and the answer under the keys' cursor.
fn confirmation(window: &UxWindow) -> Option<(String, Option<String>, Option<ActionId>)> {
    let SubwindowDescription::Open { title, text_box, button_cursor, .. } = &window.subwindow
    else {
        return None;
    };
    Some((title.clone(), text_box.as_ref().map(|text_box| text_box.text.clone()), *button_cursor))
}

#[test]
fn the_song_pages_save_save_as_and_delete_each_ask_first_and_yes_alone_does_the_action() {
    let mut window = UxWindow::default();
    window.perform(choose(ActionId::SongSettings));
    let PageDescription::Details(page) = window.describe_page() else { panic!("a song's page") };
    assert!(page.buttons.is_empty(), "the window gives the page its buttons");
    let Some(PageDescription::Details(described)) = window.description().page else {
        panic!("the song's page is described");
    };
    let shown: Vec<ActionId> = described.buttons.iter().map(|button| button.action).collect();
    assert_eq!(shown, [ActionId::SaveSong, ActionId::SaveSongAs, ActionId::DeleteSong]);
    let song = window.samples.sidebar_sample().current_song().unwrap_or_default().to_string();
    window.perform(choose(ActionId::DeleteSong));
    assert_eq!(window.samples.sidebar_sample().songs.len(), 1, "the sample set holds one song");
    assert!(window.notice.is_refusal && !window.has_subwindow(), "the last song is refused");
    window.confirm(Confirmation::delete_song(&song, ActionTitle::DELETE));
    let (title, text, cursor) = confirmation(&window).expect("Delete asks first");
    assert!(title.contains(&song), "{title} names the song");
    assert_eq!((text, cursor), (None, Some(ActionId::Yes)));
    window.perform(key("ArrowRight"));
    assert_eq!(confirmation(&window).and_then(|(_, _, cursor)| cursor), Some(ActionId::No));
    window.perform(key("Enter"));
    let is_refused = !window.has_subwindow() && window.notice.text.is_empty();
    assert!(is_refused, "NO refuses and does nothing");
    window.perform(choose(ActionId::SaveSongAs));
    let set_name = window.set_name().to_string();
    assert_eq!(confirmation(&window).and_then(|(_, text, _)| text), Some(set_name));
    let SubwindowDescription::Open { text_box: Some(text_box), .. } = &window.subwindow else {
        panic!("Save As asks the file's name in a box");
    };
    let target = text_box.target;
    window.perform(UserInput::Text(TextEntry { target, text: SAMPLE_TRACK.to_string() }));
    assert_eq!(confirmation(&window).and_then(|(_, text, _)| text), Some(SAMPLE_TRACK.to_string()));
    window.perform(key("Escape"));
    assert!(!window.has_subwindow() && window.notice.text.is_empty(), "ESC refuses");
    window.perform(choose(ActionId::SaveSong));
    window.perform(key("ArrowLeft"));
    window.perform(key("Enter"));
    let notice = &window.notice.text;
    assert!(notice.contains(PageName::SAVE), "YES saves, not built yet: {notice}");
}
