// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The line over every page: the llama, which shows Arrange, and the places of the things that belong to the page
//! shown, each of which shows its own page by a click or ENTER; and ESC, which shows the page looked at before.

use llamatron_model::commands::command::Command;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::KeyRegion;
use llamatron_strings::labels::PageName;

use super::choose;
use super::song_wizard::is_on_arrange;
use crate::testing::constants::{TEST_SCENE, TEST_TRACK};
use crate::testing::{UiDescriptionReader, UiReaderOpening};
use crate::window::input::UiClickCount;

/// The names on the tests' set's line: the tests' track's instrument and the clip in the tests' scene; a pattern that
/// the bass alone plays, with the bass's instrument; another pattern; and the first scale and the first mixer.
pub(super) mod test_names {
    pub(in crate::window::tests) const INSTRUMENT: &str = "Asheville";
    pub(in crate::window::tests) const CLIP: &str = "stabs";
    pub(in crate::window::tests) const PATTERN: &str = "bounce";
    pub(super) const PATTERN_TRACK: &str = "bass";
    pub(super) const PATTERN_INSTRUMENT: &str = "Basic";
    pub(super) const OTHER_PATTERN: &str = "drive";
    pub(super) const SCALE: &str = "G Major";
}
use test_names::{
    CLIP, INSTRUMENT, OTHER_PATTERN, PATTERN, PATTERN_INSTRUMENT, PATTERN_TRACK, SCALE,
};

/// The words of the line's places for the tests' clip, from the left.
const OF_CLIP: [(&str, &str); 4] = [
    (PageName::CLIP, CLIP),
    (PageName::SCENE, TEST_SCENE),
    (PageName::TRACK, TEST_TRACK),
    (PageName::INSTRUMENT, INSTRUMENT),
];

/// The most presses of Up from any place of a page to the line over it.
const MOST_UPS: usize = 40;

/// A page opened a way: the way, the words of the line's places over it, and the kind of the one in reverse video.
struct UiLineCase {
    name: &'static str,
    open: UiReaderOpening,
    places: &'static [(&'static str, &'static str)],
    shown: Option<&'static str>,
}

/// The page of a row of the sidebar's list, opened from there by a click.
fn open_row(reader: &mut UiDescriptionReader, mode: &str, row: &str) {
    assert!(reader.show_mode(mode), "the sidebar has {mode}");
    assert!(reader.click(row, UiClickCount::Single), "the list has {row}");
}

/// The page of the tests' clip, opened from Arrange.
pub(super) fn on_clip() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double), "the clip opens");
    reader
}

/// The page of the tests' clip's first pattern, opened from the clip's.
pub(super) fn on_clips_pattern() -> UiDescriptionReader {
    let mut reader = on_clip();
    assert!(reader.move_to(CLIP), "the clip lists its pattern");
    reader.press(Key::Enter);
    reader
}

/// The page of a clip's instrument, opened from the clip's.
pub(super) fn on_clips_instrument() -> UiDescriptionReader {
    let mut reader = on_clip();
    assert!(reader.click_context(PageName::INSTRUMENT));
    reader
}

/// The page of the tests' track, opened from its header.
pub(super) fn on_track() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(TEST_TRACK, UiClickCount::Double), "the track opens");
    reader
}

/// The page of the tests' scene, opened from its header.
pub(super) fn on_scene() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(TEST_SCENE, UiClickCount::Double), "the scene opens");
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
    reader.send(choose(Command::SetSettings));
    reader
}

/// The places of a clip's pattern, of a track and of a pattern of the sidebar.
const OF_CLIPS_PATTERN: [(&str, &str); 5] =
    [OF_CLIP[0], OF_CLIP[1], OF_CLIP[2], OF_CLIP[3], (PageName::PATTERN, CLIP)];
const OF_TRACK: [(&str, &str); 2] =
    [(PageName::TRACK, TEST_TRACK), (PageName::INSTRUMENT, INSTRUMENT)];
const OF_PATTERN: [(&str, &str); 3] = [
    (PageName::TRACK, PATTERN_TRACK),
    (PageName::INSTRUMENT, PATTERN_INSTRUMENT),
    (PageName::PATTERN, PATTERN),
];

/// The line over a page of each kind, by the way the page was opened.
fn line_cases() -> Vec<UiLineCase> {
    vec![
        UiLineCase { name: "Arrange", open: UiDescriptionReader::new, places: &[], shown: None },
        UiLineCase { name: "a clip", open: on_clip, places: &OF_CLIP, shown: Some(PageName::CLIP) },
        UiLineCase {
            name: "a clip's instrument",
            open: on_clips_instrument,
            places: &OF_CLIP,
            shown: Some(PageName::INSTRUMENT),
        },
        UiLineCase {
            name: "a clip's pattern",
            open: on_clips_pattern,
            places: &OF_CLIPS_PATTERN,
            shown: Some(PageName::PATTERN),
        },
        UiLineCase {
            name: "a track",
            open: on_track,
            places: &OF_TRACK,
            shown: Some(PageName::TRACK),
        },
        UiLineCase {
            name: "a scene",
            open: on_scene,
            places: &[(PageName::SCENE, TEST_SCENE)],
            shown: Some(PageName::SCENE),
        },
        UiLineCase {
            name: "a pattern of the sidebar",
            open: on_sidebars_pattern,
            places: &OF_PATTERN,
            shown: Some(PageName::PATTERN),
        },
        UiLineCase {
            name: "a scale of the sidebar",
            open: on_sidebars_scale,
            places: &[(PageName::SCALE, SCALE)],
            shown: Some(PageName::SCALE),
        },
        UiLineCase { name: "the set's page", open: on_set_page, places: &[], shown: None },
    ]
}

/// The line names what belongs to the page shown by what the page was opened from: a clip's scene, track and
/// instrument, and never its pattern, whose name the clip has; a track's instrument; a pattern of the sidebar with the
/// one track that plays it, and no clip; a scale alone; and nothing over Arrange and the set's page.
#[test]
fn the_line_names_what_belongs_to_the_page_shown() {
    for UiLineCase { name, open, places, shown } in line_cases() {
        let reader = open();
        assert_eq!(reader.context(), places, "{name}");
        assert_eq!(reader.shown_place().map(|(kind, _)| kind), shown, "{name}");
    }
}

/// A click on each place of a clip's line shows its page and moves no place; a click on the llama shows Arrange.
#[test]
fn a_click_on_a_place_shows_its_page_and_the_llama_shows_arrange() {
    let mut reader = on_clip();
    let kinds = [PageName::INSTRUMENT, PageName::SCENE, PageName::TRACK, PageName::CLIP];
    for kind in kinds {
        assert!(reader.click_context(kind), "the line has {kind}");
        assert_eq!(reader.context(), OF_CLIP, "{kind}: every place is as it was");
        assert_eq!(reader.shown_place().map(|(shown, _)| shown), Some(kind));
    }
    reader.click_button(KeyRegion::ContextBar, Command::BackToArrange);
    assert!(is_on_arrange(&reader));
    let bar = reader.context_bar().expect("the line is shown");
    assert_eq!((bar.llama_word.as_str(), bar.is_on_arrange), ("HOME", true));
    assert!(reader.cursor().is_some(), "the keys are on Arrange, its cursor shown");
}

/// A page comes back by its place as a person left it, its cursor where it was.
#[test]
fn a_page_shown_again_by_its_place_has_its_cursor_where_it_was() {
    let mut reader = on_clip();
    assert!(reader.move_to(CLIP), "the clip lists its pattern");
    let cursor = reader.cursor();
    assert!(reader.click_context(PageName::INSTRUMENT));
    assert!(reader.click_context(PageName::CLIP));
    assert_eq!(reader.cursor(), cursor);
}

/// ESC shows the page looked at before, each page once, and Arrange at the end: from a clip to its instrument and back
/// twice, two ESC show Arrange.
#[test]
fn esc_shows_the_page_looked_at_before_each_once_and_then_arrange() {
    let mut reader = on_clip();
    for kind in [PageName::INSTRUMENT, PageName::CLIP, PageName::INSTRUMENT] {
        assert!(reader.click_context(kind));
    }
    reader.press(Key::Escape);
    assert_eq!(reader.shown_place(), Some(OF_CLIP[0]), "the clip was looked at before");
    reader.press(Key::Escape);
    assert!(is_on_arrange(&reader));
}

/// From a pattern of the sidebar a click on a second one and one ESC show the page left for the sidebar, with its line.
#[test]
fn esc_from_a_row_of_the_sidebar_shows_the_page_left_for_the_sidebar() {
    let mut reader = on_sidebars_pattern();
    open_row(&mut reader, PageName::PATTERNS, OTHER_PATTERN);
    assert_eq!(reader.shown_place(), Some((PageName::PATTERN, OTHER_PATTERN)));
    reader.press(Key::Escape);
    assert_eq!(reader.shown_place(), Some(OF_CLIP[0]));
    assert_eq!(reader.context(), OF_CLIP);
}

/// The row of the page shown is in reverse video in the sidebar only where the page was opened from there: a clip's own
/// pattern leaves its row as it was.
#[test]
fn a_row_of_the_sidebar_is_shown_open_only_where_its_page_was_opened_from_it() {
    let open_row = |reader: &UiDescriptionReader| -> Option<String> {
        let list = &reader.sidebar()?.list;
        let row = list.rows.iter().find(|row| Some(row.target) == list.chosen)?;
        Some(row.name().to_string())
    };
    assert_eq!(open_row(&on_sidebars_pattern()).as_deref(), Some(PATTERN));
    let mut reader = on_clips_pattern();
    assert!(reader.click_mode(PageName::PATTERNS));
    assert_eq!(open_row(&reader), None);
}

/// Up from the top of a page goes on to the line, its cursor on the place of the page shown; Left and Right move along
/// the llama and the places that are not blank; ENTER shows the page there; and Down goes back to the page.
#[test]
fn the_keys_reach_the_line_by_up_and_move_along_it() {
    let mut reader = on_clip();
    let cursor = |reader: &UiDescriptionReader| reader.context_bar().and_then(|bar| bar.cursor);
    let go_up = |reader: &mut UiDescriptionReader| {
        let mut presses = 0;
        while cursor(reader).is_none() && presses < MOST_UPS {
            reader.press(Key::Up);
            presses += 1;
        }
    };
    go_up(&mut reader);
    let after_llama = |kind: &str| {
        OF_CLIP.iter().position(|(each, _)| *each == kind).map(|at| at.saturating_add(1))
    };
    assert_eq!(cursor(&reader), after_llama(PageName::CLIP));
    reader.press(Key::Right);
    reader.press(Key::Right);
    assert_eq!(cursor(&reader), after_llama(PageName::TRACK));
    reader.press(Key::Enter);
    assert_eq!(reader.shown_place(), Some((PageName::TRACK, TEST_TRACK)));
    reader.press(Key::Down);
    assert_eq!(cursor(&reader), None, "the keys are on the page");
    go_up(&mut reader);
    for _ in 0..=OF_CLIP.len() {
        reader.press(Key::Left);
    }
    assert_eq!(cursor(&reader), Some(0), "on the llama");
    reader.press(Key::Enter);
    assert!(is_on_arrange(&reader));
}
