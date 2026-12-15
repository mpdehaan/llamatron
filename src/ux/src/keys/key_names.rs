// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The one place a key from the page becomes the session's `Key`, by the web engine's names, for every key the spike
//! found reaching the page; any other key is refused, never guessed. A Command chord is the menu bar's, but for the
//! glass's type size. Option is passed over, as the terminal passes it over: on some keyboards it gives a mark of its
//! own, such as `#`.

use llamatron_session::input::key::Key;

use crate::window::input::UiKeyStroke;

/// The keys the web engine names by a word, each with its key alone and with Shift held. Delete is Backspace, as in
/// the terminal.
pub(crate) const NAMED_KEYS: [(&str, Key, Key); 15] = [
    ("Enter", Key::Enter, Key::Enter),
    ("Escape", Key::Escape, Key::Escape),
    ("Backspace", Key::Backspace, Key::Backspace),
    ("Delete", Key::Backspace, Key::Backspace),
    ("Tab", Key::Tab, Key::ShiftTab),
    ("ArrowUp", Key::Up, Key::ShiftUp),
    ("ArrowDown", Key::Down, Key::ShiftDown),
    ("ArrowLeft", Key::Left, Key::ShiftLeft),
    ("ArrowRight", Key::Right, Key::ShiftRight),
    ("Home", Key::Home, Key::Home),
    ("End", Key::End, Key::End),
    ("PageUp", Key::PageUp, Key::PageUp),
    ("PageDown", Key::PageDown, Key::PageDown),
    ("F1", Key::F1, Key::F1),
    ("F3", Key::F3, Key::F3),
];

/// The web engine's name for the space bar.
pub(crate) const SPACE_BAR: &str = " ";

/// The marks the pages take as keys of their own.
pub(crate) const MARKS: &str = ".[]/=+-#";

/// The letters taken with Control.
pub(crate) const CONTROL_LETTERS: [char; 7] = ['s', 'o', 'x', 't', 'z', 'y', 'c'];

/// The keys taken with Control or with Command that change the glass's type size, by the web engine's names for each
/// alone and with Shift, and the mark each is: + and -.
pub(crate) const TYPE_SIZE_KEYS: [(&str, char); 4] =
    [("=", '+'), ("+", '+'), ("-", '-'), ("_", '-')];

/// The key pressed; none for a key the window does not take.
pub fn key_of(stroke: &UiKeyStroke) -> Option<Key> {
    let held = stroke.modifiers;
    let type_size =
        TYPE_SIZE_KEYS.iter().find(|(web, _)| *web == stroke.key).map(|(_, mark)| *mark);
    if held.command {
        return type_size.map(Key::Command);
    }
    let single = single_character(&stroke.key);
    if held.control {
        let letter = single.map(|character| character.to_ascii_lowercase());
        let control = letter.filter(|letter| CONTROL_LETTERS.contains(letter)).or(type_size);
        return control.map(Key::Control);
    }
    if stroke.key == SPACE_BAR {
        return Some(Key::Space);
    }
    if let Some((_, alone, shifted)) = NAMED_KEYS.iter().find(|(web, _, _)| *web == stroke.key) {
        return Some(if held.shift { *shifted } else { *alone });
    }
    let is_taken =
        |character: &char| character.is_ascii_alphanumeric() || MARKS.contains(*character);
    single.filter(is_taken).map(|character| Key::Character(character.to_ascii_lowercase()))
}

/// The keys the page sends with Control or Command held wherever the caret is, by the web engine's names; the menu
/// bar takes every other Command chord.
pub fn chord_keys() -> Vec<String> {
    TYPE_SIZE_KEYS.iter().map(|(web, _)| (*web).to_string()).collect()
}

/// The one character a key's name is; none for a key named by a word.
fn single_character(name: &str) -> Option<char> {
    let mut characters = name.chars();
    characters.next().filter(|_| characters.next().is_none())
}
