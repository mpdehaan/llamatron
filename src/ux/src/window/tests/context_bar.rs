// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The context bar over every page: the llama, which shows Arrange, the places of the things that belong to the page
//! shown, each of which shows its own page by a click or ENTER, and the squares of Help and of the legend; and ESC,
//! which shows the page looked at before.

use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::KeyRegion;
use llamatron_strings::labels::PageName;
use llamatron_strings::text::window::ActionTitle;

use super::choose;
use crate::actions::title;
use crate::testing::constants::{TEST_SCENE, TEST_TRACK};
use crate::testing::{UiDescriptionReader, UiReaderOpening};
use crate::window::input::UiClickCount;

/// The names on the tests' set's context bar: the clip on the tests' track in the tests' scene; a pattern that the bass
/// alone plays; another pattern; and the first scale.
pub(super) mod test_names {
    pub(in crate::window::tests) const CLIP: &str = "stabs";
    pub(in crate::window::tests) const PATTERN: &str = "bounce";
    pub(super) const PATTERN_TRACK: &str = "bass";
    pub(super) const OTHER_PATTERN: &str = "drive";
    pub(in crate::window::tests) const SCALE: &str = "G Major";
}
use test_names::{CLIP, OTHER_PATTERN, PATTERN, PATTERN_TRACK, SCALE};

/// The words of the bar's places for the tests' clip, from the left.
const OF_CLIP: [(&str, &str); 3] =
    [(PageName::SCENE, TEST_SCENE), (PageName::TRACK, TEST_TRACK), PLACE_OF_CLIP];
const PLACE_OF_CLIP: (&str, &str) = (PageName::CLIP, CLIP);

/// The most presses of an arrow from any place of a page past its edge.
const MOST_PRESSES: usize = 150;

/// A page opened a way: the way, the words of the bar's places over it, and the kind of the one lit.
struct UiContextCase {
    name: &'static str,
    open: UiReaderOpening,
    places: &'static [(&'static str, &'static str)],
    shown: Option<&'static str>,
}

/// The page of a row of the sidebar's list, opened from there by a click.
pub(super) fn open_row(reader: &mut UiDescriptionReader, mode: &str, row: &str) {
    reader.show_mode(mode);
    reader.click(row, UiClickCount::Single);
}

/// The page of the tests' clip, opened from Arrange.
pub(super) fn on_clip() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double);
    reader
}

/// The page of a clip's track, opened from the clip's.
pub(super) fn on_clips_track() -> UiDescriptionReader {
    let mut reader = on_clip();
    reader.click_context(PageName::TRACK);
    reader
}

/// The page of the tests' track, opened from its header.
pub(super) fn on_track() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    reader.click(TEST_TRACK, UiClickCount::Double);
    reader
}

/// The page of the tests' scene, opened from its header.
pub(super) fn on_scene() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    reader.click(TEST_SCENE, UiClickCount::Double);
    reader
}

/// The page of a pattern, opened from the sidebar over the tests' clip's.
pub(super) fn on_sidebars_pattern() -> UiDescriptionReader {
    let mut reader = on_clip();
    open_row(&mut reader, PageName::PATTERNS, PATTERN);
    reader
}

/// The page of a scale, opened from the sidebar over the tests' clip's.
pub(super) fn on_sidebars_scale() -> UiDescriptionReader {
    let mut reader = on_clip();
    open_row(&mut reader, PageName::SCALES, SCALE);
    reader
}

/// The set's page.
fn on_set_page() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    reader.send(choose(Command::SongSettings));
    reader
}

/// The places of a pattern of the sidebar.
const OF_PATTERN: [(&str, &str); 2] =
    [(PageName::TRACK, PATTERN_TRACK), (PageName::PATTERN, PATTERN)];

/// The bar over a page of each kind, by the way the page was opened.
fn context_cases() -> Vec<UiContextCase> {
    vec![
        UiContextCase { name: "Arrange", open: UiDescriptionReader::new, places: &[], shown: None },
        UiContextCase {
            name: "a clip",
            open: on_clip,
            places: &OF_CLIP,
            shown: Some(PageName::CLIP),
        },
        UiContextCase {
            name: "a clip's track",
            open: on_clips_track,
            places: &OF_CLIP,
            shown: Some(PageName::TRACK),
        },
        UiContextCase {
            name: "a track",
            open: on_track,
            places: &[(PageName::TRACK, TEST_TRACK)],
            shown: Some(PageName::TRACK),
        },
        UiContextCase {
            name: "a scene",
            open: on_scene,
            places: &[(PageName::SCENE, TEST_SCENE)],
            shown: Some(PageName::SCENE),
        },
        UiContextCase {
            name: "a pattern of the sidebar",
            open: on_sidebars_pattern,
            places: &OF_PATTERN,
            shown: Some(PageName::PATTERN),
        },
        UiContextCase {
            name: "a scale of the sidebar",
            open: on_sidebars_scale,
            places: &[(PageName::SCALE, SCALE)],
            shown: Some(PageName::SCALE),
        },
        UiContextCase { name: "the set's page", open: on_set_page, places: &[], shown: None },
    ]
}

/// The bar names what belongs to the page shown by what the page was opened from: a clip's scene and track, and never
/// its pattern, whose name the clip has; a track alone; a pattern of the sidebar with the one track that plays it, and
/// no clip; a scale alone; and nothing on Arrange and the set's page.
#[test]
fn the_context_bar_names_what_belongs_to_the_page_shown() {
    for UiContextCase { name, open, places, shown } in context_cases() {
        let reader = open();
        assert_eq!(reader.context(), places, "{name}");
        assert_eq!(reader.shown_place().map(|(kind, _)| kind), shown, "{name}");
    }
}

/// A click on each place of a clip's bar shows its page and moves no place; a click on the llama shows Arrange.
#[test]
fn a_click_on_a_place_shows_its_page_and_the_llama_shows_arrange() {
    let mut reader = on_clip();
    for kind in [PageName::SCENE, PageName::TRACK, PageName::CLIP] {
        reader.click_context(kind);
        assert_eq!(reader.context(), OF_CLIP, "{kind}: every place is as it was");
        assert_eq!(reader.shown_place().map(|(shown, _)| shown), Some(kind));
    }
    reader.click_button(KeyRegion::ContextBar, Command::BackToArrange);
    assert!(reader.is_on_arrange());
    let bar = reader.context_bar().expect("the bar is shown");
    assert_eq!((bar.llama_word.as_str(), bar.is_on_arrange), ("HOME", true));
    assert!(reader.cursor().is_some(), "the keys are on Arrange, its cursor shown");
}

/// A page comes back by its place as a person left it, its cursor where it was.
#[test]
fn a_page_shown_again_by_its_place_has_its_cursor_where_it_was() {
    let mut reader = on_clip();
    reader.move_to(CLIP);
    let cursor = reader.cursor();
    reader.click_context(PageName::TRACK);
    reader.click_context(PageName::CLIP);
    assert_eq!(reader.cursor(), cursor);
}

/// ESC shows the page looked at before, each page once, and Arrange at the end: from a clip to its track and back
/// twice, two ESC show Arrange.
#[test]
fn esc_shows_the_page_looked_at_before_each_once_and_then_arrange() {
    let mut reader = on_clip();
    for kind in [PageName::TRACK, PageName::CLIP, PageName::TRACK] {
        reader.click_context(kind);
    }
    reader.press(Key::Escape);
    assert_eq!(reader.shown_place(), Some(PLACE_OF_CLIP), "the clip was looked at before");
    reader.press(Key::Escape);
    assert!(reader.is_on_arrange());
}

/// From a pattern of the sidebar a click on a second one and one ESC show the page left for the sidebar, with its bar.
#[test]
fn esc_from_a_row_of_the_sidebar_shows_the_page_left_for_the_sidebar() {
    let mut reader = on_sidebars_pattern();
    open_row(&mut reader, PageName::PATTERNS, OTHER_PATTERN);
    assert_eq!(reader.shown_place(), Some((PageName::PATTERN, OTHER_PATTERN)));
    reader.press(Key::Escape);
    assert_eq!(reader.shown_place(), Some(PLACE_OF_CLIP));
    assert_eq!(reader.context(), OF_CLIP);
}

/// The row of the page shown is lit in the sidebar only where the page was opened from there: a clip that plays the
/// pattern leaves the pattern's row as it was.
#[test]
fn a_row_of_the_sidebar_is_shown_open_only_where_its_page_was_opened_from_it() {
    let open_row = |reader: &UiDescriptionReader| -> Option<String> {
        let list = &reader.sidebar()?.list;
        let row = list.rows.iter().find(|row| Some(row.target) == list.chosen)?;
        Some(row.name().to_string())
    };
    assert_eq!(open_row(&on_sidebars_pattern()).as_deref(), Some(PATTERN));
    let mut reader = on_clip();
    reader.click_mode(PageName::PATTERNS);
    assert_eq!(open_row(&reader), None);
}

fn go_up_to_context_bar(reader: &mut UiDescriptionReader) {
    let mut presses = 0;
    while reader.keys_region() != KeyRegion::ContextBar && presses < MOST_PRESSES {
        reader.press(Key::Up);
        presses += 1;
    }
    assert_eq!(reader.keys_region(), KeyRegion::ContextBar);
}

/// Up from the top of a page goes on to the bar, its cursor on the place of the page shown, and Up again to the top bar;
/// Left and Right move along the llama, the things and the two columns at its right end, and Up and Down in a column;
/// ENTER does what the cursor is on; and Down from the top bar goes back to the bar and then to the page.
#[test]
fn the_keys_reach_the_context_bar_by_up_and_move_along_it() {
    let mut reader = on_clip();
    go_up_to_context_bar(&mut reader);
    reader.arrow_to(Key::Left, PageName::TRACK);
    reader.arrow_to(Key::Right, PageName::CLIP);
    reader.arrow_to(Key::Right, title(Command::MidiRecording));
    reader.arrow_to(Key::Down, title(Command::AuditionNotes));
    reader.press(Key::Enter);
    let audition = reader.stacked_button(Command::AuditionNotes);
    assert_eq!(audition.availability, Availability::Enabled, "ENTER turns Audition notes off");
    reader.arrow_to(Key::Right, ActionTitle::HELP);
    reader.arrow_to(Key::Left, title(Command::MidiRecording));
    reader.arrow_to(Key::Right, ActionTitle::HELP);
    reader.arrow_at_edge(Key::Right);
    reader.arrow_to(Key::Down, ActionTitle::LEGEND);
    reader.press(Key::Enter);
    assert!(reader.legend_entries().is_empty(), "ENTER on L hides the legend");
    reader.arrow_to(Key::Up, ActionTitle::HELP);
    reader.press(Key::Up);
    assert_eq!(reader.keys_region(), KeyRegion::TopBar);
    reader.arrow_to(Key::Down, PageName::CLIP);
    reader.press(Key::Down);
    assert_eq!(reader.keys_region(), KeyRegion::Page);
    go_up_to_context_bar(&mut reader);
    reader.arrow_to(Key::Left, PageName::TRACK);
    reader.press(Key::Enter);
    assert_eq!(reader.shown_place(), Some((PageName::TRACK, TEST_TRACK)));
    assert_eq!(reader.keys_region(), KeyRegion::Page);
    go_up_to_context_bar(&mut reader);
    reader.arrow_to(Key::Left, PageName::SCENE);
    reader.arrow_to(Key::Left, ActionTitle::BACK_TO_ARRANGE);
    reader.arrow_at_edge(Key::Left);
    reader.press(Key::Enter);
    assert!(reader.is_on_arrange());
}
