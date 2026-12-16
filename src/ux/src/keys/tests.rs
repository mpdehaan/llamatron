// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later

use std::ops::RangeInclusive;

use llamatron_session::commands::keys::is_bound;
use llamatron_session::input::key::Key;

use crate::keys::key_names::{key_of, MARKS, NAMED_KEYS, SPACE_BAR, TYPE_SIZE_KEYS};
use crate::window::input::{UiKeyStroke, UiModifiers};

/// The letters and digits, every one of which reaches the page.
const LETTERS: RangeInclusive<char> = 'a'..='z';
const CAPITALS: RangeInclusive<char> = 'A'..='Z';
const DIGITS: RangeInclusive<char> = '0'..='9';

fn stroke(key: &str, modifiers: UiModifiers) -> UiKeyStroke {
    UiKeyStroke { key: key.to_string(), modifiers, is_held: false }
}

fn plain(key: &str) -> UiKeyStroke {
    stroke(key, UiModifiers::default())
}

fn shifted(key: &str) -> UiKeyStroke {
    stroke(key, UiModifiers { shift: true, ..UiModifiers::default() })
}

#[test]
fn every_letter_digit_and_mark_that_reaches_the_page_is_its_own_key() {
    for character in LETTERS.chain(DIGITS).chain(MARKS.chars()) {
        let name = character.to_string();
        assert_eq!(key_of(&plain(&name)), Some(Key::Character(character)), "{name}");
    }
    for capital in CAPITALS {
        let lowered = capital.to_ascii_lowercase();
        assert_eq!(
            key_of(&shifted(&capital.to_string())),
            Some(Key::Character(lowered)),
            "Shift and {capital}"
        );
    }
}

#[test]
fn every_named_key_that_reaches_the_page_is_its_key_alone_and_with_shift() {
    for (web, alone, with_shift) in NAMED_KEYS {
        assert_eq!(key_of(&plain(web)), Some(alone), "{web}");
        assert_eq!(key_of(&shifted(web)), Some(with_shift), "Shift and {web}");
    }
    assert_eq!(key_of(&plain(SPACE_BAR)), Some(Key::Space));
}

/// Every letter a command is pressed with under Control is that key, whether the letter comes in capitals or not, so
/// that Caps Lock never changes it; any other letter with Control is refused.
#[test]
fn every_control_letter_of_the_key_table_is_its_key() {
    let control = UiModifiers { control: true, ..UiModifiers::default() };
    for letter in LETTERS {
        let key = Key::Control(letter);
        let taken = is_bound(key).then_some(key);
        for name in [letter, letter.to_ascii_uppercase()].map(String::from) {
            assert_eq!(key_of(&stroke(&name, control)), taken, "Control and {name}");
        }
    }
}

#[test]
fn the_type_size_keys_are_taken_with_control_or_command() {
    let control = UiModifiers { control: true, ..UiModifiers::default() };
    let command = UiModifiers { command: true, ..UiModifiers::default() };
    for (web, mark) in TYPE_SIZE_KEYS {
        assert_eq!(key_of(&stroke(web, control)), Some(Key::Control(mark)), "Control and {web}");
        assert_eq!(key_of(&stroke(web, command)), Some(Key::Command(mark)), "Command and {web}");
    }
}

#[test]
fn a_key_not_in_the_list_is_refused_never_guessed() {
    let unlisted = ["F2", "Insert", "ContextMenu", "Dead", "é", "ab"];
    for key in unlisted {
        assert_eq!(key_of(&plain(key)), None, "{key}");
    }
    let control = UiModifiers { control: true, ..UiModifiers::default() };
    let unbound = "q";
    assert_eq!(key_of(&stroke(unbound, control)), None);
}

#[test]
fn a_command_chord_is_left_to_the_menu_bar() {
    let command = UiModifiers { command: true, ..UiModifiers::default() };
    let open = "o";
    assert_eq!(key_of(&stroke(open, command)), None);
}
