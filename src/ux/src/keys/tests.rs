// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later

use std::ops::RangeInclusive;

use crate::keys::constants::{CONTROL_LETTERS, MARKS, NAMED_KEYS, SPACE, SPACE_BAR};
use crate::keys::key_names::tracker_key;
use crate::window::input::{UiKeyStroke, UiModifiers};

/// The letters and digits, every one of which reaches the page.
const LETTERS: RangeInclusive<char> = 'a'..='z';
const CAPITALS: RangeInclusive<char> = 'A'..='Z';
const DIGITS: RangeInclusive<char> = '0'..='9';

fn stroke(key: &str, modifiers: UiModifiers) -> UiKeyStroke {
    UiKeyStroke { key: key.to_string(), code: String::new(), modifiers, is_held: false }
}

fn plain(key: &str) -> UiKeyStroke {
    stroke(key, UiModifiers::default())
}

fn shifted(key: &str) -> UiKeyStroke {
    stroke(key, UiModifiers { shift: true, ..UiModifiers::default() })
}

#[test]
fn every_letter_digit_and_mark_that_reaches_the_page_is_named_as_itself() {
    for character in LETTERS.chain(DIGITS).chain(MARKS.chars()) {
        let name = character.to_string();
        assert_eq!(tracker_key(&plain(&name)), Some(name.clone()), "{name}");
    }
    for capital in CAPITALS {
        let lowered = capital.to_ascii_lowercase().to_string();
        assert_eq!(
            tracker_key(&shifted(&capital.to_string())),
            Some(lowered),
            "Shift and {capital}"
        );
    }
}

#[test]
fn every_named_key_that_reaches_the_page_has_the_trackers_name_alone_and_with_shift() {
    for (web, alone, with_shift) in NAMED_KEYS {
        assert_eq!(tracker_key(&plain(web)), Some(alone.to_string()), "{web}");
        assert_eq!(tracker_key(&shifted(web)), Some(with_shift.to_string()), "Shift and {web}");
    }
    assert_eq!(tracker_key(&plain(SPACE_BAR)), Some(SPACE.to_string()));
}

#[test]
fn every_control_chord_of_the_tracker_has_its_name() {
    let control = UiModifiers { control: true, ..UiModifiers::default() };
    for (letter, name) in CONTROL_LETTERS {
        assert_eq!(
            tracker_key(&stroke(letter, control)),
            Some(name.to_string()),
            "Control and {letter}"
        );
    }
}

#[test]
fn a_key_not_in_the_list_is_refused_never_guessed() {
    let unlisted = ["F2", "Insert", "ContextMenu", "Dead", "é", "ab"];
    for key in unlisted {
        assert_eq!(tracker_key(&plain(key)), None, "{key}");
    }
    let control = UiModifiers { control: true, ..UiModifiers::default() };
    let unbound = "q";
    assert_eq!(tracker_key(&stroke(unbound, control)), None);
}

#[test]
fn a_command_chord_is_left_to_the_menu_bar() {
    let command = UiModifiers { command: true, ..UiModifiers::default() };
    let open = "o";
    assert_eq!(tracker_key(&stroke(open, command)), None);
}

#[test]
fn a_mark_typed_with_option_is_named_as_the_mark() {
    let option = UiModifiers { alt: true, shift: false, ..UiModifiers::default() };
    let hash = "#";
    assert_eq!(tracker_key(&stroke(hash, option)), Some(hash.to_string()));
}
