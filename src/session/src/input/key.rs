// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys a person presses, each with the name a person reads for it (1602 A); how a display engine names them is
//! its own front end's.

use llamatron_model::file::constants::file_format::NOTE_LETTERS;
use llamatron_strings::text::legends::KeyName;

/// A key a person presses: a key named by a word, alone or with Shift; a letter, digit or mark, a letter by its lower
/// case; or a letter or mark with Control, with Command, or with Shift and Command.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Enter,
    Escape,
    Backspace,
    Tab,
    ShiftTab,
    Up,
    Down,
    Left,
    Right,
    ShiftUp,
    ShiftDown,
    ShiftLeft,
    ShiftRight,
    Home,
    End,
    PageUp,
    PageDown,
    F1,
    F3,
    Space,
    Character(char),
    Control(char),
    Command(char),
    ShiftCommand(char),
}

/// The name a person reads for each key named by a word that has one.
const KEY_NAMES: [(Key, &str); 13] = [
    (Key::Enter, KeyName::ENTER),
    (Key::Escape, KeyName::ESCAPE),
    (Key::Backspace, KeyName::BACKSPACE),
    (Key::Tab, KeyName::TAB),
    (Key::ShiftTab, KeyName::SHIFT_TAB),
    (Key::F1, KeyName::F1),
    (Key::F3, KeyName::F3),
    (Key::Space, KeyName::SPACE),
    (Key::PageUp, KeyName::PAGE_UP),
    (Key::PageDown, KeyName::PAGE_DOWN),
    (Key::Home, KeyName::HOME),
    (Key::Up, KeyName::UP),
    (Key::Down, KeyName::DOWN),
];

impl Key {
    /// The name a person reads for the key: a letter, digit or mark as itself, a letter in capitals, and Control's
    /// with Control's word before it; none for a key with Command, which the menu bar shows, or Left or Right.
    pub fn shown(self) -> Option<String> {
        match self {
            Key::Character(character) => Some(character.to_ascii_uppercase().to_string()),
            Key::Control(character) => {
                Some(format!("{}{}", KeyName::CONTROL, character.to_ascii_uppercase()))
            }
            named => {
                KEY_NAMES.iter().find(|(key, _)| *key == named).map(|(_, name)| name.to_string())
            }
        }
    }

    /// Whether the key types a note's letter, A to G.
    pub fn is_note_letter(self) -> bool {
        self.character()
            .is_some_and(|character| NOTE_LETTERS.contains(character.to_ascii_uppercase()))
    }

    /// The letter, digit or mark the key types; none for any other key.
    pub fn character(self) -> Option<char> {
        match self {
            Key::Character(character) => Some(character),
            _ => None,
        }
    }
}
