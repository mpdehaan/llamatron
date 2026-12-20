// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's Listen goes on with the pattern chosen in the sidebar, as a person moves along the Patterns list while
//! listening (3550 A): by a click on another pattern's row and by Down onto it; nothing starts where nothing listens.

use llamatron_playback::realtime::preview::PreviewSource;
use llamatron_session::input::key::Key;
use llamatron_strings::messages::MSG_LISTENING_TO_PATTERN;
use llamatron_strings::{fill, named};

use super::*;
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;

/// The Patterns list shown and the page of its first pattern shown by a click on its row, with the two first patterns'
/// names, the second right under the first.
fn first_pattern_shown() -> (UiDescriptionReader, String, String) {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_mode("Patterns"));
    let rows = reader.sidebar_rows();
    let set = reader.window().session.document.setlist();
    let mut patterns = rows.into_iter().filter(|row| set.pattern(row).is_some());
    let first = patterns.next().expect("the tests' set has a pattern");
    let second = patterns.next().expect("the tests' set has two patterns");
    assert!(reader.click(&first, UiClickCount::Single));
    assert_eq!(*reader.window().page_address(), PageAddress::pattern(&first), "its page shows");
    (reader, first, second)
}

/// Whether the status says a pattern's Listen plays, in whatever scale.
fn says_listening_to(reader: &UiDescriptionReader, pattern: &str) -> bool {
    let said = named(MSG_LISTENING_TO_PATTERN, &[(fill::NAME, pattern.into())]);
    reader.status().is_some_and(|status| status.text.starts_with(&said))
}

/// Listen on the pattern's page, by the page's Listen.
fn listen(reader: &mut UiDescriptionReader, pattern: &str) {
    reader.send(choose(Command::Listen));
    assert!(says_listening_to(reader, pattern), "{:?}", reader.status());
}

/// The pattern the preview plays the Listen of, if one.
fn listened_pattern(reader: &UiDescriptionReader) -> Option<String> {
    match reader.window().session.playback.preview().playing()? {
        PreviewSource::Pattern(listened) => Some(listened.pattern.clone()),
        _ => None,
    }
}

/// While a pattern's Listen plays, a click on another pattern's row in the sidebar shows its page and plays its Listen
/// in place of the first, the status naming it.
#[test]
fn a_click_on_another_patterns_row_while_listening_listens_to_that_pattern() {
    let (mut reader, first, second) = first_pattern_shown();
    listen(&mut reader, &first);
    assert!(reader.click(&second, UiClickCount::Single));
    assert_eq!(*reader.window().page_address(), PageAddress::pattern(&second), "its page shows");
    assert_eq!(listened_pattern(&reader), Some(second.clone()), "its Listen plays");
    assert!(says_listening_to(&reader, &second), "{:?}", reader.status());
}

/// While a pattern's Listen plays, Down in the sidebar onto the next pattern's row plays that pattern's Listen.
#[test]
fn down_onto_the_next_patterns_row_while_listening_listens_to_that_pattern() {
    let (mut reader, first, second) = first_pattern_shown();
    listen(&mut reader, &first);
    reader.press(Key::Down);
    assert_eq!(*reader.window().page_address(), PageAddress::pattern(&second), "its page shows");
    assert_eq!(listened_pattern(&reader), Some(second), "its Listen plays");
}

/// With nothing listened to, a click on another pattern's row shows its page and plays nothing.
#[test]
fn a_click_on_another_patterns_row_with_nothing_listened_to_plays_nothing() {
    let (mut reader, _, second) = first_pattern_shown();
    assert!(reader.click(&second, UiClickCount::Single));
    assert_eq!(*reader.window().page_address(), PageAddress::pattern(&second), "its page shows");
    assert!(!reader.window().is_playing(), "nothing plays");
}
