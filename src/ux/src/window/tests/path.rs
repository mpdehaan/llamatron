// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The path over every page (3381 A): a part for each page open from Arrange, a click on a part's name showing its page
//! and closing every page over it, its circle and the sidebar heading's in their colors (3394); and the top bar's Back
//! right after Back to Arrange, its arrow alone, naming ESC under the pointer and doing what ESC does, greyed where ESC
//! does nothing.

use llamatron_core::editing::icon::Icon;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_model::pages::page::PageGroup;
use llamatron_session::input::key::Key;
use llamatron_strings::text::labels::PageName;
use llamatron_strings::text::legends::KeyName;
use llamatron_strings::text::window::{
    ActionTitle, MSG_WINDOW_ACTION_HINT, MSG_WINDOW_ARRANGE_CAPTION,
};
use llamatron_strings::{fill, named};

use super::choose;
use crate::testing::constants::{TEST_SCENE, TEST_TRACK};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;

/// A pattern of the tests' set, opened from the sidebar, and the words of its part of the path; the track's part of
/// the path, and the part of the clip of the tests' track in the tests' scene; the parts of the path on a clip's
/// pattern: Arrange's, the clip's and the pattern's.
pub(super) mod test_names {
    pub(in crate::window::tests) const PATTERN: &str = "bounce";
    pub(in crate::window::tests) const PATTERN_PART: &str = "PATTERN: bounce";
    pub(super) const TRACK_PART: &str = "TRACK: chords";
    pub(super) const CLIP_NAME: &str = "(Track: chords, Scene: intro)";
    pub(super) const PARTS_ON_CLIPS_PATTERN: usize = 3;
}
use test_names::{CLIP_NAME, PARTS_ON_CLIPS_PATTERN, PATTERN, PATTERN_PART, TRACK_PART};

/// The reader on the tests' track's page, opened from Arrange, with a pattern opened over it from the sidebar.
fn on_pattern_over_track() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(TEST_TRACK, UiClickCount::Double), "the track opens");
    assert!(reader.click_mode("Patterns"));
    assert!(reader.click(PATTERN, UiClickCount::Single), "the pattern opens from the sidebar");
    reader
}

#[test]
fn arrange_alone_shows_its_own_word_as_the_path() {
    let reader = UiDescriptionReader::new();
    assert_eq!(reader.path(), vec![MSG_WINDOW_ARRANGE_CAPTION.to_string()]);
}

#[test]
fn a_page_opened_from_the_sidebar_stands_after_the_page_it_was_opened_on_and_esc_goes_back_to_it() {
    let mut reader = on_pattern_over_track();
    let expected = [MSG_WINDOW_ARRANGE_CAPTION, TRACK_PART, PATTERN_PART];
    assert_eq!(reader.path(), expected.map(String::from), "the whole trail of pages open");
    reader.press(Key::Escape);
    assert_eq!(reader.caption().as_deref(), Some(TRACK_PART), "ESC goes back one part");
}

#[test]
fn a_click_on_a_name_in_the_path_shows_its_page_and_closes_every_page_over_it() {
    let mut reader = on_pattern_over_track();
    assert!(reader.click_path_part(TEST_TRACK), "the track's name is a part of the path");
    assert_eq!(reader.path(), [MSG_WINDOW_ARRANGE_CAPTION, TRACK_PART].map(String::from));
    assert!(reader.click_path_part(TEST_TRACK), "the page shown is a part of the path too");
    assert_eq!(reader.caption().as_deref(), Some(TRACK_PART), "a click on it leaves it shown");
    assert!(reader.click_path_part(MSG_WINDOW_ARRANGE_CAPTION));
    assert_eq!(reader.path(), vec![MSG_WINDOW_ARRANGE_CAPTION.to_string()], "Arrange alone");
}

#[test]
fn a_click_on_a_clips_track_and_scene_in_the_path_shows_the_clips_page_from_its_pattern() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Single));
    reader.press(Key::Enter);
    let clip_part = reader.caption().unwrap_or_default();
    assert!(clip_part.ends_with(CLIP_NAME), "the clip's page opens: {clip_part}");
    // Down from the Settings tab reaches the clip's Name, and Down again its first pattern.
    reader.press(Key::Down);
    reader.press(Key::Down);
    reader.press(Key::Enter);
    assert_eq!(
        reader.path().len(),
        PARTS_ON_CLIPS_PATTERN,
        "the clip's pattern opens over it: {:?}",
        reader.path()
    );
    assert!(reader.click_path_part(CLIP_NAME), "the clip's track and scene are one part");
    assert_eq!(reader.caption(), Some(clip_part), "the clip's page shows again");
}

/// The color the top bar's stripe and the path's circle show (3394): the page's group's, as the page declares it; none
/// of a group on Arrange's own grid, where both show the window's own gray.
fn page_color(reader: &UiDescriptionReader) -> Option<PageGroup> {
    reader.details().map(|details| details.color)
}

#[test]
fn the_paths_circle_takes_the_color_the_stripe_shows_on_each_page() {
    let mut reader = UiDescriptionReader::new();
    assert_eq!(page_color(&reader), None, "Arrange's grid: the window's own gray");
    assert!(reader.click(TEST_TRACK, UiClickCount::Double), "the track opens");
    assert_eq!(page_color(&reader), Some(PageGroup::Arrange), "a track's page");
    assert!(reader.click_mode(PageName::PATTERNS));
    assert!(reader.click(PATTERN, UiClickCount::Single), "the pattern opens from the sidebar");
    assert_eq!(page_color(&reader), Some(PageGroup::Patterns), "a pattern's page");
}

#[test]
fn the_sidebar_headings_circle_takes_the_color_of_the_mode_chosen() {
    let mut reader = UiDescriptionReader::new();
    let chosen_color = |reader: &UiDescriptionReader| {
        let modes = reader.sidebar().map(|sidebar| sidebar.modes.clone()).unwrap_or_default();
        modes.into_iter().find(|mode| mode.is_chosen).map(|mode| mode.color)
    };
    for (mode, color) in
        [(PageName::PATTERNS, PageGroup::Patterns), (PageName::GROOVES, PageGroup::Grooves)]
    {
        assert!(reader.click_mode(mode), "{mode} is a mode");
        assert_eq!(chosen_color(&reader), Some(color), "{mode}'s heading");
    }
}

#[test]
fn the_top_bars_back_stands_after_back_to_arrange_greyed_where_esc_does_nothing_and_goes_back_one_page(
) {
    let back = |reader: &UiDescriptionReader| {
        let buttons = reader.top_bar().map(|bar| bar.arrange_buttons.clone()).unwrap_or_default();
        let order: Vec<Command> = buttons.iter().map(|button| button.action).collect();
        assert_eq!(
            order,
            vec![Command::BackToArrange, Command::Back],
            "Back after Back to Arrange"
        );
        let button = buttons.into_iter().find(|button| button.action == Command::Back);
        let button = button.expect("Back stands in the top bar");
        assert_eq!((button.icon, button.face), (Some(Icon::ArrowLeft), None), "the arrow alone");
        let hint = named(
            MSG_WINDOW_ACTION_HINT,
            &[(fill::ACTION, ActionTitle::BACK.into()), (fill::KEY, KeyName::ESCAPE.into())],
        );
        assert_eq!(button.hint, hint, "its key under the pointer");
        button.availability
    };
    assert_eq!(back(&UiDescriptionReader::new()), Availability::Disabled, "greyed on Arrange");
    let mut reader = on_pattern_over_track();
    assert_eq!(back(&reader), Availability::Enabled);
    reader.send(choose(Command::Back));
    assert_eq!(reader.caption().as_deref(), Some(TRACK_PART), "Back does what ESC does");
}
